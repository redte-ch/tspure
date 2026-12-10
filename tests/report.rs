use tspure::core::report::{FileReport, Palette, choose_palette, progress, render};
use tspure::core::subset::Violation;

fn failing() -> Vec<FileReport> {
    vec![
        FileReport {
            path: "a.pure.ts".to_string(),
            violations: vec![],
        },
        FileReport {
            path: "src/b.pure.ts".to_string(),
            violations: vec![Violation {
                line: 12,
                message: "'let' is not allowed.".to_string(),
            }],
        },
    ]
}

#[test]
fn colours_a_failing_report_with_the_nord_palette() {
    assert_eq!(
        render(&failing(), &Palette::NORD),
        "\x1b[1;38;2;136;192;208msrc/b.pure.ts\x1b[0m\n\
         \x1b[38;2;76;86;106m  12\x1b[0m  \x1b[38;2;216;222;233m'let' is not allowed.\x1b[0m\n\
         \n\
         \x1b[38;2;191;97;106m1 of 2 files failed\x1b[0m   \x1b[38;2;76;86;106m1 violation\x1b[0m\n"
    );
}

#[test]
fn colours_a_passing_report_with_the_nord_palette() {
    let passing = vec![FileReport {
        path: "a.pure.ts".to_string(),
        violations: vec![],
    }];
    assert_eq!(
        render(&passing, &Palette::NORD),
        "\x1b[38;2;76;86;106m1 file checked\x1b[0m   \x1b[38;2;163;190;140mall pure\x1b[0m\n"
    );
}

#[test]
fn dims_an_empty_report_with_the_nord_palette() {
    assert_eq!(
        render(&[], &Palette::NORD),
        "\x1b[38;2;76;86;106m0 files checked\x1b[0m\n"
    );
}

#[test]
fn colours_only_a_terminal_without_no_color() {
    assert_eq!(choose_palette(true, None), &Palette::NORD);
    assert_eq!(choose_palette(true, Some("")), &Palette::NORD);
    assert_eq!(choose_palette(true, Some("1")), &Palette::PLAIN);
    assert_eq!(choose_palette(false, None), &Palette::PLAIN);
}

#[test]
fn draws_progress_as_a_thin_bar_with_a_count() {
    assert_eq!(
        progress(7, 14, &Palette::PLAIN),
        "━━━━━━━━━━━━────────────  7/14"
    );
}

#[test]
fn draws_an_empty_bar_when_there_is_nothing_to_check() {
    assert_eq!(
        progress(0, 0, &Palette::PLAIN),
        "────────────────────────  0/0"
    );
}

#[test]
fn draws_a_full_bar_when_done() {
    assert_eq!(
        progress(3, 3, &Palette::PLAIN),
        "━━━━━━━━━━━━━━━━━━━━━━━━  3/3"
    );
}

#[test]
fn colours_progress_with_the_nord_palette() {
    assert_eq!(
        progress(1, 2, &Palette::NORD),
        "\x1b[38;2;136;192;208m━━━━━━━━━━━━\x1b[0m\x1b[38;2;76;86;106m────────────\x1b[0m  \x1b[38;2;76;86;106m1/2\x1b[0m"
    );
}
