use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, ImportDeclaration, ImportDeclarationSpecifier,
    ImportOrExportKind, Program, Statement,
};
use oxc_span::GetSpan;

use super::brand::is_private_unique_symbol;
use super::{AllowedPackages, CLASS, LineIndex, Violation, mutable_binding_message};

const EXPRESSION_STATEMENT: &str = "Expression statements are not allowed. Only type declarations and const assignments are permitted.";

pub(super) fn violations(
    program: &Program,
    lines: &LineIndex,
    allowed: &AllowedPackages,
) -> Vec<Violation> {
    let directives = program.directives.iter().map(|directive| Violation {
        line: lines.line_of(directive.span.start),
        message: EXPRESSION_STATEMENT.to_string(),
        code: None,
    });
    let statements = program.body.iter().flat_map(|statement| {
        let line = lines.line_of(statement.span().start);
        statement_messages(statement, allowed)
            .into_iter()
            .map(move |message| Violation {
                line,
                message,
                code: None,
            })
    });
    directives.chain(statements).collect()
}

const DECLARE: &str = "'declare' is not allowed in .pure.ts files.";

const EXPORT_ASSIGNMENT: &str = "'export default' is not allowed. Use named exports: export { x }.";

const EXPORT_DEFAULT: &str = "'export default' is not allowed. Use named exports.";
const INTERFACE: &str = "'interface' is not allowed. Use 'type' instead.";

fn statement_messages(statement: &Statement, allowed: &AllowedPackages) -> Vec<String> {
    match statement {
        Statement::ExportDeclaration(export) => declaration_messages(&export.declaration),
        Statement::ExportDefaultDeclaration(export) => default_export_messages(&export.declaration),
        Statement::TSExportAssignment(_) => vec![EXPORT_ASSIGNMENT.to_string()],
        Statement::ImportDeclaration(import) => import_messages(import, allowed),
        Statement::ExpressionStatement(_) => vec![EXPRESSION_STATEMENT.to_string()],
        Statement::IfStatement(_)
        | Statement::ForStatement(_)
        | Statement::ForInStatement(_)
        | Statement::ForOfStatement(_)
        | Statement::WhileStatement(_)
        | Statement::DoWhileStatement(_)
        | Statement::SwitchStatement(_)
        | Statement::TryStatement(_)
        | Statement::ThrowStatement(_) => {
            vec!["Control flow statements are not allowed in .pure.ts files.".to_string()]
        }
        Statement::VariableDeclaration(it) if is_private_unique_symbol(it) => Vec::new(),
        _ => statement
            .as_declaration()
            .map_or_else(Vec::new, declaration_messages),
    }
}

fn default_export_messages(declaration: &ExportDefaultDeclarationKind) -> Vec<String> {
    let (kind, declare) = match declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(it) => (None, it.declare),
        ExportDefaultDeclarationKind::ClassDeclaration(it) => (Some(CLASS), it.declare),
        ExportDefaultDeclarationKind::TSInterfaceDeclaration(it) => (Some(INTERFACE), it.declare),
        _ => return vec![EXPORT_ASSIGNMENT.to_string()],
    };
    kind.into_iter()
        .chain(declare.then_some(DECLARE))
        .chain([EXPORT_DEFAULT])
        .map(str::to_string)
        .collect()
}

fn declaration_messages(declaration: &Declaration) -> Vec<String> {
    let kind = match declaration {
        Declaration::ClassDeclaration(_) => Some(CLASS),
        Declaration::TSInterfaceDeclaration(_) => Some(INTERFACE),
        Declaration::TSEnumDeclaration(_) => Some(
            "'enum' is not allowed. Use union types instead: type Status = 'active' | 'inactive'",
        ),
        Declaration::TSNamespaceDeclaration(_)
        | Declaration::TSExternalModuleDeclaration(_)
        | Declaration::TSGlobalDeclaration(_) => {
            Some("'namespace'/'module' is not allowed in .pure.ts files.")
        }
        Declaration::TSImportEqualsDeclaration(_) => {
            Some("'import =' syntax is not allowed. Use 'import { x } from \"./file.pure.ts\"'.")
        }
        _ => None,
    };
    let mutable = match declaration {
        Declaration::VariableDeclaration(it) => mutable_binding_message(it.kind),
        _ => None,
    };
    let declare = is_declared(declaration).then_some(DECLARE);
    kind.map(str::to_string)
        .into_iter()
        .chain(mutable)
        .chain(declare.map(str::to_string))
        .collect()
}

fn import_messages(import: &ImportDeclaration, allowed: &AllowedPackages) -> Vec<String> {
    let path = import.source.value.display().to_string();
    let pure = import.import_kind == ImportOrExportKind::Type
        || path.ends_with(".pure.ts")
        || path.ends_with(".pure")
        || allowed.allows(&path);
    let impure_source = (!pure).then(|| {
        format!("Can only import from .pure.ts files. '{path}' is not a .pure.ts module.")
    });
    let default_import = import
        .specifiers
        .iter()
        .flatten()
        .any(|it| matches!(it, ImportDeclarationSpecifier::ImportDefaultSpecifier(_)))
        .then(|| {
            "Default imports are not allowed. Use named imports: import { x } from '...'."
                .to_string()
        });
    impure_source.into_iter().chain(default_import).collect()
}

fn is_declared(declaration: &Declaration) -> bool {
    match declaration {
        Declaration::VariableDeclaration(it) => it.declare,
        Declaration::FunctionDeclaration(it) => it.declare,
        Declaration::ClassDeclaration(it) => it.declare,
        Declaration::TSTypeAliasDeclaration(it) => it.declare,
        Declaration::TSInterfaceDeclaration(it) => it.declare,
        Declaration::TSEnumDeclaration(it) => it.declare,
        Declaration::TSExternalModuleDeclaration(it) => it.declare,
        Declaration::TSNamespaceDeclaration(it) => it.declare,
        Declaration::TSGlobalDeclaration(it) => it.declare,
        Declaration::TSImportEqualsDeclaration(_) => false,
    }
}
