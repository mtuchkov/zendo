//! The chat inputs as the agent group publishes them, through the messages of the group (COMP-4).
use crate::core::agent::conversation;
use crate::core::agent::conversation::chat_input::{ComposerMsg, Msg as ChatMsg};
use crate::core::agent::{Agent, Msg};
use crate::core::shared::agent::{Attachment, Command, Event};
use crate::core::shared::input_view::Picks;
use crate::core::times;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn input(g: &mut Agent, n: usize, msg: ComposerMsg) {
    g.update(Msg::input(n, msg), times::now());
}

// COMP-2, COMP-4, TEXT-1, SPEC-9, CLAUDE-57, HISTORY-7: the group tells the facts of the input of
// a slot that the root decides with: its text, empty or blank, its rows, its cursor, its chips,
// the message for the history, and what its context is about; a tab of a side chat has its own.
#[test]
fn the_group_tells_the_facts_of_an_input() {
    let mut g = Agent::default();
    input(&mut g, 7, ComposerMsg::TypeStr("why ".into()));
    let file = Attachment::File("/r/a.md".into());
    let chip = ComposerMsg::AddChip {
        base: "a.md".into(),
        context: None,
        attach: Some(file),
        at_end: true,
    };
    input(&mut g, 7, chip);
    let text = ComposerMsg::AddChip {
        base: "sel".into(),
        context: Some("> x".into()),
        attach: None,
        at_end: true,
    };
    input(&mut g, 7, text);
    assert_eq!(g.input_text(7), "why ⟦a.md⟧ ⟦sel⟧ ");
    assert!(!g.input_empty(7) && !g.input_blank(7) && g.input_blank(0));
    assert_eq!(g.input_rows(7, 80), 1);
    assert_eq!(g.input_cursor(7), (0, g.input_text(7).chars().count()));
    assert_eq!(g.chip_labels(7), ["⟦a.md⟧", "⟦sel⟧"]);
    assert_eq!(g.chip_files(7), [PathBuf::from("/r/a.md")]);
    assert_eq!(g.chip_file(7, "⟦a.md⟧"), Some(PathBuf::from("/r/a.md")));
    assert_eq!(g.chip_text(7, "⟦sel⟧").as_deref(), Some("> x"));
    assert!(
        !g.sends_image_as_link(7)
            && g.input_selection(7).is_none()
            && !g.input_selected(7)
            && !g.in_code(7)
            && !g.date_open(7)
    );
    assert_eq!(g.history_entry(7).1.len(), 1, "the text chip");
    assert_eq!(g.context_about(7), None);
    input(&mut g, 7, ComposerMsg::Context("the delta".into()));
    assert_eq!(g.context_about(7), Some(""));
    assert_eq!(g.drafts_due_at(), None, "no tick saw the change yet");
}

// CLAUDE-37, CLAUDE-39, COMP-2 (#314): the group tells whether an image of the question of a slot
// goes as a file link: an image waits there for the question that goes, and the agent takes no
// images in a prompt.
#[test]
fn an_image_goes_as_a_link_only_to_an_agent_that_takes_none() {
    let image = || ComposerMsg::AddChip {
        base: "Image #1".into(),
        context: None,
        attach: Some(Attachment::Image("/tmp/a.png".into())),
        at_end: true,
    };
    let told = |images: bool| {
        let mut g = Agent::default();
        input(&mut g, 0, image());
        input(&mut g, 0, ComposerMsg::TakeQuestion(BTreeSet::new()));
        let ready = Event::Ready {
            agent: "claude".into(),
            can_load: true,
            can_image: images,
            can_fork: true,
            can_instructions: true,
        };
        g.update(Msg::from(ready), times::now());
        (g.sends_image_as_link(0), g.sends_image_as_link(1))
    };
    assert_eq!(told(false), (true, false), "only the input with the image");
    assert_eq!(told(true), (false, false), "the agent takes images");
}

// COMP-2, CLAUDE-22, TOOLS-3, TOOLS-6, CLAUDE-48, CLAUDE-50: the group tells which suggestions show
// and their rows, the commands that an input knows, the cursor on the tools and the choice of the
// document, and the chip window with its scroll.
#[test]
fn the_group_tells_the_suggestions_the_tools_and_the_window() {
    let mut g = Agent::default();
    let review = Command {
        name: "review".into(),
        description: "review it".into(),
        hint: None,
    };
    g.update(
        Msg::Conversation(conversation::Msg::Chat(ChatMsg::Commands(vec![review]))),
        times::now(),
    );
    assert!(g.slash_commands(0).contains(&"review".to_string()));
    input(&mut g, 0, ComposerMsg::TypeStr("/rev".into()));
    input(&mut g, 0, ComposerMsg::UpdateSlash);
    assert!(g.slash_open(0) && !g.at_open(0));
    assert_eq!(g.pick_rows(0), 1);
    g.update(Msg::tools_enter(0, 1), times::now());
    g.update(Msg::tools_toggle(0, "a.md".into()), times::now());
    assert_eq!(g.tools_cursor(0), Some(0));
    assert!(g.doc_selected(0, "a.md"));
    assert!(!g.chip_window_open(0));
    let show = Msg::chip_show(0, "out".into(), vec!["one".into()]);
    g.update(show, times::now());
    assert!(g.chip_window_open(0));
    assert_eq!(g.chip_window_scroll(0), Some((0, 0)));
}

// VIEW-1, COMP-2: the group passes on the views of the input as plain data: the rows of the box,
// the page of the suggestions, and the head and the rows of the chip window.
#[test]
fn the_group_passes_on_the_views_of_an_input() {
    let mut g = Agent::default();
    input(&mut g, 1, ComposerMsg::TypeStr("hello".into()));
    let v = g.input_view(1, 20, 2, &BTreeSet::new());
    assert_eq!(v.lines[&0], "hello");
    assert_eq!((v.rows.clone(), v.cursor), (vec![(0, 0, 5)], (0, 5)));
    assert_eq!(g.picks(1), None);
    let review = Command {
        name: "review".into(),
        description: "review it".into(),
        hint: None,
    };
    g.update(
        Msg::Conversation(conversation::Msg::Chat(ChatMsg::Commands(vec![review]))),
        times::now(),
    );
    input(&mut g, 2, ComposerMsg::TypeStr("/re".into()));
    input(&mut g, 2, ComposerMsg::UpdateSlash);
    assert!(matches!(g.picks(2), Some(Picks::Slash { total: 1, .. })));
    let show = Msg::chip_show(1, "out".into(), vec!["one".into(), "two".into()]);
    g.update(show, times::now());
    assert_eq!(g.chip_window(1).map(|h| h.widest), Some(3));
    assert_eq!(g.chip_window_rows(1, 10, 10), 2);
    assert_eq!(g.chip_window_lines(1, 10, 1), [("one".to_string(), false)]);
}

// TEXT-1, HISTORY-5, COMP-5: the group moves the cursor of an input by one row with the message of
// its constructor: up to the first row of two, and down again, without the history.
#[test]
fn the_cursor_of_an_input_moves_by_one_row() {
    let mut g = Agent::default();
    g.update(Msg::input_type(7, "one\ntwo".into()), times::now());
    assert_eq!(g.input_cursor(7), (1, 3));
    g.update(Msg::edit_move(7, true, 80), times::now());
    assert_eq!(g.input_cursor(7).0, 0, "up to the first row");
    g.update(Msg::edit_move(7, false, 80), times::now());
    assert_eq!(g.input_cursor(7).0, 1, "down to the last row");
}
