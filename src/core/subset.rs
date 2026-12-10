use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, ExportDefaultDeclarationKind, Program, Statement};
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

fn top_level_violations(program: &Program, lines: &LineIndex) -> Vec<Violation> {
    program
        .body
        .iter()
        .flat_map(|statement| {
            let line = lines.line_of(statement.span().start);
            statement_messages(statement)
                .into_iter()
                .map(move |message| Violation {
                    line,
                    message: message.to_string(),
                })
        })
        .collect()
}

const DECLARE: &str = "'declare' is not allowed in .pure.ts files.";

const EXPORT_ASSIGNMENT: &str = "'export default' is not allowed. Use named exports: export { x }.";

const EXPORT_DEFAULT: &str = "'export default' is not allowed. Use named exports.";
const CLASS: &str = "'class' is not allowed in .pure.ts files.";
const INTERFACE: &str = "'interface' is not allowed. Use 'type' instead.";

fn statement_messages(statement: &Statement) -> Vec<&'static str> {
    match statement {
        Statement::ExportDeclaration(export) => declaration_messages(&export.declaration),
        Statement::ExportDefaultDeclaration(export) => default_export_messages(&export.declaration),
        Statement::TSExportAssignment(_) => vec![EXPORT_ASSIGNMENT],
        _ => statement
            .as_declaration()
            .map_or_else(Vec::new, declaration_messages),
    }
}

fn default_export_messages(declaration: &ExportDefaultDeclarationKind) -> Vec<&'static str> {
    let (kind, declare) = match declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(it) => (None, it.declare),
        ExportDefaultDeclarationKind::ClassDeclaration(it) => (Some(CLASS), it.declare),
        ExportDefaultDeclarationKind::TSInterfaceDeclaration(it) => (Some(INTERFACE), it.declare),
        _ => return vec![EXPORT_ASSIGNMENT],
    };
    kind.into_iter()
        .chain(declare.then_some(DECLARE))
        .chain([EXPORT_DEFAULT])
        .collect()
}

fn declaration_messages(declaration: &Declaration) -> Vec<&'static str> {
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
        _ => None,
    };
    let declare = is_declared(declaration).then_some(DECLARE);
    kind.into_iter().chain(declare).collect()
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
