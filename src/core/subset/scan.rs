use oxc_ast::ast::{
    AccessorProperty, ArrowFunctionBody, ArrowFunctionExpression, AssignmentExpression,
    AwaitExpression, Class, ClassType, Declaration, ExportDeclaration, ExportDefaultDeclaration,
    ExportDefaultDeclarationKind, ExportSpecifier, Function, FunctionBody, FunctionType,
    IdentifierReference, ImportDefaultSpecifier, ImportNamespaceSpecifier, LabelIdentifier,
    MethodDefinition, NewExpression, ObjectMethodProperty, PropertyDefinition, PropertyKey,
    Statement, Super, TSAsExpression, TSEnumDeclaration, TSEnumMember, TSEnumMemberName,
    TSInterfaceDeclaration, TSNamedTupleMember, TSNamespaceDeclaration, TSTypeAnnotation,
    TSTypeAssertion, ThisExpression, UnaryExpression, UpdateExpression, YieldExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;
use oxc_syntax::operator::UnaryOperator;
use oxc_syntax::scope::ScopeFlags;

use super::{CLASS, LineIndex, Violation, mutable_binding_message};

pub(super) fn violations(
    program: &oxc_ast::ast::Program,
    source: &str,
    lines: &LineIndex,
) -> Vec<Violation> {
    let mut scan = Scan {
        source,
        lines,
        function_start: None,
        found: Vec::new(),
    };
    scan.visit_program(program);
    scan.found
}

const TYPE_ASSERTION: &str =
    "Type assertions ('as' / angle-bracket) are not allowed. Use type narrowing instead.";

const BANNED_GLOBALS: [&str; 31] = [
    "console",
    "fetch",
    "require",
    "process",
    "window",
    "document",
    "setTimeout",
    "setInterval",
    "clearTimeout",
    "clearInterval",
    "XMLHttpRequest",
    "WebSocket",
    "alert",
    "prompt",
    "confirm",
    "localStorage",
    "sessionStorage",
    "indexedDB",
    "Date",
    "crypto",
    "performance",
    "navigator",
    "location",
    "history",
    "globalThis",
    "queueMicrotask",
    "requestAnimationFrame",
    "eval",
    "Function",
    "Reflect",
    "Proxy",
];

const BODY_STATEMENT: &str =
    "Only 'const', 'return', 'if' and 'switch' are allowed inside a .pure.ts function body.";

const DISCARDED_EXPRESSION: &str = "Expression statements are not allowed inside functions. A statement whose result is discarded can only be a side effect.";

struct Scan<'l> {
    source: &'l str,
    lines: &'l LineIndex,
    function_start: Option<u32>,
    found: Vec<Violation>,
}

impl Scan<'_> {
    fn report(&mut self, offset: u32, message: String) {
        let line = self.lines.line_of(offset);
        self.found.push(Violation { line, message });
    }

    fn check_name(&mut self, name: &str, offset: u32) {
        if BANNED_GLOBALS.contains(&name) {
            self.report(
                offset,
                format!(
                    "'{name}' is not allowed. .pure.ts files must be free of IO, ambient state and side effects."
                ),
            );
        }
    }

    fn check_key(&mut self, key: &PropertyKey) {
        if let PropertyKey::StaticIdentifier(id) = key {
            self.check_name(id.name.as_str(), id.span.start);
        }
    }

    fn check_function(&mut self, start: u32, it: &Function) {
        self.check_signature(start, it.r#async, it.generator, it.return_type.as_deref());
        if let Some(body) = &it.body {
            self.check_body(body);
        }
    }

    fn check_signature(
        &mut self,
        start: u32,
        is_async: bool,
        generator: bool,
        return_type: Option<&TSTypeAnnotation>,
    ) {
        if is_async {
            self.report(
                start,
                "'async' is not allowed. .pure.ts functions must be synchronous and pure."
                    .to_string(),
            );
        }
        if generator {
            self.report(
                start,
                "Generator functions are not allowed in .pure.ts files.".to_string(),
            );
        }
        let Some(annotation) = return_type else {
            return;
        };
        let text = annotation
            .type_annotation
            .span()
            .source_text(self.source)
            .trim();
        if ["void", "any", "never", "unknown"].contains(&text) {
            self.report(
                start,
                format!(
                    "Return type '{text}' is not allowed. Functions must return a concrete data type."
                ),
            );
        }
        if text.starts_with("Promise") {
            self.report(
                start,
                "Return type 'Promise' is not allowed. .pure.ts functions must be synchronous."
                    .to_string(),
            );
        }
    }

    fn check_body(&mut self, body: &FunctionBody) {
        body.directives
            .iter()
            .for_each(|it| self.report(it.span.start, DISCARDED_EXPRESSION.to_string()));
        body.statements
            .iter()
            .for_each(|statement| self.check_body_statement(statement));
    }

    fn check_body_statement(&mut self, statement: &Statement) {
        let start = statement.span().start;
        match statement {
            Statement::VariableDeclaration(declaration) => {
                if let Some(message) = mutable_binding_message(declaration.kind) {
                    self.report(start, message);
                }
            }
            Statement::BlockStatement(block) => {
                block
                    .body
                    .iter()
                    .for_each(|it| self.check_body_statement(it));
            }
            Statement::IfStatement(branch) => {
                self.check_body_statement(&branch.consequent);
                if let Some(alternate) = &branch.alternate {
                    self.check_body_statement(alternate);
                }
            }
            Statement::SwitchStatement(switch) => switch
                .cases
                .iter()
                .flat_map(|case| case.consequent.iter())
                .for_each(|it| self.check_body_statement(it)),
            Statement::ExpressionStatement(_) => {
                self.report(start, DISCARDED_EXPRESSION.to_string());
            }
            Statement::ReturnStatement(_)
            | Statement::BreakStatement(_)
            | Statement::EmptyStatement(_) => {}
            _ => self.report(start, BODY_STATEMENT.to_string()),
        }
    }
}

impl<'a> Visit<'a> for Scan<'_> {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        self.check_name(it.name.as_str(), it.span.start);
    }

    fn visit_label_identifier(&mut self, it: &LabelIdentifier<'a>) {
        self.check_name(it.name.as_str(), it.span.start);
    }

    fn visit_ts_named_tuple_member(&mut self, it: &TSNamedTupleMember<'a>) {
        self.check_name(it.label.name.as_str(), it.label.span.start);
        walk::walk_ts_named_tuple_member(self, it);
    }

    fn visit_export_specifier(&mut self, _: &ExportSpecifier<'a>) {}

    fn visit_import_default_specifier(&mut self, it: &ImportDefaultSpecifier<'a>) {
        self.check_name(it.local.name.as_str(), it.local.span.start);
    }

    fn visit_import_namespace_specifier(&mut self, it: &ImportNamespaceSpecifier<'a>) {
        self.check_name(it.local.name.as_str(), it.local.span.start);
    }

    fn visit_ts_interface_declaration(&mut self, it: &TSInterfaceDeclaration<'a>) {
        self.check_name(it.id.name.as_str(), it.id.span.start);
        walk::walk_ts_interface_declaration(self, it);
    }

    fn visit_ts_enum_declaration(&mut self, it: &TSEnumDeclaration<'a>) {
        self.check_name(it.id.name.as_str(), it.id.span.start);
        walk::walk_ts_enum_declaration(self, it);
    }

    fn visit_ts_enum_member(&mut self, it: &TSEnumMember<'a>) {
        if let TSEnumMemberName::Identifier(id) = &it.id {
            self.check_name(id.name.as_str(), id.span.start);
        }
        walk::walk_ts_enum_member(self, it);
    }

    fn visit_ts_namespace_declaration(&mut self, it: &TSNamespaceDeclaration<'a>) {
        self.check_name(it.id.name.as_str(), it.id.span.start);
        walk::walk_ts_namespace_declaration(self, it);
    }

    fn visit_this_expression(&mut self, it: &ThisExpression) {
        self.report(
            it.span.start,
            "'this' is not allowed. .pure.ts functions must be pure and stateless.".to_string(),
        );
    }

    fn visit_super(&mut self, it: &Super) {
        self.report(
            it.span.start,
            "'super' is not allowed in .pure.ts files.".to_string(),
        );
    }

    fn visit_ts_as_expression(&mut self, it: &TSAsExpression<'a>) {
        self.report(it.span.start, TYPE_ASSERTION.to_string());
        walk::walk_ts_as_expression(self, it);
    }

    fn visit_ts_type_assertion(&mut self, it: &TSTypeAssertion<'a>) {
        self.report(it.span.start, TYPE_ASSERTION.to_string());
        walk::walk_ts_type_assertion(self, it);
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        self.report(
            it.span.start,
            "Assignment is not allowed. .pure.ts values are immutable: build a new value instead."
                .to_string(),
        );
        walk::walk_assignment_expression(self, it);
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        self.report(
            it.span.start,
            "'++' / '--' are not allowed. .pure.ts values are immutable.".to_string(),
        );
        walk::walk_update_expression(self, it);
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        if it.operator == UnaryOperator::Delete {
            self.report(
                it.span.start,
                "'delete' is not allowed. .pure.ts values are immutable.".to_string(),
            );
        }
        walk::walk_unary_expression(self, it);
    }

    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        self.report(
            it.span.start,
            "'await' is not allowed. .pure.ts functions must be synchronous.".to_string(),
        );
        walk::walk_await_expression(self, it);
    }

    fn visit_yield_expression(&mut self, it: &YieldExpression<'a>) {
        self.report(
            it.span.start,
            "'yield' is not allowed in .pure.ts files.".to_string(),
        );
        walk::walk_yield_expression(self, it);
    }

    fn visit_new_expression(&mut self, it: &NewExpression<'a>) {
        self.report(
            it.span.start,
            "'new' is not allowed in .pure.ts files. Construct plain data instead.".to_string(),
        );
        walk::walk_new_expression(self, it);
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if it.r#type == ClassType::ClassExpression {
            self.report(it.span.start, CLASS.to_string());
        }
        if let Some(id) = &it.id {
            self.check_name(id.name.as_str(), id.span.start);
        }
        walk::walk_class(self, it);
    }

    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        self.check_key(&it.key);
        walk::walk_property_definition(self, it);
    }

    fn visit_accessor_property(&mut self, it: &AccessorProperty<'a>) {
        self.check_key(&it.key);
        walk::walk_accessor_property(self, it);
    }

    fn visit_export_declaration(&mut self, it: &ExportDeclaration<'a>) {
        if let Declaration::FunctionDeclaration(_) = it.declaration {
            self.function_start = Some(it.span.start);
        }
        walk::walk_export_declaration(self, it);
    }

    fn visit_export_default_declaration(&mut self, it: &ExportDefaultDeclaration<'a>) {
        if let ExportDefaultDeclarationKind::FunctionDeclaration(_) = it.declaration {
            self.function_start = Some(it.span.start);
        }
        walk::walk_export_default_declaration(self, it);
    }

    fn visit_object_method_property(&mut self, it: &ObjectMethodProperty<'a>) {
        self.check_function(it.span.start, &it.value);
        self.check_key(&it.key);
        self.visit_property_key(&it.key);
        walk::walk_function(self, &it.value, ScopeFlags::Function);
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        self.visit_decorators(&it.decorators);
        self.check_function(it.span.start, &it.value);
        self.check_key(&it.key);
        self.visit_property_key(&it.key);
        walk::walk_function(self, &it.value, it.kind.scope_flags());
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        let start = self.function_start.take().unwrap_or(it.span.start);
        self.check_function(start, it);
        if let (FunctionType::FunctionExpression, Some(id)) = (it.r#type, &it.id) {
            self.check_name(id.name.as_str(), id.span.start);
        }
        walk::walk_function(self, it, flags);
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        self.check_signature(it.span.start, it.r#async, false, it.return_type.as_deref());
        if let ArrowFunctionBody::FunctionBody(body) = &it.body {
            self.check_body(body);
        }
        walk::walk_arrow_function_expression(self, it);
    }
}
