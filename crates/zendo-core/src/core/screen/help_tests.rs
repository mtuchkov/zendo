//! The help of the keys without an app (ADR 0008).
use super::{KeyHelp, Msg, Pane};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::style::Style;

/// The rows that `h` draws in its footer with the version `version`, 72 wide: the width of a
/// column of the help.
fn footer(h: &KeyHelp, version: &str) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(72, KeyHelp::FOOTER_ROWS)).unwrap();
    let area = Rect::new(0, 0, 72, KeyHelp::FOOTER_ROWS);
    term.draw(|f| h.draw(f, area, version, Style::new()))
        .unwrap();
    let buffer = term.backend().buffer();
    let row = |y| {
        (0..72)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_string()
    };
    (0..KeyHelp::FOOTER_ROWS).map(row).collect()
}

// ADR 0008, PANES-31: the help keeps the pane that it shows, the keymap file and its problems.
#[test]
fn the_help_keeps_its_pane_and_the_keymap() {
    let mut h = KeyHelp::new(
        vec!["unknown action".into()],
        Some("~/.zendo/keymap.toml".into()),
    );
    assert_eq!(h.view(false), [Pane::default(), Pane::Global]);
    h.update(Msg::Show(Pane::Write));
    assert_eq!(h.view(false)[0], Pane::Write);
    assert_eq!(h.problems(), ["unknown action".to_string()]);
    assert_eq!(footer(&h, "zendo 1.0")[1], "  keymap: ~/.zendo/keymap.toml");
}

// COMP-4, PANES-31: a new keymap gives the help its problems and its file.
#[test]
fn the_help_runs_alone() {
    let mut h = KeyHelp::default();
    h.update(Msg::Keymap {
        problems: vec!["x".into()],
        file: Some("k.toml".into()),
    });
    h.update(Msg::Show(Pane::Tree));
    assert_eq!(
        (h.view(false)[0], h.problems(), footer(&h, "v")[1].as_str()),
        (Pane::Tree, &["x".to_string()][..], "  keymap: k.toml")
    );
}

// PANES-31, VIEW-1: under the keys, a free row, the keymap file, or how to start one, and the
// version.
#[test]
fn the_footer_tells_the_keymap_file_and_the_version() {
    assert_eq!(
        footer(&KeyHelp::default(), "zendo 1.0"),
        [
            "",
            "  keymap: none · start one: zendo keymap > ~/.zendo/keymap.toml",
            "  zendo 1.0 · any key closes this",
        ]
    );
}

// PANES-31, CORE-6: the version comes from the runtime in `Machine`; with none, as in a test that
// gives no version, the last row tells only how to close the help.
#[test]
fn the_footer_with_no_version_tells_how_to_close() {
    assert_eq!(footer(&KeyHelp::default(), "")[2], "  any key closes this");
}

// PANES-30, PANES-39, TEXT-11, NAV-21, VIEW-1: the help shows the keys of its pane, then the keys
// while text is selected where the user writes, the keys of a text field in the global help and in
// the tree, and the global keys; the keys of code come first while code applies in read or write.
#[test]
fn the_view_gives_the_sections_of_the_pane() {
    use Pane::{Chat, Code, Field, Global, Read, Selected, Tree, Write};
    let sections = |pane, code| {
        let mut h = KeyHelp::default();
        h.update(Msg::Show(pane));
        h.view(code)
    };
    assert_eq!(sections(Read, false), [Read, Global]);
    assert_eq!(sections(Read, true), [Code, Read, Global]);
    assert_eq!(sections(Write, true), [Code, Write, Selected, Global]);
    assert_eq!(sections(Write, false), [Write, Selected, Global]);
    assert_eq!(sections(Chat, true), [Chat, Selected, Global]);
    assert_eq!(sections(Tree, true), [Tree, Field, Global]);
    assert_eq!(sections(Global, true), [Global, Field]);
}
