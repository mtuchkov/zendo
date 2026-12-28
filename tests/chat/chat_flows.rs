//! Flows of the chat: one thread for every file, the file that goes with a question, slash
//! commands, and the keys of the chat input.
use crate::common;
use common::{app, draw, key, repo, select_open_document, typ, until};
use ratatui::backend::TestBackend;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{fs, thread};
use zendo::core::app::query;
use zendo::core::app::{
    CHAT_KEY, Cmd, DELTA_QUESTION, Focus, Item, PasteInto, SAY_HERE, TAB_PAUSE, info,
};
use zendo::core::docs;
use zendo::core::shared::read_place;
use zendo::core::{agent, app as core_app, ui};
use zendo::docs::delta;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, Pane};
use zendo::runtime::Driver as App;
use zendo::setup::state::load as load_state;
use zendo::text::terminal;

const A: &str = "docs/notes/2026-11-12-a.md";
const B: &str = "docs/notes/2026-11-12-b.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![(A, "# A\n\n- one\n"), (B, "# B\n\n- two\n")]
}

/// The text of the agent after the last question.
fn last_answer(a: &App) -> String {
    let items = query::agent(a).threads()[CHAT_KEY].items();
    let from = items
        .iter()
        .rposition(|i| matches!(i, Item::User(_)))
        .unwrap_or(0);
    items
        .iter_from(from)
        .filter_map(|i| {
            if let Item::Agent(s) = i {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect()
}

/// Ask in the chat and wait until the turn ends; the edit of the mock agent goes in at once.
async fn ask(a: &mut App, q: &str) -> String {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    last_answer(a)
}

// CLAUDE-5, CLAUDE-26: one thread for all files: the file on screen goes with a question when it did not go with one
// of the last 20 questions.
#[tokio::test]
async fn one_thread_for_every_file_and_the_file_goes_once() {
    let root = repo("chat-one-thread", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    select_open_document(&mut a);
    let first = ask(&mut a, "what is in it").await;
    assert!(
        first.contains("file link") && first.contains("2026-11-12-a.md"),
        "the file goes with the first question: {first}"
    );
    let again = ask(&mut a, "and now").await;
    assert!(
        !again.contains("file link"),
        "not again for the same file: {again}"
    );
    a.open_file(root.join(B));
    a.open_panel();
    select_open_document(&mut a);
    let other = ask(&mut a, "and this one").await;
    assert!(
        other.contains("2026-11-12-b.md"),
        "the other file goes with its first question: {other}"
    );
    let users = query::agent(&a).threads()[CHAT_KEY]
        .items()
        .iter()
        .filter(|i| matches!(i, Item::User(_)))
        .count();
    assert_eq!(users, 3, "one thread has all the questions");
    assert_eq!(
        query::agent(&a)
            .threads()
            .keys()
            .filter(|k| !k.starts_with("(recap)"))
            .count(),
        1,
        "{:?}",
        query::agent(&a).threads().keys().collect::<Vec<_>>()
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-58: the header of the chat names the agent, and `ALL NOTES` for a question across all
// notes; it does not name the open document.
#[tokio::test]
async fn the_chat_header_does_not_name_the_open_document() {
    let root = repo("chat-header", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    let screen = draw(&mut a, 160, 30);
    assert!(!screen.iter().any(|r| r.contains("THIS ")), "{screen:#?}");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-15, CLAUDE-30: the status bar names ctrl-j for a new line: a terminal without the kitty
// keyboard protocol sends shift-enter as enter. alt-enter sends (TEXT-10). PANES-33: the badge of the
// chat pane is `CHAT`.
#[tokio::test]
async fn ctrl_j_is_a_new_line_and_the_status_bar_says_so() {
    let root = repo("chat-alt-enter", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    let screen = draw(&mut a, 160, 30);
    let bar = screen.iter().rev().find(|r| r.contains(" CHAT ")).unwrap();
    assert!(bar.contains("^j new line"), "{bar}");
    typ(&mut a, "one");
    a.on_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL));
    typ(&mut a, "two");
    assert_eq!(common::input::text(&a), "one\ntwo");
    key(&mut a, KeyCode::Left);
    key(&mut a, KeyCode::Left);
    typ(&mut a, "x");
    assert_eq!(
        common::input::text(&a),
        "one\ntxwo",
        "left moves back one char"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-28, CLAUDE-34 (issue #103): a path after a space, such as `/tmp/x`, matches no command,
// so no list opens: `up` moves the cursor a line up and `esc` leaves the input, as with no `/`.
#[tokio::test]
async fn a_path_after_a_space_opens_no_list_and_keeps_the_keys() {
    let root = repo("chat-slash-path", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    until(&mut a, "the slash commands of the agent", |a| {
        common::input::slash_commands(a)
            .iter()
            .any(|name| name == "review")
    })
    .await;
    a.focus_on(Focus::Claude);
    typ(&mut a, "first");
    a.on_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL));
    typ(&mut a, "see /tmp/x");
    assert!(
        !common::input::slash_open(&a),
        "no command matches `/tmp/x`"
    );
    key(&mut a, KeyCode::Up);
    assert_eq!(
        common::input::cursor(&a).0,
        0,
        "`up` moves the cursor a line up"
    );
    key(&mut a, KeyCode::Esc);
    assert_ne!(query::focus(&a), Focus::Claude, "`esc` leaves the input");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-28: slash commands pass through: the list comes from the agent, `/` shows it, `tab` takes one, and
// the command goes to the agent as typed. The `/new` of zendo shows in place of the `/new` of the agent
// (ADR 0027). After a space, `/` shows only the commands of the agent (issue #103).
#[tokio::test]
async fn slash_commands_come_from_the_agent_and_go_to_it_as_typed() {
    let root = repo("chat-slash", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    until(&mut a, "the slash commands of the agent", |a| {
        common::input::slash_commands(a)
            .iter()
            .any(|name| name == "review")
    })
    .await;
    a.focus_on(Focus::Claude);
    typ(&mut a, "/ne");
    let screen = draw(&mut a, 160, 30);
    assert!(
        screen
            .iter()
            .any(|r| r.contains("/new") && r.contains("a new thread")),
        "{screen:#?}"
    );
    assert!(
        !screen.iter().any(|r| r.contains("the new of the agent")),
        "{screen:#?}"
    );
    a.composer(agent::Msg::input_take_text);
    typ(&mut a, "/si");
    let screen = draw(&mut a, 160, 30);
    assert!(
        screen
            .iter()
            .any(|r| r.contains("/side") && r.contains("a side chat")),
        "`/side` of zendo (issue #103): {screen:#?}"
    );
    a.composer(agent::Msg::input_take_text);
    typ(&mut a, "first the risks, then /");
    let names = common::input::slash_hits(&a).unwrap_or_default();
    assert!(
        names.contains(&"review".to_string()) && !names.contains(&"new".to_string()),
        "after a space only the commands of the agent: {names:?}"
    );
    a.composer(agent::Msg::input_take_text);
    typ(&mut a, "/rev");
    assert!(
        common::input::slash_open(&a),
        "`/` and a part of a name show the commands"
    );
    let screen = draw(&mut a, 160, 30);
    assert!(
        screen
            .iter()
            .any(|r| r.contains("/review") && r.contains("review the note")),
        "{screen:#?}"
    );
    key(&mut a, KeyCode::Tab);
    assert_eq!(common::input::text(&a), "/review ");
    assert!(!common::input::slash_open(&a));
    typ(&mut a, "the risks");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the answer of the command", |a| {
        query::agent(a).threads()[CHAT_KEY].busy().is_none()
            && last_answer(a).contains("ran the command")
    })
    .await;
    assert_eq!(
        last_answer(&a),
        "ran the command: /review the risks",
        "no context before the command"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-27, CLAUDE-6: the chat shows the last session when it opens, before the first question.
// The last session got a question, so its ID is kept (CLAUDE-40).
#[tokio::test]
async fn the_chat_shows_the_last_session_when_it_opens() {
    let root = repo("chat-resume", &files());
    let mut a = app(&root);
    a.open_panel();
    ask(&mut a, "first").await;
    drop(a);
    let mut b = app(&root);
    b.open_panel();
    until(&mut b, "the replayed history", |b| {
        query::agent(b).threads().get(CHAT_KEY).is_some_and(|t| {
            t.items()
                .iter()
                .any(|i| matches!(i, Item::Agent(s) if s.contains("replayed")))
        })
    })
    .await;
    let screen = draw(&mut b, 160, 30);
    let row = |s: &str| {
        screen
            .iter()
            .position(|r| r.contains(s))
            .unwrap_or_else(|| panic!("{s}: {screen:#?}"))
    };
    assert!(
        row("(earlier question)") < row("(earlier answer"),
        "the question comes before its answer: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-29: tab from the chat input goes to the transcript; the selection keys of read mode work
// there; `y` copies and `a` adds the text to the input as a chip of its own color.
#[tokio::test]
async fn tab_goes_to_the_transcript_to_select_copy_and_add() {
    let root = repo("chat-transcript", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    ask(&mut a, "what is in it").await;
    draw(&mut a, 160, 30);
    key(&mut a, KeyCode::Tab);
    assert!(
        query::agent(&a).transcript_on() && query::focus(&a) == Focus::Claude,
        "tab: the transcript"
    );
    let bar = draw(&mut a, 160, 30)
        .into_iter()
        .rev()
        .find(|r| r.contains("TRANSCRIPT"))
        .unwrap_or_default();
    assert!(bar.contains("y copy") && bar.contains("a to chat"), "{bar}");
    while !cursor_row(&a).trim_start().starts_with("› what is in it") {
        key(&mut a, KeyCode::Char('k'));
    }
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.clip(), Some("what is in it"), "no selection: the message");
    a.take_clip();
    let alt_shift = KeyModifiers::ALT | KeyModifiers::SHIFT;
    let row = cursor_row(&a);
    let at = query::agent(&a).transcript_cursor().0;
    a.agent_msg(agent::Msg::view_place(
        at,
        row[..row.find("what").unwrap()].chars().count(),
    ));
    a.on_key(KeyEvent::new(KeyCode::Char('L'), alt_shift));
    key(&mut a, KeyCode::Char('h'));
    key(&mut a, KeyCode::Char('h'));
    key(&mut a, KeyCode::Char('a'));
    assert!(
        common::input::text(&a).contains("⟦↩ what · 1 line⟧"),
        "a chip of the chat (CLAUDE-41): {}",
        common::input::text(&a)
    );
    assert!(
        common::input::chip_texts(&a)
            .iter()
            .any(|x| x.contains("> what"))
    );
    the_chip_of_the_chat_has_its_own_color(&mut a);
    key(&mut a, KeyCode::Esc);
    assert!(!query::agent(&a).transcript_on(), "esc: back to the input");
    let _ = fs::remove_dir_all(&root);
}

/// The text of the row of the cursor of the transcript.
fn cursor_row(a: &App) -> String {
    query::agent(a).transcript_row(query::agent(a).transcript_cursor().0)
}

/// A chip of the chat on the screen has its own color (CLAUDE-41).
fn the_chip_of_the_chat_has_its_own_color(a: &mut App) {
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let at = (0..30u16)
        .flat_map(|y| (0..160u16).map(move |x| (x, y)))
        .find(|p| buf[*p].symbol() == "↩")
        .expect("the chip on the screen");
    assert_eq!(
        buf[at].bg,
        info::theme(a).add,
        "a chip of the chat has its own color"
    );
}

// NOTE-25, NOTE-33, CLAUDE-86, CLAUDE-87: say here puts a chip with the line and the column of the
// mark in the input, and after it the default question as selected text; enter sends them as the
// input shows them.
#[tokio::test]
async fn say_here_is_a_chip_with_the_line_and_a_selected_default_question() {
    let root = repo("chat-say", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    draw(&mut a, 140, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.contains("one"))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    a.on_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::ALT));
    assert_eq!(
        (common::input::text(&a), common::input::selection(&a)),
        (
            format!("⟦write here :3:3⟧ {SAY_HERE}"),
            Some(SAY_HERE.into())
        ),
        "the question shows selected after the chip"
    );
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the question in the chat", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| !t.items().is_empty())
    })
    .await;
    let asked = query::agent(&a).threads()[CHAT_KEY]
        .items()
        .iter()
        .find_map(|i| {
            if let Item::User(s) = i {
                Some(s.clone())
            } else {
                None
            }
        })
        .unwrap();
    // The transcript keeps the label of the chip and its text (CLAUDE-62).
    assert!(
        asked.starts_with("⟦write here :3:3\u{2063}")
            && asked.ends_with(&format!("⟧ {}", SAY_HERE)),
        "{asked}"
    );
    let _ = fs::remove_dir_all(&root);
}

// NOTE-5, CLAUDE-86: the ask about the selection puts its default question into the input as
// selected text; the first typed char takes its place, and only the typed text goes.
#[tokio::test]
async fn the_ask_about_the_selection_shows_its_question_selected() {
    let root = repo("chat-ask-selection", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    draw(&mut a, 140, 30);
    let ask_key = common::key_of(&a, Pane::Read, "ask");
    a.on_key(ask_key);
    let question = common::input::text(&a);
    assert!(
        !question.is_empty() && common::input::selection(&a) == Some(question.clone()),
        "the question shows selected: {question:?}"
    );
    let answer = ask(&mut a, "why").await;
    assert!(
        answer.contains("You asked: \"why\"") && !answer.contains(&question),
        "{answer}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-86: the default question in the input shows in the selection color of the text, as a
// selection of the note does: the user sees that a typed char takes its place.
#[tokio::test]
async fn the_default_question_shows_in_the_selection_color() {
    let root = repo("chat-ask-colored", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    draw(&mut a, 160, 30);
    a.on_key(common::key_of(&a, Pane::Read, "ask"));
    let question = common::input::text(&a);
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let t = info::theme(&a);
    let sel = delta::mix(t.bg, t.acc2, ui::SELECTION);
    let lit: String = (0..30u16)
        .flat_map(|y| (0..160u16).map(move |x| (x, y)))
        .filter(|p| buf[*p].bg == sel)
        .map(|p| buf[p].symbol().to_string())
        .collect();
    let bare = |s: &str| s.split_whitespace().collect::<String>();
    assert_eq!(bare(&lit), bare(&question), "the question is lit");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-71, PANES-28: with the default question deleted, the hint of the empty input names no
// send key, and the send key asks nothing: no hidden question goes in its place.
#[tokio::test]
async fn a_deleted_default_question_leaves_no_send_in_the_hint() {
    let root = repo("chat-ask-deleted", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    draw(&mut a, 140, 30);
    a.on_key(common::key_of(&a, Pane::Read, "ask"));
    a.focus_on(Focus::Claude);
    a.on_key(common::key_of(&a, Pane::Chat, "delete"));
    assert_eq!(common::input::text(&a), "", "the question is deleted");
    let s = draw(&mut a, 400, 30).join("\n");
    assert!(
        s.contains("ask about the selection") && !s.contains("or press"),
        "{s}"
    );
    a.on_key(common::key_of(&a, Pane::Chat, "send"));
    let asked = query::agent(&a)
        .threads()
        .get(CHAT_KEY)
        .is_some_and(|t| t.items().iter().any(|i| matches!(i, Item::User(_))));
    assert!(!asked, "the send asks nothing");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-31, CLAUDE-32, TERM-41: five agent sessions; F6 to F10 choose one, alt-] the next, after
// the last the F5 terminal, then the first; each has its own thread; the buttons stand in a row and
// show the active one in the accent color.
#[tokio::test]
async fn five_agent_sessions_with_f6_to_f10_and_alt_bracket() {
    let root = repo("chat-sessions", &files());
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.open_file(root.join(A));
    a.open_panel();
    ask(&mut a, "first session").await;
    key(&mut a, KeyCode::F(8));
    assert_eq!(
        (query::state(&a).session, info::key(&a)),
        (2, "(chat 3)".to_string())
    );
    assert!(
        query::agent(&a).chat_shown()
            && query::agent(&a)
                .threads()
                .get("(chat 3)")
                .is_none_or(|t| !t.items().iter().any(|i| matches!(i, Item::User(_)))),
        "its own thread"
    );
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let find = |s: &str| {
        (0..30u16)
            .flat_map(|y| (0..159u16).map(move |x| (x, y)))
            .find(|p| buf[*p].symbol() == &s[..1] && buf[(p.0 + 1, p.1)].symbol() == &s[1..])
            .unwrap_or_else(|| panic!("{s}"))
    };
    let (f6, f8) = (find("F6"), find("F8"));
    assert!(f6.1 == f8.1 && f6.0 < f8.0, "in one row");
    assert_eq!(
        (buf[f8].bg, buf[f6].bg),
        (info::theme(&a).acc, info::theme(&a).acc3),
        "the active one in the accent color, session 0 in the third accent"
    );
    assert_eq!(
        buf[find("F7")].bg,
        info::theme(&a).acc2,
        "the others in the second accent"
    );
    for want in [
        (3, None),
        (4, None),
        (4, Some(terminal::shell(0))),
        (0, None),
    ] {
        a.on_key(KeyEvent::new(KeyCode::Char(']'), KeyModifiers::ALT));
        let (session, pane) = (query::state(&a).session, query::agent(&a).pane_slot());
        assert_eq!((session, pane), want);
    }
    a.stop_all();
    assert!(
        query::agent(&a).threads()[CHAT_KEY]
            .items()
            .iter()
            .any(|i| matches!(i, Item::User(s) if s == "first session")),
        "the first thread is still there"
    );
    assert_eq!(
        query::state(&app(&root)).session,
        0,
        "kept for the repository"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-31: alt and an F key work too, where the terminal takes the F key; the button shows the F key.
#[tokio::test]
async fn alt_and_an_f_key_choose_a_session_too() {
    let root = repo("chat-alt-f", &files());
    let mut a = app(&root);
    a.on_key(KeyEvent::new(KeyCode::F(10), KeyModifiers::ALT));
    assert_eq!(query::state(&a).session, 4);
    let screen = draw(&mut a, 160, 30);
    assert!(
        screen.iter().any(|r| r.trim_end().ends_with("F10")),
        "the button says F10: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-33: the agent edits the file at once: no question to the user, and no diff in the chat.
#[tokio::test]
async fn edit_is_applied_without_a_question() {
    let root = repo("chat-no-question", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    select_open_document(&mut a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "what is missing");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn", |a| {
        query::agent(a)
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy().is_none() && !t.items().is_empty())
    })
    .await;
    let text = fs::read_to_string(root.join(A)).unwrap();
    assert!(
        text.contains("- WHEN the mock agent"),
        "the edit is in the file: {text}"
    );
    draw(&mut a, 160, 50);
    let agent = query::agent(&a);
    let chat = (0..agent.transcript_rows())
        .map(|r| agent.transcript_row(r))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !chat.contains("WHEN the mock agent") && !chat.contains("discard"),
        "no diff and no question in the chat:\n{chat}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Where the keys go: the chat input, its transcript, or another pane.
fn place(a: &App) -> &'static str {
    match query::focus(a) {
        Focus::Claude if query::agent(a).transcript_on() => "transcript",
        Focus::Claude => "chat",
        Focus::Note => "note",
        Focus::Delta => "delta",
        Focus::Tree => "tree",
    }
}

/// Press `tab` once for each place, and check that the keys go there.
fn tabs(a: &mut App, places: &[&str]) {
    for want in places {
        key(a, KeyCode::Tab);
        assert_eq!(place(a), *want, "tab");
    }
}

/// A tab after a pause of `TAB_PAUSE` with no key, and the place where it goes: the pause starts
/// a new run of tabs. The time of the test passes; it does not go back (S81-60).
fn tab_after_pause(a: &mut App, want: &str) {
    a.pass(TAB_PAUSE);
    key(a, KeyCode::Tab);
    assert_eq!(place(a), want, "the tab after a pause");
}

// CLAUDE-36: the chat input and its transcript are a pair. The first tab of a run goes to the other
// pane of the pair; more tabs go around the panes, and back into the chat at the pane where the run
// started. Another key or a pause starts a new run.
#[tokio::test]
async fn the_first_tab_goes_to_the_sister_pane_of_the_chat() {
    let root = repo("chat-tab-pair", &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    draw(&mut a, 160, 30);
    assert_eq!(place(&a), "chat");
    tabs(&mut a, &["transcript", "note", "chat", "transcript"]);
    key(&mut a, KeyCode::Char('k'));
    tabs(&mut a, &["chat", "note", "transcript", "chat", "note"]);
    tabs(&mut a, &["transcript", "chat"]);
    typ(&mut a, "x");
    tabs(&mut a, &["transcript", "note"]);
    tab_after_pause(&mut a, "chat");
    tabs(&mut a, &["transcript"]);
    tab_after_pause(&mut a, "chat");
    tabs(&mut a, &["note", "transcript"]);
    let _ = fs::remove_dir_all(&root);
}

/// The session ID that zendo keeps in the repository for the active thread.
fn kept(a: &App) -> Option<String> {
    load_state(&query::cfg(a).root).session(&query::cfg(a).threads_key(), &info::key(a))
}

// CLAUDE-40: a session that the chat opens and that gets no question leaves no session ID, so the
// next start does not try to resume a thread that has no messages. The first question keeps it.
#[tokio::test]
async fn a_session_id_is_kept_only_after_the_first_question() {
    let root = repo("chat-keep-after-question", &files());
    let mut a = app(&root);
    a.open_panel();
    until(&mut a, "the session of the thread", |a| {
        query::agent(a)
            .threads()
            .get(&info::key(a))
            .is_some_and(|t| t.session().is_some())
    })
    .await;
    assert_eq!(
        kept(&a),
        None,
        "an opened session without a question is not kept"
    );
    let k = info::key(&a);
    a.focus_on(Focus::Claude);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Enter);
    until(&mut a, "the end of the turn with an answer", |a| {
        query::agent(a)
            .threads()
            .get(&info::key(a))
            .is_some_and(|t| {
                t.busy().is_none() && t.items().iter().any(|i| matches!(i, Item::Agent(_)))
            })
    })
    .await;
    assert_eq!(
        kept(&a),
        query::agent(&a).threads()[&k].session().map(String::from),
        "the first question keeps the session ID"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The clipboard of the system has the image `png` for the paste key of the chat input (CLAUDE-17).
fn paste_image(a: &mut App, png: PathBuf) {
    a.send(core_app::Msg::Clipboard {
        into: PasteInto::Chat,
        image: Some(png),
        text: None,
        files: None,
    });
}

// CLAUDE-17: an image pasted from the clipboard is the chip `Image #n`, n the lowest number that no
// chip in the input has.
#[tokio::test]
async fn pasted_images_are_numbered_chips() {
    let root = repo("chat-image-chips", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    let png = |n: &str| root.join(format!("docs/{n}.png"));
    paste_image(&mut a, png("paste-1"));
    paste_image(&mut a, png("paste-2"));
    assert_eq!(common::input::text(&a), "⟦Image #1⟧ ⟦Image #2⟧ ");
    // Delete the first chip with the key, as the user does.
    a.focus_on(Focus::Claude);
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::Delete);
    key(&mut a, KeyCode::End);
    paste_image(&mut a, png("paste-3"));
    assert!(
        common::input::text(&a).ends_with("⟦Image #1⟧ "),
        "the free number: {}",
        common::input::text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-37, CLAUDE-38, CLAUDE-39: the chip of a pasted image says `Image #n` until the name model
// names the image, then `Image: <name>`; the mock agent names an image `red button`. An agent without images gets no
// question for a name.
#[tokio::test(flavor = "multi_thread")]
async fn a_pasted_image_gets_its_name_from_the_name_model() {
    let root = repo("chat-image-name", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    until(&mut a, "the images of the agent", |a| {
        query::agent(a).takes_images()
    })
    .await;
    let png = root.join("docs/paste.png");
    fs::write(&png, [0x89, b'P', b'N', b'G']).unwrap();
    paste_image(&mut a, png.clone());
    assert_eq!(
        common::input::text(&a),
        "⟦Image #1⟧ ",
        "the number until the name comes"
    );
    typ(&mut a, "what is it");
    until(&mut a, "the text in the chat input", |a| {
        common::input::text(a).contains("red button")
    })
    .await;
    assert_eq!(common::input::text(&a), "⟦Image: red button⟧ what is it");
    assert_eq!(common::input::chips(&a), ["⟦Image: red button⟧"]);
    assert!(
        query::agent(&a)
            .threads()
            .values()
            .all(|t| t.items().is_empty()),
        "no message in a thread"
    );
    let name = query::agent(&a).agent_name().unwrap_or_default();
    a.agent_msg(agent::Msg::agent_ready(name, false, true, true));
    a.send_waiting(core_app::Msg::Clipboard {
        into: PasteInto::Chat,
        image: Some(png),
        text: None,
        files: None,
    });
    let asked = a.waiting().iter().any(|c| {
        matches!(
            c,
            Cmd::Agent(agent::Cmd::Launch(_) | agent::Cmd::Send(_) | agent::Cmd::Light(_))
        )
    });
    assert!(!asked, "no question without images: {:?}", a.waiting());
    assert!(
        common::input::text(&a).ends_with("⟦Image #1⟧ "),
        "{}",
        common::input::text(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-59, CLAUDE-61: a text chip goes at its place in the question, as `⟦` and its text with
// the line of its source; the marks in the pasted text are escaped.
#[tokio::test]
async fn a_text_chip_goes_at_its_place_in_brackets() {
    let root = repo("chat-chip-inline", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "before ");
    a.on_paste("one ⟦x⟧\ntwo\n".into());
    let answer = ask(&mut a, "after").await;
    assert!(
        answer.contains("before ⟦Text that the user pasted:\n> one \\⟦x\\⟧\n> two⟧ after"),
        "{answer}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-71: a pasted text sent alone goes as its chip, with no question of zendo after it
// (issue #78).
#[tokio::test]
async fn a_pasted_text_sent_alone_goes_without_a_question_of_zendo() {
    let root = repo("chat-chip-alone", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    a.on_paste("one\ntwo\n".into());
    let answer = ask(&mut a, "").await;
    assert!(
        answer.contains("⟦Text that the user pasted:\n> one\n> two⟧")
            && !answer.contains(DELTA_QUESTION),
        "{answer}"
    );
    let asked = query::agent(&a).threads()[CHAT_KEY]
        .items()
        .iter()
        .find_map(|i| match i {
            Item::User(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap();
    assert!(asked.ends_with('⟧'), "only the chip in the chat: {asked}");
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-60: a chip that brings only a file goes as its label, with the file attached.
#[tokio::test]
async fn a_file_chip_goes_as_its_label_with_the_file() {
    let root = repo("chat-chip-file", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    a.on_paste(root.join(B).display().to_string());
    let answer = ask(&mut a, "what is in it").await;
    assert!(
        answer.contains("⟦otes/2026-11-12⟧ what is in it")
            && answer.contains("file link")
            && answer.contains("2026-11-12-b.md"),
        "{answer}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-61: the marks in a pasted text, and in a text that the user adds to the chat, are
// escaped; an escaped mark is text, not a chip.
#[tokio::test]
async fn marks_in_a_pasted_or_added_text_are_escaped() {
    let root = repo("chat-escapes", &[(A, "# A\n\nThe ⟦y⟧ mark\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    a.focus_on(Focus::Claude);
    a.on_paste("a ⟦b⟧".into());
    assert_eq!(common::input::text(&a), "a \\⟦b\\⟧");
    // The text of an escaped mark finds no chip either: `chips_tests.rs` of the core checks it.
    assert!(
        common::input::chips(&a).is_empty(),
        "an escaped mark is no chip"
    );
    a.focus_on(Focus::Note);
    draw(&mut a, 120, 30);
    let at = common::shown(&a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The "))
        .unwrap();
    a.reader(docs::Msg::read_place(at, 0));
    a.on_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::ALT));
    let label = common::input::chips(&a).pop().expect("a chip of the line");
    let context = common::input::chip_text(&a, &label);
    assert!(
        context
            .as_deref()
            .is_some_and(|c| c.contains("> The \\⟦y\\⟧ mark")),
        "{label}: {context:?}"
    );
    assert!(
        !label.contains('⟦') || label.matches('⟦').count() == 1,
        "the label has no mark of its own: {label}"
    );
    let _ = fs::remove_dir_all(&root);
}

// AGENTSET-1, AGENTSET-3, AGENTSET-4, AGENTSET-6: the mock agent offers the settings `model` and
// `reasoning_effort`, as Codex does, lists no command for them, and refuses the model `broken`.
// zendo lists `/model`, `/models` and `/effort` and does them itself.
#[tokio::test]
async fn zendo_sets_the_model_and_the_effort_when_the_agent_has_no_command() {
    let root = repo("chat-settings", &files());
    let mut a = app(&root);
    a.open_panel();
    let listed = |a: &App, name: &str| common::input::slash_commands(a).iter().any(|n| n == name);
    until(&mut a, "the commands of the agent", |a| {
        ["review", "model", "models", "effort"]
            .iter()
            .all(|n| listed(a, n))
    })
    .await;
    let said = ask(&mut a, "/model light").await;
    assert!(
        said.contains("Light"),
        "the thread shows the new model: {said}"
    );
    let said = ask(&mut a, "/effort HIGH").await;
    assert!(said.contains("High"), "a value matches in any case: {said}");
    let said = ask(&mut a, "/model nope").await;
    assert!(
        said.contains("nope") && said.contains("mock-light") && said.contains("default"),
        "no change, and the values: {said}"
    );
    let said = ask(&mut a, "/model broken").await;
    assert!(
        said.contains("did not set") && said.contains("mock-light"),
        "a refused value changes nothing: {said}"
    );
    let said = ask(&mut a, "/model").await;
    assert!(
        said.contains("is Light") && said.contains("`default` Default"),
        "the current model, and the ID and name of each: {said}"
    );
    let said = ask(&mut a, "/models").await;
    assert!(
        said.contains("`mock-light` Light") && said.contains("`default` Default"),
        "the IDs and names of the models: {said}"
    );
    let said = ask(&mut a, "which settings").await;
    assert!(
        said.contains("model mock-light, effort high"),
        "the agent works with the new settings: {said}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The chat of a new app, with the panel open, in the place where the tabs start.
fn tab_chat(name: &str) -> (PathBuf, App) {
    let root = repo(name, &files());
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.open_panel();
    draw(&mut a, 160, 30);
    assert_eq!(place(&a), "chat");
    (root, a)
}

/// A tab with the time `at`, and the place where it goes.
fn tab_at(a: &mut App, at: Instant) -> &'static str {
    a.input_at(at);
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    place(a)
}

// MSG-3, CLAUDE-36 (S81-73): the time comes in the message. From the transcript, a run that goes on
// takes the tab to the note, and a new run to the chat: a tab with a time 5 s later starts a new run
// though it comes at once, and a tab with a time 200 ms later goes on with the run though it comes
// two seconds later. A core that read the clock would do the other in both.
#[tokio::test]
async fn the_time_comes_in_the_message() {
    let (root, mut a) = tab_chat("chat-tab-times");
    let t0 = Instant::now();
    assert_eq!(
        tab_at(&mut a, t0),
        "transcript",
        "the first tab of a run goes to the sister pane"
    );
    assert_eq!(
        tab_at(&mut a, t0 + Duration::from_millis(5200)),
        "chat",
        "5 s later in the message: a new run"
    );
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = tab_chat("chat-tab-times-run");
    let t0 = Instant::now();
    assert_eq!(tab_at(&mut a, t0), "transcript");
    thread::sleep(Duration::from_millis(2100));
    assert_eq!(
        tab_at(&mut a, t0 + Duration::from_millis(200)),
        "note",
        "200 ms later in the message: the same run"
    );
    let _ = fs::remove_dir_all(&root);
}
