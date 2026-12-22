//! The version of the text: each change of the lines makes it greater (DOC-1), so that a cache of
//! the view keyed by the editor and its version never holds the rows of another text.
use super::{DateFormat, DateKey, Editor, SPARE_FROM, Since};
use crate::text::{edit, ot, shared};
use proptest::prelude::{
    ProptestConfig, Strategy, any, prop, prop_assert, prop_assert_eq, proptest,
};
use proptest::test_runner::RngSeed;
use std::env;

/// One action of a user or of the app on the editor: its kind and a number that picks its detail.
type Action = (u8, usize);

fn action() -> impl Strategy<Value = Action> {
    (0u8..24, 0usize..64)
}

fn line() -> impl Strategy<Value = String> {
    prop::sample::select(vec![
        "",
        "word and more words",
        "- item",
        "1. first",
        "```",
        "> quote",
        "a//",
        "**bold**",
        "    indented",
    ])
    .prop_map(str::to_string)
}

/// A place in the text of `e` picked by `n`.
fn place(e: &Editor, n: usize) -> (usize, usize) {
    let row = n % e.lines.len();
    (row, n % (e.lines[row].chars().count() + 1))
}

fn apply(e: &mut Editor, (kind, n): Action) {
    let chars = ['a', ' ', '*', '_', '`', '>', '/', '-'];
    let acts = [
        "cut",
        "bold",
        "italic",
        "underline",
        "delete_word",
        "undo",
        "redo",
        "left",
        "select_word_right",
        "end",
    ];
    let keys = [
        DateKey::Up,
        DateKey::Down,
        DateKey::Left,
        DateKey::Right,
        DateKey::Enter,
        DateKey::Other,
    ];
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
        8 => drop(edit::rich_edit(e, acts[n % acts.len()])),
        9 => e.commit(),
        10 => e.flush(e.text().into(), true),
        11 => drop(e.external(&format!("{}\nfrom another writer {n}", e.text()))),
        12 => e.set_text(&format!("a new text {n}\n\nwith lines")),
        13 => e.clear_text(),
        14 => e.anchor = Some(place(e, n)),
        15 => (e.row, e.col) = place(e, n),
        16 => e.quote_lines(),
        17 => e.wrap_code(),
        18 => drop(edit::selected(e, true)),
        19 => {
            e.set_line(n % e.lines.len(), format!("a line set from outside {n}"));
        }
        20 => drop(e.trim_text_end(n % 2 == 0)),
        21 => e.as_own_document(),
        22 => {
            let (body, whole) = e.saved_text();
            e.flush(body.start(body.len() - 1), whole);
        }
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
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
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

/// Whether `since` describes the change from `old` to `new`: the lines that it names at the start
/// and at the end are the same in both texts.
fn describes(since: Since, old: &[String], new: &[String]) -> bool {
    let Since { same, after } = since;
    same + after <= old.len().min(new.len())
        && old[..same] == new[..same]
        && old[old.len() - after..] == new[new.len() - after..]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-7, BUDGET-1: the editor knows the lines that each action changed: the lines that it
    // names as the same at the start and at the end of the text are the same since the version
    // before the action, and since the version at the start, while it keeps the changes of each
    // version since then.
    #[test]
    fn the_editor_knows_the_lines_that_changed(lines in prop::collection::vec(line(), 1..8), actions in prop::collection::vec(action(), 1..40)) {
        let mut e = Editor::new(&lines.join("\n"));
        e.as_document(&e.text());
        let (first, start) = (e.lines.clone(), e.version());
        for a in actions {
            let (before, version) = (e.lines.clone(), e.version());
            apply(&mut e, a);
            let since = e.touched_since(version);
            prop_assert!(since.is_some(), "{:?}: the change of one action is known", a);
            prop_assert!(since.is_some_and(|s| describes(s, &before, &e.lines)), "{:?}: {:?} from {:?} to {:?}", a, since, before, e.lines);
            if let Some(since) = e.touched_since(start) {
                prop_assert!(describes(since, &first, &e.lines), "since the start: {:?}", since);
            }
        }
        prop_assert_eq!(e.touched_since(e.version()), Some(Since { same: e.lines.len(), after: 0 }), "no change since the version now");
        prop_assert_eq!(e.touched_since(e.version() + 1), None, "a later version is not known");
    }
}

// DOC-1, DOC-7 (D21-1): a line set from outside the editor names its own row as the change: the
// lines before it and after it stay the same, and a row past the end changes nothing.
#[test]
fn a_line_set_from_outside_names_its_row() {
    let mut e = Editor::new("one\ntwo\nthree\nfour");
    let v = e.version();
    assert!(e.set_line(2, "three, changed".into()));
    assert_eq!(e.lines, ["one", "two", "three, changed", "four"]);
    assert_eq!(e.touched_since(v), Some(Since { same: 2, after: 1 }));
    let v = e.version();
    assert!(!e.set_line(9, "none".into()), "no row 9");
    assert_eq!(e.version(), v, "no new version");
}

// DOC-7: an editor that takes the place of another one knows no change since a version of the
// other: its text can be any text.
#[test]
fn a_new_editor_knows_no_change_of_an_earlier_one() {
    let mut e = Editor::new("one\ntwo");
    e.insert('x');
    let v = e.version();
    let mut next = Editor::new("other\ntext").after(v);
    assert_eq!(next.touched_since(v), None);
    next.insert('y');
    assert_eq!(
        next.touched_since(v),
        None,
        "the versions before it are not its own"
    );
    assert!(
        next.touched_since(v + 1).is_some(),
        "its own versions are known"
    );
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // UNDO-16, BUDGET-1 (A6R-11): after any actions, a document of the own text of the editor has
    // that text as the text of its file, whether the loglet held it already or not; a new editor
    // of a document and one that takes the place of another hold it too.
    #[test]
    fn a_document_of_the_own_text_logs_that_text(lines in prop::collection::vec(line(), 1..8), actions in prop::collection::vec(action(), 0..40), before in 0u64..100) {
        let mut e = Editor::new(&lines.join("\n")).after(before);
        e.as_own_document();
        prop_assert_eq!(e.logged().to_string(), e.text(), "a new document");
        for a in actions {
            apply(&mut e, a);
            let mut own = e.clone();
            own.as_own_document();
            prop_assert_eq!(own.logged().to_string(), e.text(), "after {:?}", a);
        }
    }
}

// DOC-7, BUDGET-1 (A6R-11): the end of the text is trimmed in place, as `str::trim_end` trims it or
// as only its empty lines go: the change names only the last line that stays.
#[test]
fn the_end_of_the_text_is_trimmed_in_place() {
    for text in [
        "",
        "one",
        "one\n",
        "one  \n\n  \n",
        "one\ntwo \n",
        "  \n\n",
        "one\n\n\n",
        "a\n\nb",
    ] {
        for only_lines in [false, true] {
            let mut e = Editor::new(text);
            let v = e.version();
            let want = if only_lines {
                text.trim_end_matches('\n')
            } else {
                text.trim_end()
            };
            assert_eq!(
                e.trim_text_end(only_lines),
                want != text,
                "{text:?} {only_lines}"
            );
            assert_eq!(e.text(), want, "{text:?} {only_lines}");
            let last = e.lines.len() - 1;
            assert!(
                want == text
                    || e.touched_since(v)
                        == Some(Since {
                            same: last,
                            after: 0
                        }),
                "{text:?} {only_lines}: {:?}",
                e.touched_since(v)
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 500,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // UNDO-16, BUDGET-1 (A6R-42): a save after any actions, also after saves, an undo or a change
    // of another writer, makes the text of the editor with its end trimmed as `str::trim_end` trims
    // it and one new line, with the count of its lines, whichever lines it copies from the text of
    // the last save; the operation of the save in the loglet is the diff of the text of the last
    // save and the new text.
    #[test]
    fn a_save_makes_the_text_of_the_editor_and_its_diff(lines in prop::collection::vec(line(), 1..8), actions in prop::collection::vec((action(), any::<bool>()), 1..40), own in any::<bool>()) {
        let mut e = Editor::new(&lines.join("\n"));
        if own { e.as_own_document() } else { e.as_document(&e.text()) }
        for (a, save) in actions {
            apply(&mut e, a);
            if !save {
                continue;
            }
            let (old, text) = (e.logged().to_string(), e.text());
            let (body, whole) = e.saved_text();
            let want = format!("{}\n", text.trim_end());
            prop_assert_eq!(&*body, want.as_str(), "after {:?}", a);
            prop_assert_eq!(whole, text.trim_end() == text);
            prop_assert_eq!(body.lines(), Some(want.lines().count()));
            let (before, _) = e.history();
            e.flush(body.start(body.len() - 1), whole);
            let (log, logged) = e.history();
            prop_assert_eq!(&*logged, want.trim_end_matches('\n'));
            let diff = ot::Op::diff(&old, &logged);
            prop_assert_eq!(log.last(), if diff.is_noop() { before.last() } else { Some(&diff) }, "the save of {:?} over {:?}", logged, old);
        }
    }
}

// BUDGET-1 (A6R-42): a save makes its text in the bytes of the text before the last save when no
// other part holds them, and a save with no change since the last one shares its text.
#[test]
fn a_save_takes_the_bytes_of_an_older_text() {
    let save = |e: &mut Editor| {
        let (body, whole) = e.saved_text();
        e.flush(body.start(body.len() - 1), whole);
        body
    };
    let mut e = Editor::new("# A\n\none");
    e.as_own_document();
    (e.row, e.col) = (2, 3);
    let first = e.history().1.place();
    e.type_str("x");
    let second = save(&mut e);
    e.type_str("y");
    assert_eq!(
        save(&mut e).place(),
        first,
        "the bytes of the text before the last save"
    );
    e.type_str("z");
    let fourth = save(&mut e);
    assert_ne!(
        fourth.place(),
        second.place(),
        "a text that another part holds stays"
    );
    assert_eq!((&*second, &*fourth), ("# A\n\nonex\n", "# A\n\nonexyz\n"));
    let (again, whole) = e.saved_text();
    assert!(
        whole && again.place() == fourth.place() && again == fourth,
        "a save with no change shares the text of the last save"
    );
}

// BUDGET-1 (A6R-42): an editor of a document of `SPARE_FROM` bytes or more with no room for the text
// of its next save wants it; the save makes its text in the room that it took. A smaller document
// and one with room want none.
#[test]
fn a_large_document_takes_room_for_its_first_save() {
    let mut small = Editor::new("# A\n\none");
    small.as_own_document();
    assert_eq!(small.spare_wanted(), None);
    let mut e = Editor::new(&"a line of the note\n".repeat(SPARE_FROM / 19 + 1));
    e.as_own_document();
    let bytes = e.spare_wanted().expect("a large document wants room");
    assert!(bytes > e.text().len(), "room for {bytes} bytes");
    let room = shared::spare(bytes);
    let place = room.as_ptr() as usize;
    e.take_spare(room);
    assert_eq!(e.spare_wanted(), None, "the editor keeps room");
    e.type_str("x");
    let (body, _) = e.saved_text();
    assert_eq!(body.place(), place, "the save makes its text in the room");
}
