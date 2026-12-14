//! The chat tools under the chat input (docs/zendo/chat-tools.md).

use crate::common;
use common::{app, key, repo, select_open_document, typ, until};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::Path;
use zendo::core::app::{CHAT_KEY, Focus, Item};
use zendo::runtime::Driver as App;

const A: &str = "docs/notes/a.md";
const B: &str = "docs/notes/b.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![(A, "# A\n\ntext\n"), (B, "# B\n\nmore\n")]
}

/// The screen as text, and its cells for the colors.
fn draw_buf(a: &mut App, w: u16, h: u16) -> (Vec<String>, Buffer) {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let rows = (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().replace('\u{a0}', " "))
                .collect::<String>()
        })
        .collect();
    (rows, buf)
}

/// The row of the screen with the tool `open document`, or an empty one.
fn tool_line(a: &mut App) -> String {
    draw_buf(a, 160, 30)
        .0
        .into_iter()
        .find(|r| r.contains("open document"))
        .unwrap_or_default()
}

fn click(a: &mut App, x: u16, y: u16) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    }
}

/// The chat of the document `A` on the screen, with the keys in its input.
fn chat(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join(A));
    a.open_panel();
    a.focus_on(Focus::Claude);
    a
}

/// Ask in the chat and wait until the turn ends; the text of the agent after the question.
async fn ask(a: &mut App, q: &str) -> String {
    a.focus_on(Focus::Claude);
    typ(a, q);
    key(a, KeyCode::Enter);
    until(a, "the end of the turn", |a| {
        a.agent
            .threads()
            .get(CHAT_KEY)
            .is_some_and(|t| t.busy.is_none() && !t.items.is_empty())
    })
    .await;
    let items = &a.agent.threads()[CHAT_KEY].items;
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

fn input(a: &App) -> String {
    zendo::core::app::info::composer(a).input().text()
}

// TOOLS-1 to TOOLS-5: the tool `open document` is under the chat input and off; the question goes
// without the document until the user selects it; the choice stays while the text changes, and
// another document starts off again, also the first one when it comes back.
#[tokio::test]
async fn the_open_document_is_off_until_the_user_selects_it() {
    let root = repo("tools-open-doc", &files());
    let mut a = chat(&root);
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "off by default"
    );
    let (r, input) = (
        a.screen().doc_line().expect("the tool"),
        a.screen().input_rect().expect("the input"),
    );
    assert!(r.y >= input.bottom(), "under the input: {r:?} {input:?}");
    let answer = ask(&mut a, "what is it").await;
    assert!(
        answer.contains("No note file") && !answer.contains("file link"),
        "{answer}"
    );
    tool_line(&mut a);
    let r = a.screen().doc_line().unwrap();
    click(&mut a, r.x, r.y);
    assert!(tool_line(&mut a).contains("[x] open document"));
    let answer = ask(&mut a, "and now").await;
    assert!(answer.contains("file link"), "{answer}");
    std::fs::write(root.join(A), "# A\n\na longer text now\n").unwrap();
    // The next look at the disk brings the new text; zendo looks once a second.
    a.look();
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the text changed: the choice stays"
    );
    a.open_file(root.join(B));
    a.tick();
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "another document"
    );
    a.open_file(root.join(A));
    a.tick();
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "back to the first one: off again"
    );
    typ(&mut a, "/");
    assert!(
        !tool_line(&mut a).contains("open document"),
        "no tools for a slash command"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-4, TOOLS-6 to TOOLS-8, TOOLS-10: `down` on the last row goes to the tools, after the
// history; there `space` and `enter` turn the checkbox on and off, other keys do nothing, and `k`,
// `up` or `esc` go back to the place in the input.
#[tokio::test]
async fn the_keys_move_between_the_input_and_the_tools() {
    let root = repo("tools-keys", &files());
    let mut a = chat(&root);
    ask(&mut a, "first").await;
    tool_line(&mut a);
    let r = a.screen().doc_line().expect("the tool");
    let bg = |a: &mut App| draw_buf(a, 160, 30).1[(r.x + 1, r.y)].bg;
    let plain = bg(&mut a);
    typ(&mut a, "hello");
    key(&mut a, KeyCode::Up);
    assert_eq!(input(&a), "first", "the history first");
    key(&mut a, KeyCode::Down);
    assert_eq!(input(&a), "hello", "the text of the user comes back");
    assert_eq!(bg(&mut a), plain, "the cursor is still in the input");
    key(&mut a, KeyCode::Left);
    key(&mut a, KeyCode::Left);
    key(&mut a, KeyCode::Down);
    assert_ne!(bg(&mut a), plain, "the tool has the cursor");
    key(&mut a, KeyCode::Char(' '));
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "space turns it on"
    );
    key(&mut a, KeyCode::Enter);
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "enter turns it off, and sends nothing"
    );
    for c in ['x', 'j', 'h', 'l'] {
        key(&mut a, KeyCode::Char(c));
    }
    key(&mut a, KeyCode::Down);
    assert_eq!(input(&a), "hello", "other keys do nothing");
    key(&mut a, KeyCode::Char('k'));
    assert_eq!(bg(&mut a), plain, "k on the top tool: back to the input");
    typ(&mut a, "X");
    assert_eq!(input(&a), "helXlo", "at the place where the cursor was");
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Up);
    typ(&mut a, "Y");
    assert_eq!(input(&a), "helXYlo", "up on the top tool");
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Esc);
    typ(&mut a, "Z");
    assert_eq!(input(&a), "helXYZlo", "esc goes back to the input");
    assert_eq!(
        a.agent.threads()[CHAT_KEY]
            .items
            .iter()
            .filter(|i| matches!(i, Item::User(_)))
            .count(),
        1,
        "nothing was sent"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-4, PANES-46: a click on the tool turns it on and keeps the cursor on the tools; a click in
// the chat input takes the cursor off the tools, and the keys type there again.
#[tokio::test]
async fn a_click_in_the_input_takes_the_cursor_off_the_tools() {
    let root = repo("tools-click", &files());
    let mut a = chat(&root);
    typ(&mut a, "hi");
    key(&mut a, KeyCode::Down);
    tool_line(&mut a);
    let r = a.screen().doc_line().expect("the tool");
    click(&mut a, r.x, r.y);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the click turns it on"
    );
    key(&mut a, KeyCode::Char(' '));
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "the cursor is still on the tool"
    );
    let input_rect = a.screen().input_rect().expect("the input");
    click(&mut a, input_rect.x + 4, input_rect.y + 1);
    typ(&mut a, "!");
    assert!(
        input(&a).contains('!'),
        "the keys type in the input again: {}",
        input(&a)
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-15: the chat tools belong to the chat input of their agent session: the choice of the open
// document and the cursor on the tools of one session do not show in another, and a question there
// goes without the document; back in the first session, both are as the user left them.
#[tokio::test]
async fn the_tools_of_one_session_do_not_leak_to_another() {
    let root = repo("tools-sessions", &files());
    let mut a = chat(&root);
    typ(&mut a, "one");
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Char(' '));
    assert!(tool_line(&mut a).contains("[x] open document"));
    a.switch_session(1);
    a.settle();
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "the other session has its own choice"
    );
    typ(&mut a, "two");
    assert_eq!(
        input(&a),
        "two",
        "the keys type in the input of the other session"
    );
    key(&mut a, KeyCode::Enter);
    let k = zendo::core::app::info::key(&a);
    until(&mut a, "the end of the turn with an answer", |a| {
        a.agent.threads().get(&k).is_some_and(|t| {
            t.busy.is_none() && t.items.iter().any(|i| matches!(i, Item::Agent(_)))
        })
    })
    .await;
    let answer: String = a.agent.threads()[&k]
        .items
        .iter()
        .filter_map(|i| {
            if let Item::Agent(s) = i {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect();
    assert!(
        answer.contains("No note file"),
        "the question of the other session goes without the document: {answer}"
    );
    a.switch_session(0);
    a.settle();
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the first session keeps its choice"
    );
    assert_eq!(input(&a), "one", "and its input");
    key(&mut a, KeyCode::Char(' '));
    assert!(
        tool_line(&mut a).contains("[ ] open document"),
        "and its cursor on the tools"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-5, TOOLS-16: the tool is about the document of the note pane, what the user sees when the
// question goes: a float with a new note over it does not change the choice, and a rename keeps it
// under the new name.
#[tokio::test]
async fn the_choice_stays_with_the_document_of_the_note_pane() {
    let root = repo("tools-follow", &files());
    let mut a = chat(&root);
    select_open_document(&mut a);
    a.on_key(ratatui::crossterm::event::KeyEvent::new(
        KeyCode::Char('n'),
        KeyModifiers::ALT,
    ));
    typ(&mut a, "A new note.");
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the float does not change the tool behind it"
    );
    key(&mut a, KeyCode::Esc);
    a.tick();
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "back from the float: the choice is there"
    );
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some(A.into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    for _ in 0..60 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "c.md");
    key(&mut a, KeyCode::Enter);
    let moved = root.join("docs/notes/c.md");
    until(&mut a, "the moved document shows", |a| {
        a.docs.library_view().current == Some(&moved)
    })
    .await;
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the rename keeps the choice"
    );
    let answer = ask(&mut a, "what is it").await;
    assert!(
        answer.contains("file link") && answer.contains("c.md"),
        "the document goes under its new name: {answer}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-5: a rename of the folder of the selected document keeps the choice.
#[tokio::test]
async fn a_rename_of_the_folder_keeps_the_choice() {
    let root = repo("tools-folder", &[("docs/f/x.md", "# X\n\ntext\n")]);
    let mut a = app(&root);
    a.open_file(root.join("docs/f/x.md"));
    a.open_panel();
    a.focus_on(Focus::Claude);
    select_open_document(&mut a);
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some("docs/f".into()),
        what: 'r',
        works: false,
        at: String::new(),
    });
    for _ in 0..20 {
        key(&mut a, KeyCode::Backspace);
    }
    typ(&mut a, "g");
    key(&mut a, KeyCode::Enter);
    let moved = root.join("docs/g/x.md");
    until(&mut a, "the moved document shows", |a| {
        a.docs.library_view().current == Some(&moved)
    })
    .await;
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the folder rename keeps the choice"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// TOOLS-5: a new note of the note pane keeps its choice when its first save gives it a file.
#[tokio::test]
async fn a_new_note_keeps_its_choice_after_its_first_save() {
    let root = repo("tools-new-note", &files());
    let mut a = chat(&root);
    a.focus_on(Focus::Note);
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, true));
    typ(&mut a, "A new idea");
    select_open_document(&mut a);
    a.save();
    a.tick();
    assert!(a.docs.writer().path().is_some(), "the note has its file");
    a.focus_on(Focus::Claude);
    assert!(
        tool_line(&mut a).contains("[x] open document"),
        "the first save keeps the choice"
    );
    let _ = std::fs::remove_dir_all(&root);
}
