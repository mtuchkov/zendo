//! The views of the chat pane, after its messages (VIEW-1, COMP-4).
use crate::core::agent::conversation::chat_input::composer::window;
use crate::core::agent::conversation::chat_input::{ChatPane, ComposerMsg, Msg};
use crate::core::shared::agent::{Attachment, Command};
use crate::core::shared::input_view::{ChipHead, Picks};
use crate::core::times;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn input(p: &mut ChatPane, session: usize, msg: ComposerMsg) {
    p.update(Msg::Input { session, msg }, times::now());
}

// VIEW-1, TEXT-1, CLAUDE-57: the view of the input gives the rows around the cursor in a box of a
// width and a height, the whole lines of those rows, the place of the cursor, and the chips whose
// file is gone.
#[test]
fn the_view_of_the_input_gives_the_rows_that_show() {
    let mut p = ChatPane::default();
    input(
        &mut p,
        0,
        ComposerMsg::TypeStr("one\ntwo three four".into()),
    );
    let v = p.view(0, 6, 2, &BTreeSet::new());
    assert_eq!(v.rows.len(), 2, "two rows of the box");
    let last = *v.rows.last().expect("a row");
    assert_eq!(last.0, 1, "the box follows the cursor on the last line");
    assert_eq!(v.cursor.0, 1, "the cursor on the last row of the box");
    assert_eq!(v.lines[&1], "two three four", "the whole line");
    assert!(!v.lines.contains_key(&0), "a line that does not show");
    assert!(v.gone.is_empty());
    let file = PathBuf::from("/r/gone.md");
    input(
        &mut p,
        1,
        ComposerMsg::AddChip {
            base: "gone.md".into(),
            context: None,
            attach: Some(Attachment::File(file.clone())),
            at_end: true,
        },
    );
    let v = p.view(1, 40, 3, &BTreeSet::from([file]));
    assert_eq!(v.gone, ["⟦gone.md⟧"]);
    assert_eq!(v.rows, [(0, 0, "⟦gone.md⟧ ".chars().count())]);
}

// VIEW-1, CLAUDE-22, ADR 0027: the view of the suggestions gives the page of the selection, of the
// files of `@` before the slash commands, with the count of all hits.
#[test]
fn the_view_of_the_suggestions_gives_their_page() {
    let mut p = ChatPane::default();
    assert_eq!(p.picks(0), None);
    let command = |name: &str| Command {
        name: name.into(),
        description: format!("about {name}"),
        hint: None,
    };
    p.update(
        Msg::Commands(vec![command("review"), command("recap")]),
        times::now(),
    );
    input(&mut p, 0, ComposerMsg::TypeStr("/rev".into()));
    input(&mut p, 0, ComposerMsg::UpdateSlash);
    let Some(Picks::Slash {
        hits,
        sel,
        first,
        total,
    }) = p.picks(0)
    else {
        panic!("the slash commands show");
    };
    assert_eq!(hits, [("review".to_string(), "about review".to_string())]);
    assert_eq!((sel, first, total), (0, 0, 1));
    let files: Vec<PathBuf> = (0..6).map(|i| format!("f{i}.md").into()).collect();
    input(&mut p, 1, ComposerMsg::TypeStr("@f".into()));
    input(&mut p, 1, ComposerMsg::UpdateAt(Vec::new()));
    input(
        &mut p,
        1,
        ComposerMsg::FilesListed {
            files,
            named: Vec::new(),
        },
    );
    let Some(Picks::At {
        query,
        templates,
        hits,
        total,
        first,
        ..
    }) = p.picks(1)
    else {
        panic!("the files show");
    };
    assert_eq!(
        (query.as_str(), templates, total, first),
        ("f", false, 6, 0)
    );
    assert_eq!(hits.len(), 4, "a page of four");
}

// VIEW-1, CLAUDE-48, CLAUDE-49, CLAUDE-50: the view of the chip window gives its label, its style,
// its widest line, and the rows that show in a width and a height; none while it is closed.
#[test]
fn the_view_of_the_chip_window_gives_its_rows() {
    let mut p = ChatPane::default();
    assert_eq!(p.chip_window(0), None);
    assert_eq!(p.chip_window_rows(0, 10, 10), 0);
    assert!(p.chip_window_lines(0, 10, 10).is_empty());
    let lines = vec!["0123456789".into(), "ab".into()];
    let show = window::Msg::Show {
        label: "out".into(),
        lines,
    };
    p.update(
        Msg::Window {
            session: 0,
            msg: show,
        },
        times::now(),
    );
    let ChipHead { label, widest, .. } = p.chip_window(0).expect("the window");
    assert_eq!((label.as_str(), widest), ("out", 10));
    assert_eq!(
        p.chip_window_rows(0, 5, 10),
        3,
        "the long line takes two rows of 5"
    );
    assert_eq!(p.chip_window_rows(0, 5, 2), 2, "up to the most");
    let shown: Vec<String> = p
        .chip_window_lines(0, 5, 2)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    assert_eq!(shown, ["01234", "56789"]);
}

// VIEW-1, COMP-1: the view of the chat pane for a slot is the view of the composer of that slot,
// which the pane composes.
#[test]
fn the_view_of_a_slot_is_the_view_of_its_composer() {
    let mut p = ChatPane::default();
    input(&mut p, 1, ComposerMsg::TypeStr("a b c d e f".into()));
    let absent = BTreeSet::new();
    assert_eq!(p.view(1, 4, 2, &absent), p.composer(1).view(4, 2, &absent));
    assert_ne!(
        p.view(1, 4, 2, &absent),
        p.view(0, 4, 2, &absent),
        "another slot"
    );
}
