//! The version of the text: each change of the lines makes it greater (DOC-1), so that a cache of
//! the view keyed by the editor and its version never holds the rows of another text.
use super::*;
use proptest::prelude::*;

/// One action of a user or of the app on the editor: its kind and a number that picks its detail.
type Action = (u8, usize);

fn action() -> impl Strategy<Value = Action> {
    (0u8..20, 0usize..64)
}

fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["", "word and more words", "- item", "1. first", "```", "> quote", "a//", "**bold**", "    indented"]).prop_map(str::to_string)
}

/// A place in the text of `e` picked by `n`.
fn place(e: &Editor, n: usize) -> (usize, usize) {
    let row = n % e.lines.len();
    (row, n % (e.lines[row].chars().count() + 1))
}

fn apply(e: &mut Editor, (kind, n): Action) {
    let chars = ['a', ' ', '*', '_', '`', '>', '/', '-'];
    let acts = ["cut", "bold", "italic", "underline", "delete_word", "undo", "redo", "left", "select_word_right", "end"];
    let keys = [DateKey::Up, DateKey::Down, DateKey::Left, DateKey::Right, DateKey::Enter, DateKey::Other];
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).expect("a date");
    match kind {
        0 => e.type_over(chars[n % chars.len()]),
        1 => e.enter(n % 2 == 0),
        2 => e.delete_selection_or(Editor::backspace),
        3 => e.delete_selection_or(Editor::delete),
        4 => e.type_str(if n % 2 == 0 { "ab\ncd" } else { "x" }),
        5 => drop(e.hard_wrap(4 + n % 12)),
        6 => drop(e.slashes_to_date(today, DateFormat::default())),
        7 => drop(e.date_key(keys[n % keys.len()])),
        8 => drop(crate::text::edit::rich_edit(e, acts[n % acts.len()])),
        9 => e.commit(),
        10 => e.flush(&e.text()),
        11 => drop(e.external(&format!("{}\nfrom another writer {n}", e.text()))),
        12 => e.set_text(&format!("a new text {n}\n\nwith lines")),
        13 => e.clear_text(),
        14 => e.anchor = Some(place(e, n)),
        15 => (e.row, e.col) = place(e, n),
        16 => e.quote_lines(),
        17 => e.wrap_code(),
        18 => drop(crate::text::edit::selected(e, true)),
        _ => e.vertical(if n % 2 == 0 { 1 } else { -1 }, 12),
    }
    // The app keeps the cursor and the other end in the text, as after a new text (`retitle`).
    let clamp = |e: &Editor, (row, col): (usize, usize)| {
        let row = row.min(e.lines.len() - 1);
        (row, col.min(e.lines[row].chars().count()))
    };
    (e.row, e.col) = clamp(e, (e.row, e.col));
    e.anchor = e.anchor.map(|a| clamp(e, a));
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-1: each action that changes the lines makes the version greater: the typed keys, the
    // marks, the dates, undo and redo, a change of another writer, a new text of the app.
    #[test]
    fn each_change_of_the_lines_makes_a_new_version(lines in prop::collection::vec(line(), 1..8), actions in prop::collection::vec(action(), 1..40)) {
        let mut e = Editor::new(&lines.join("\n"));
        e.as_document(&e.text());
        for a in actions {
            let (before, version) = (e.lines.clone(), e.version());
            apply(&mut e, a);
            prop_assert!(e.lines == before || e.version() > version, "{:?} changed the lines with the version {}", a, version);
            prop_assert!(e.version() >= version, "the version does not go back");
        }
    }
}
