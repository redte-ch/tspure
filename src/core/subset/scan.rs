use oxc_ast::ast::{
    ArrowFunctionBody, ArrowFunctionExpression, Declaration, ExportDeclaration,
    ExportDefaultDeclaration, ExportDefaultDeclarationKind, Function, FunctionBody,
    MethodDefinition, ObjectMethodProperty, Statement, TSTypeAnnotation,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;
use oxc_syntax::scope::ScopeFlags;

use super::{LineIndex, Violation, mutable_binding_message};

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
        self.visit_property_key(&it.key);
        self.function_start = Some(it.span.start);
        self.visit_function(&it.value, ScopeFlags::Function);
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        self.visit_decorators(&it.decorators);
        self.visit_property_key(&it.key);
        self.function_start = Some(it.span.start);
        self.visit_function(&it.value, it.kind.scope_flags());
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        let start = self.function_start.take().unwrap_or(it.span.start);
        self.check_signature(start, it.r#async, it.generator, it.return_type.as_deref());
        if let Some(body) = &it.body {
            self.check_body(body);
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
