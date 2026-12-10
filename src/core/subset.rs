use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, ImportDeclaration, ImportDeclarationSpecifier,
    Program, Statement, VariableDeclarationKind,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub line: usize,
    pub message: String,
}

pub fn find_violations(source: &str) -> Vec<Violation> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let lines = LineIndex::new(source);
    top_level_violations(&parsed.program, &lines)
}

const EXPRESSION_STATEMENT: &str = "Expression statements are not allowed. Only type declarations and const assignments are permitted.";

fn top_level_violations(program: &Program, lines: &LineIndex) -> Vec<Violation> {
    let directives = program.directives.iter().map(|directive| Violation {
        line: lines.line_of(directive.span.start),
        message: EXPRESSION_STATEMENT.to_string(),
    });
    let statements = program.body.iter().flat_map(|statement| {
        let line = lines.line_of(statement.span().start);
        statement_messages(statement)
            .into_iter()
            .map(move |message| Violation { line, message })
    });
    directives.chain(statements).collect()
}

const DECLARE: &str = "'declare' is not allowed in .pure.ts files.";

const EXPORT_ASSIGNMENT: &str = "'export default' is not allowed. Use named exports: export { x }.";

const EXPORT_DEFAULT: &str = "'export default' is not allowed. Use named exports.";
const CLASS: &str = "'class' is not allowed in .pure.ts files.";
const INTERFACE: &str = "'interface' is not allowed. Use 'type' instead.";

fn statement_messages(statement: &Statement) -> Vec<String> {
    match statement {
        Statement::ExportDeclaration(export) => declaration_messages(&export.declaration),
        Statement::ExportDefaultDeclaration(export) => default_export_messages(&export.declaration),
        Statement::TSExportAssignment(_) => vec![EXPORT_ASSIGNMENT.to_string()],
        Statement::ImportDeclaration(import) => import_messages(import),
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

fn import_messages(import: &ImportDeclaration) -> Vec<String> {
    let path = import.source.value.display().to_string();
    let pure = path.ends_with(".pure.ts") || path.ends_with(".pure");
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

fn mutable_binding_message(kind: VariableDeclarationKind) -> Option<String> {
    let keyword = match kind {
        VariableDeclarationKind::Const => return None,
        VariableDeclarationKind::Let => "let",
        _ => "var",
    };
    Some(format!(
        "'{keyword}' is not allowed. Use 'const' for all declarations."
    ))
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

struct LineIndex {
    starts: Vec<u32>,
}

impl LineIndex {
    fn new(source: &str) -> Self {
        let starts = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(at, _)| at as u32 + 1))
            .collect();
        Self { starts }
    }

    fn line_of(&self, offset: u32) -> usize {
        self.starts.partition_point(|&start| start <= offset)
    }
}
