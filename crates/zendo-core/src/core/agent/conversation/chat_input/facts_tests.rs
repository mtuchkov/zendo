//! The facts of the chat pane, after its messages (COMP-2, COMP-4).
use crate::core::agent::conversation::chat_input::composer::{tools, window};
use crate::core::agent::conversation::chat_input::{ChatPane, ComposerMsg, EditMsg, Msg};
use crate::core::shared::agent::{Attachment, Command};
use crate::core::shared::chip_text::chip_ranges;
use crate::core::times;
use crate::keys::ChatAct;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn input(p: &mut ChatPane, session: usize, msg: ComposerMsg) {
    p.update(Msg::Input { session, msg }, times::now());
}

fn chip(
    p: &mut ChatPane,
    session: usize,
    base: &str,
    context: Option<&str>,
    attach: Option<Attachment>,
) {
    let msg = ComposerMsg::AddChip {
        base: base.into(),
        context: context.map(String::from),
        attach,
        at_end: true,
    };
    input(p, session, msg);
}

fn command(name: &str) -> Command {
    Command {
        name: name.into(),
        description: format!("the {name} command"),
        hint: None,
    }
}

// COMP-2, TEXT-1, SPEC-9, TEXT-10: the pane tells the text of the input of a slot, whether it is
// empty or blank, its rows at a width, its cursor and whether the cursor is in a code block; the
// input of another slot stays apart.
#[test]
fn the_pane_tells_the_text_of_an_input() {
    let mut p = ChatPane::default();
    assert!(p.input_empty(1) && p.input_blank(1), "a new input");
    input(&mut p, 1, ComposerMsg::TypeStr("one two three".into()));
    assert_eq!(p.input_text(1), "one two three");
    assert_eq!(p.input_rows(1, 4), 4, "wrapped at 4 chars");
    assert_eq!(p.input_rows(1, 80), 1);
    assert_eq!(p.input_cursor(1), (0, 13));
    assert!(!p.input_empty(1) && !p.input_blank(1));
    assert!(
        p.input_empty(0) && p.input_text(0).is_empty(),
        "the other slot"
    );
    assert_eq!(p.input_rows(0, 80), 1, "an empty input takes a row");
    input(&mut p, 2, ComposerMsg::Context("the delta".into()));
    assert!(
        p.input_empty(2) && !p.input_blank(2),
        "a context alone is no blank input"
    );
    input(&mut p, 3, ComposerMsg::TypeStr("```".into()));
    assert!(
        p.in_code(3) && !p.in_code(1),
        "the fence opens a code block (TEXT-10)"
    );
}

// PANES-37, TEXT-15: the pane tells the selected text of an input and whether its date selector is
// open.
#[test]
fn the_pane_tells_the_selection_and_the_date_selector() {
    let mut p = ChatPane::default();
    input(&mut p, 0, ComposerMsg::TypeStr("abc".into()));
    assert_eq!(p.input_selection(0), None);
    assert!(!p.input_selected(0));
    let act = |act| EditMsg::Act {
        act,
        width: 80,
        history: Vec::new(),
    };
    p.update(
        Msg::Edit {
            session: 0,
            msg: act(ChatAct::SelectHome),
        },
        times::now(),
    );
    assert_eq!(p.input_selection(0).as_deref(), Some("abc"));
    assert!(p.input_selected(0) && !p.input_selected(1));
    assert!(!p.date_open(0));
    let typed = |c| EditMsg::Type {
        c,
        dates: Default::default(),
    };
    p.update(
        Msg::Edit {
            session: 1,
            msg: typed('/'),
        },
        times::now(),
    );
    p.update(
        Msg::Edit {
            session: 1,
            msg: typed('/'),
        },
        times::now(),
    );
    assert!(p.date_open(1), "`//` opens the date selector");
}

// CLAUDE-57, CLAUDE-37, HISTORY-7, CLAUDE-49: the pane tells the labels of the chips, their
// texts and files, whether an image goes, the message for the history with its text chips, and
// what the context is about.
#[test]
fn the_pane_tells_the_chips_and_the_context() {
    let mut p = ChatPane::default();
    chip(&mut p, 0, "sel", Some("> text"), None);
    chip(
        &mut p,
        0,
        "otes/b.md",
        None,
        Some(Attachment::File("/r/notes/b.md".into())),
    );
    assert_eq!(p.chip_labels(0), ["⟦sel⟧", "⟦otes/b.md⟧"]);
    assert_eq!(p.chip_files(0), [PathBuf::from("/r/notes/b.md")]);
    assert_eq!(p.chip_text(0, "⟦sel⟧").as_deref(), Some("> text"));
    assert_eq!(p.chip_text(0, "⟦otes/b.md⟧"), None);
    assert_eq!(
        p.chip_file(0, "⟦otes/b.md⟧"),
        Some(PathBuf::from("/r/notes/b.md"))
    );
    assert_eq!(p.chip_file(0, "⟦sel⟧"), None);
    assert!(!p.sends_image(0));
    let (text, chips) = p.history_entry(0);
    assert_eq!(text, "⟦sel⟧  ", "a file chip does not go into the history");
    assert_eq!(
        chips.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(),
        ["⟦sel⟧"],
        "the text chips"
    );
    assert_eq!(p.context_about(0), None);
    input(&mut p, 0, ComposerMsg::Context("the delta".into()));
    assert_eq!(
        p.context_about(0),
        Some(""),
        "a context about nothing that was said"
    );
    let about = "the changes";
    input(
        &mut p,
        0,
        ComposerMsg::Default {
            question: "q".into(),
            about,
        },
    );
    assert_eq!(p.context_about(0), Some(about));
    assert!(p.chip_labels(1).is_empty(), "the other slot");
}

// CLAUDE-22, ADR 0027: the pane tells which suggestions show and the rows that they take: one for
// the line that says none matches, up to four, none while none shows.
#[test]
fn the_pane_tells_the_suggestions_that_show() {
    let mut p = ChatPane::default();
    let list = ["review", "recap", "rename", "redo", "rest"]
        .map(command)
        .to_vec();
    p.update(Msg::Commands(list), times::now());
    assert!(p.slash_commands(0).contains(&"review".to_string()));
    assert_eq!(p.pick_rows(0), 0);
    input(&mut p, 0, ComposerMsg::TypeStr("/re".into()));
    input(&mut p, 0, ComposerMsg::UpdateSlash);
    assert!(p.slash_open(0) && !p.at_open(0));
    assert_eq!(p.pick_rows(0), 4, "five hits take four rows");
    input(&mut p, 0, ComposerMsg::TypeStr("zz".into()));
    input(&mut p, 0, ComposerMsg::UpdateSlash);
    assert_eq!(p.pick_rows(0), 1, "the line that says none matches");
    input(&mut p, 1, ComposerMsg::TypeStr("see @".into()));
    input(
        &mut p,
        1,
        ComposerMsg::UpdateAt(vec!["a.md".into(), "b.md".into()]),
    );
    assert!(p.at_open(1) && !p.slash_open(1));
}

// TOOLS-3, TOOLS-6, CLAUDE-48, CLAUDE-50: the pane tells the cursor on the chat tools, the choice
// of the open document, and whether the chip window is open, with its scroll.
#[test]
fn the_pane_tells_the_tools_and_the_chip_window() {
    let mut p = ChatPane::default();
    let tools = |msg| Msg::Window {
        session: 0,
        msg: window::Msg::Tools(msg),
    };
    assert_eq!(p.tools_cursor(0), None);
    p.update(tools(tools::Msg::Enters { count: 1 }), times::now());
    assert_eq!(p.tools_cursor(0), Some(0));
    p.update(
        tools(tools::Msg::ToggleDoc {
            id: "notes/a.md".into(),
        }),
        times::now(),
    );
    assert!(p.doc_selected(0, "notes/a.md") && !p.doc_selected(0, "notes/b.md"));
    assert!(!p.chip_window_open(0) && p.chip_window_scroll(0).is_none());
    let show = window::Msg::Show {
        label: "out".into(),
        lines: vec!["one".into()],
    };
    p.update(
        Msg::Window {
            session: 0,
            msg: show,
        },
        times::now(),
    );
    assert!(p.chip_window_open(0));
    assert_eq!(p.chip_window_scroll(0), Some((0, 0)));
    assert!(!p.chip_window_open(1), "the other slot");
}

// CLAUDE-70, CLAUDE-23: a chip at the end of a long line goes whole to the next row of the input
// box, where it starts the row: the view, the rows of the box and the moves down use the same
// rows.
#[test]
fn a_chip_at_the_end_of_a_long_line_wraps_whole() {
    let mut p = ChatPane::default();
    input(
        &mut p,
        0,
        ComposerMsg::TypeStr("ask about the text ".into()),
    );
    chip(&mut p, 0, "о том, что было", Some("one\ntwo"), None);
    input(&mut p, 0, ComposerMsg::TypeStr("and more".into()));
    let text = p.input_text(0);
    let [(a, b)] = chip_ranges(&text)[..] else {
        panic!("one chip in {text:?}");
    };
    let view = p.view(0, 30, 5, &BTreeSet::new());
    let rows: Vec<(usize, usize)> = view.rows.iter().map(|&(_, s, e)| (s, e)).collect();
    assert!(
        rows.iter().any(|&(s, e)| s == a && b <= e),
        "the chip {a}..{b} starts a row and ends in it: {rows:?} of {text:?}"
    );
    assert_eq!(
        rows.len(),
        p.input_rows(0, 30),
        "the box has the rows of the view"
    );
    let act = |act| Msg::Edit {
        session: 0,
        msg: EditMsg::Act {
            act,
            width: 30,
            history: Vec::new(),
        },
    };
    p.update(act(ChatAct::Home), times::now());
    p.update(act(ChatAct::Down), times::now());
    assert_eq!(
        p.input_cursor(0),
        (0, a),
        "down goes to the row of the chip"
    );
}

// CLAUDE-70 (review): up and down, also with the selection, never put the cursor inside a chip:
// a row below that has a chip at the column of the cursor puts it on the nearer edge of the chip.
#[test]
fn a_move_down_stops_on_an_edge_of_a_chip() {
    for act in [ChatAct::Down, ChatAct::SelectDown] {
        let mut p = ChatPane::default();
        input(&mut p, 0, ComposerMsg::TypeStr("aaaa bb ".into()));
        chip(&mut p, 0, "c d e", None, None);
        input(&mut p, 0, ComposerMsg::TypeStr("f".into()));
        let text = p.input_text(0);
        let [(a, b)] = chip_ranges(&text)[..] else {
            panic!("one chip in {text:?}");
        };
        let key = |act| Msg::Edit {
            session: 0,
            msg: EditMsg::Act {
                act,
                width: 12,
                history: Vec::new(),
            },
        };
        p.update(key(ChatAct::Home), times::now());
        (0..4).for_each(|_| {
            p.update(key(ChatAct::Right), times::now());
        });
        p.update(key(act), times::now());
        let (_, col) = p.input_cursor(0);
        assert!(
            col <= a || b <= col,
            "{act:?}: the cursor {col} is inside the chip {a}..{b} of {text:?}"
        );
    }
}
