use oxc_allocator::Allocator;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

const CLASS: &str = "'class' is not allowed in .pure.ts files.";

mod absurd;
mod brand;
mod scan;
mod top_level;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub line: usize,
    pub message: String,
    pub code: Option<String>,
}

#[derive(Debug, Default)]
pub struct AllowedPackages(Vec<String>);

impl AllowedPackages {
    pub fn new(packages: Vec<String>) -> Self {
        Self(packages)
    }

    fn allows(&self, path: &str) -> bool {
        self.0.iter().any(|package| {
            path.strip_prefix(package.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}

pub fn find_violations(source: &str, allowed: &AllowedPackages) -> Vec<Violation> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let lines = LineIndex::new(source);
    let program = &parsed.program;
    let found = top_level::violations(program, &lines, allowed)
        .into_iter()
        .chain(scan::violations(
            program,
            source,
            &lines,
            SemanticBuilder::new().build(program).semantic.scoping(),
        ));
    in_line_order(distinct(found))
}

fn distinct(found: impl Iterator<Item = Violation>) -> Vec<Violation> {
    let mut seen = std::collections::HashSet::new();
    found
        .filter(|it| seen.insert((it.line, it.message.clone())))
        .collect()
}

fn in_line_order(mut found: Vec<Violation>) -> Vec<Violation> {
    found.sort_by_key(|it| it.line);
    found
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
