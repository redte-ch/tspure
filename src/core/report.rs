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

#[derive(Debug, PartialEq, Eq)]
pub struct Palette {
    path: &'static str,
    accent: &'static str,
    muted: &'static str,
    text: &'static str,
    failure: &'static str,
    success: &'static str,
}

impl Palette {
    pub const PLAIN: Palette = Palette {
        path: "",
        accent: "",
        muted: "",
        text: "",
        failure: "",
        success: "",
    };

    pub const NORD: Palette = Palette {
        path: "\x1b[1;38;2;136;192;208m",
        accent: "\x1b[38;2;136;192;208m",
        muted: "\x1b[38;2;76;86;106m",
        text: "\x1b[38;2;216;222;233m",
        failure: "\x1b[38;2;191;97;106m",
        success: "\x1b[38;2;163;190;140m",
    };

    fn paint(&self, colour: &str, text: &str) -> String {
        if colour.is_empty() || text.is_empty() {
            text.to_string()
        } else {
            format!("{colour}{text}\x1b[0m")
        }
    }
}

pub fn choose_palette(is_terminal: bool, no_color: Option<&str>) -> &'static Palette {
    if is_terminal && no_color.is_none_or(str::is_empty) {
        &Palette::NORD
    } else {
        &Palette::PLAIN
    }
}

const BAR_WIDTH: usize = 24;

pub fn progress(done: usize, total: usize, palette: &Palette) -> String {
    let filled = (done * BAR_WIDTH).checked_div(total).unwrap_or(0);
    format!(
        "{}{}  {}",
        palette.paint(palette.accent, &"━".repeat(filled)),
        palette.paint(palette.muted, &"─".repeat(BAR_WIDTH - filled)),
        palette.paint(palette.muted, &format!("{done}/{total}"))
    )
}

pub fn render(reports: &[FileReport], palette: &Palette) -> String {
    let failing: Vec<&FileReport> = reports.iter().filter(|it| it.failed()).collect();
    let blocks: String = failing
        .iter()
        .map(|it| format!("{}\n", block(it, palette)))
        .collect();
    format!("{blocks}{}\n", summary(reports.len(), &failing, palette))
}

fn block(report: &FileReport, palette: &Palette) -> String {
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
        .map(|it| {
            format!(
                "{}  {}\n",
                palette.paint(palette.muted, &format!("{:>width$}", it.line)),
                message(it, width, palette)
            )
        })
        .collect();
    format!("{}\n{lines}", palette.paint(palette.path, &report.path))
}

fn message(violation: &Violation, width: usize, palette: &Palette) -> String {
    let indent = format!("\n{}", " ".repeat(width + 2));
    let text = violation
        .message
        .split('\n')
        .map(|line| palette.paint(palette.text, line))
        .collect::<Vec<_>>()
        .join(&indent);
    match &violation.code {
        Some(code) => format!(
            "{text} {}",
            palette.paint(palette.muted, &format!("[{code}]"))
        ),
        None => text,
    }
}

fn summary(total: usize, failing: &[&FileReport], palette: &Palette) -> String {
    let violations: usize = failing.iter().map(|it| it.violations.len()).sum();
    let checked = format!("{} checked", count(total, "file"));
    if total == 0 {
        palette.paint(palette.muted, &checked)
    } else if failing.is_empty() {
        format!(
            "{}   {}",
            palette.paint(palette.muted, &checked),
            palette.paint(palette.success, "all pure")
        )
    } else {
        format!(
            "{}   {}",
            palette.paint(
                palette.failure,
                &format!("{} of {} failed", failing.len(), count(total, "file"))
            ),
            palette.paint(palette.muted, &count(violations, "violation"))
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
