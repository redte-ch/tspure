use crate::core::subset::Violation;

pub struct FileReport {
    pub path: String,
    pub violations: Vec<Violation>,
}

impl FileReport {
    pub fn failed(&self) -> bool {
        !self.violations.is_empty()
    }
}

pub fn render(reports: &[FileReport]) -> String {
    let failing: Vec<&FileReport> = reports.iter().filter(|it| it.failed()).collect();
    let blocks: String = failing
        .iter()
        .map(|it| format!("{}\n", block(it)))
        .collect();
    format!("{blocks}{}\n", summary(reports.len(), &failing))
}

fn block(report: &FileReport) -> String {
    let width = report
        .violations
        .iter()
        .map(|it| it.line.to_string().len())
        .max()
        .unwrap_or(0)
        .max(4);
    let lines: String = report
        .violations
        .iter()
        .map(|it| format!("{:>width$}  {}\n", it.line, it.message))
        .collect();
    format!("{}\n{lines}", report.path)
}

fn summary(total: usize, failing: &[&FileReport]) -> String {
    let violations: usize = failing.iter().map(|it| it.violations.len()).sum();
    if total == 0 {
        "0 files checked".to_string()
    } else if failing.is_empty() {
        format!("{} checked   all pure", count(total, "file"))
    } else {
        format!(
            "{} of {} failed   {}",
            failing.len(),
            count(total, "file"),
            count(violations, "violation")
        )
    }
}

fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("{n} {noun}")
    } else {
        format!("{n} {noun}s")
    }
}
