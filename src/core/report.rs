use crate::core::subset::Violation;

pub enum Verdict {
    Accepted,
    InvalidSubset(Vec<Violation>),
}

pub fn verdict(violations: Vec<Violation>) -> Verdict {
    if violations.is_empty() {
        Verdict::Accepted
    } else {
        Verdict::InvalidSubset(violations)
    }
}

pub fn render(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Accepted => "✓ All values type-check successfully!\n".to_string(),
        Verdict::InvalidSubset(violations) => {
            let lines: String = violations
                .iter()
                .map(|v| format!("  Line {}: {}\n", v.line, v.message))
                .collect();
            format!("✗ Invalid .pure.ts file:\n\n{lines}")
        }
    }
}
