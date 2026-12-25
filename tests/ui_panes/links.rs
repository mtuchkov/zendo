//! Links in the note pane and in the transcript (docs/zendo/panes/links.md): a ctrl-click or
//! `enter` opens the link under the cursor in a tab, at its line; a web address goes to the program
//! of the system.
use crate::common;
use crate::common::session_key;
use common::{app, draw, follow_out, key, repo, status_bar};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::{fs, io};
use zendo::core::agent::Msg as AgentMsg;
use zendo::core::agent::TranscriptMsg;
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, note_tabs, wake};
use zendo::core::docs::editor;
use zendo::core::shared::agent::Event;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use zendo::runtime::platform::Driver as App;

/// A repository of this test in a folder of its own, without what an earlier run left.
fn scratch(name: &str, note: &str) -> PathBuf {
    let code: String = (1..=50).map(|i| format!("fn f{i}() {{}}\n")).collect();
    repo(
        &format!("links-{name}"),
        &[
            ("src/a.rs", code.as_str()),
            ("docs/notes/n.md", note),
            ("docs/notes/2026-12-01-other.md", "# Other\n"),
        ],
    )
}

/// The app on the note `n.md`, in read mode, drawn.
fn on_note(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join("docs/notes/n.md"));
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, 160, 40);
    a
}

/// The screen place of the char `at` of `text`.
fn spot(a: &mut App, text: &str, at: usize) -> (u16, u16) {
    let rows = draw(a, 160, 40);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} is on the screen: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    (x as u16, y as u16)
}

fn click(a: &mut App, (x, y): (u16, u16), modifiers: KeyModifiers) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers,
        });
    }
}

fn current(a: &App) -> String {
    query::docs(a)
        .library_view()
        .current
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

/// The source line of the read cursor, from 1.
fn line(a: &App) -> usize {
    let shown = common::shown(a, editor::Pass::Front);
    shown
        .rows
        .iter()
        .rposition(|r| *r <= query::docs(a).writer().reader().row())
        .map_or(0, |l| l + 1)
}

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn record(p: &Path) -> io::Result<()> {
    OPENED.lock().unwrap().push(p.to_path_buf());
    Ok(())
}

fn fail(_: &Path) -> io::Result<()> {
    Err(io::Error::new(ErrorKind::NotFound, "no program"))
}

// LINK-1, LINK-2, TABS-2: a ctrl-click in the note and in the transcript opens the file at its
// line, in one tab.
#[tokio::test]
async fn a_ctrl_click_opens_the_file_at_its_line() {
    let root = scratch("ctrl-click", "# N\n\nsee src/a.rs:30 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    assert_eq!(line(&a), 30);
    a.open_panel();
    a.on_agent(Event::Text {
        key: session_key(0),
        text: "look at src/a.rs:30 please".into(),
    });
    a.tick();
    let at = spot(&mut a, "look at src/a.rs:30", 10);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(current(&a).ends_with("src/a.rs"));
    assert_eq!(line(&a), 30, "the transcript link has the line too");
    let tabs: Vec<String> = note_tabs::tabs(&a)
        .unwrap()
        .docs()
        .iter()
        .map(|d| d.path.clone())
        .collect();
    assert_eq!(tabs, ["docs/notes/n.md", "src/a.rs"], "one tab of the file");
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a plain click places the cursor and opens nothing.
#[tokio::test]
async fn a_plain_click_places_the_cursor() {
    let root = scratch("plain-click", "# N\n\nsee src/a.rs:30 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::NONE);
    assert!(current(&a).ends_with("docs/notes/n.md"));
    assert_eq!(query::docs(&a).writer().reader().col(), "see src".len());
    let _ = fs::remove_dir_all(&root);
}

// LINK-8: `enter` opens the link under the cursor in read mode, and starts write mode elsewhere;
// `ctrl-enter` opens it in write mode.
#[tokio::test]
async fn enter_opens_the_link_under_the_cursor() {
    let root = scratch("enter", "# N\n\nplain words\n\nsee src/a.rs:30 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "plain words", 1);
    click(&mut a, at, KeyModifiers::NONE);
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "no link: enter writes"
    );
    key(&mut a, KeyCode::Esc);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    let e = query::docs(&a).writer().editor();
    assert!(
        current(&a).ends_with("src/a.rs"),
        "ctrl-enter in write mode: {} {:?} {:?}",
        current(&a),
        (e.row, e.col),
        query::docs(&a).writer().mode()
    );
    assert_eq!(
        (query::docs(&a).writer().mode(), line(&a)),
        (Mode::Read, 30)
    );
    a.open_file(root.join("docs/notes/n.md"));
    draw(&mut a, 160, 40);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::NONE);
    key(&mut a, KeyCode::Enter);
    assert!(current(&a).ends_with("src/a.rs"), "enter in read mode");
    let _ = fs::remove_dir_all(&root);
}

// LINK-8, INTER-9, TICKET-1 (A5R-11): the user clicks the file of a step and, before it is read,
// opens a link: the link asks last and wins, also when the read of the step file answers first.
#[tokio::test]
async fn a_link_after_a_click_on_the_file_of_a_step_wins() {
    let root = scratch("after-step", "# N\n\nsee src/a.rs:30 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::NONE);
    a.send_waiting(core_app::Msg::agent(AgentMsg::Transcript(
        TranscriptMsg::OpenStepFile {
            place: "docs/notes/2026-12-01-other.md".into(),
            line: Some(1),
        },
    )));
    key(&mut a, KeyCode::Enter);
    assert!(
        current(&a).ends_with("src/a.rs"),
        "the link opens, not the step file: {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-4: a web address goes to the program of the system.
#[tokio::test]
async fn a_web_address_goes_to_the_program_of_the_system() {
    let root = scratch("url", "# N\n\nsee https://example.com/x.\n");
    let mut a = on_note(&root);
    a.set_opener(record);
    let at = spot(&mut a, "https://example.com/x", 9);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        OPENED
            .lock()
            .unwrap()
            .contains(&PathBuf::from("https://example.com/x"))
    );
    assert!(current(&a).ends_with("docs/notes/n.md"), "the note stays");
    let _ = fs::remove_dir_all(&root);
}

// LINK-12: a program that does not start shows its error.
#[tokio::test]
async fn a_failed_program_is_said() {
    let root = scratch("url-fail", "# N\n\nsee https://example.com/x.\n");
    let mut a = on_note(&root);
    a.set_opener(fail);
    let at = spot(&mut a, "https://example.com/x", 9);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        flash(&a).contains("could not open https://example.com/x"),
        "{}",
        flash(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-10: a line past the end opens at the last line, and the flash line says so.
#[tokio::test]
async fn a_line_past_the_end_opens_at_the_last_line() {
    let root = scratch("past-end", "# N\n\nsee src/a.rs:99 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "src/a.rs:99", 3);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert_eq!(line(&a), 50);
    assert!(
        flash(&a).contains("the file has no line 99: it opens at its last line"),
        "{}",
        flash(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-11, NOTE-11: a note link opens its note; a note link to no note opens nothing and says so.
#[tokio::test]
async fn a_note_link_opens_its_note_or_says_it_is_not_found() {
    let root = scratch("note-link", "# N\n\nsee [[other]] and [[nobody]]\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "nobody", 1);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(current(&a).ends_with("docs/notes/n.md"));
    assert!(
        flash(&a).contains("[[nobody]] is not found"),
        "{}",
        flash(&a)
    );
    let at = spot(&mut a, "other", 1);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        current(&a).ends_with("2026-12-01-other.md"),
        "{}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-8: `enter` in the transcript opens the link under its cursor; elsewhere it goes back to the
// input.
#[tokio::test]
async fn enter_in_the_transcript_opens_the_link() {
    let root = scratch("enter-transcript", "# N\n");
    let mut a = on_note(&root);
    a.open_panel();
    a.on_agent(Event::Text {
        key: session_key(0),
        text: "first words\n\nlook at src/a.rs:30 please".into(),
    });
    a.tick();
    draw(&mut a, 160, 40);
    a.focus_on(Focus::Claude);
    let rows = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .texts();
    let row = |t: &str| rows.iter().position(|r| r.contains(t)).expect("the row");
    let (plain, link) = (row("first words"), row("src/a.rs:30"));
    let col = rows[link].find("src/a.rs").unwrap() + 2;
    a.agent_msg(AgentMsg::view_focus(true));
    a.agent_msg(AgentMsg::view_place(link, col));
    key(&mut a, KeyCode::Enter);
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    assert_eq!(line(&a), 30);
    a.focus_on(Focus::Claude);
    a.agent_msg(AgentMsg::view_focus(true));
    a.agent_msg(AgentMsg::view_place(plain, 1));
    key(&mut a, KeyCode::Enter);
    assert!(
        !query::agent(&a).view().transcript().on(),
        "back to the input"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a ctrl-click off the text, on the top line, opens nothing, also while the
// cursor is on a link.
#[tokio::test]
async fn a_ctrl_click_off_the_text_opens_nothing() {
    let root = scratch("ctrl-off", "# N\n\nsee src/a.rs:30 now\n");
    let mut a = on_note(&root);
    let at = spot(&mut a, "src/a.rs:30", 3);
    click(&mut a, at, KeyModifiers::NONE);
    click(&mut a, (4, 0), KeyModifiers::CONTROL);
    assert!(current(&a).ends_with("docs/notes/n.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-5, NOTE-11: `[[bin]]` in a code file is no note link outside a comment: `enter` writes.
#[tokio::test]
async fn a_toml_table_is_no_note_link() {
    let root = scratch("toml", "# N\n");
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"x\"\n\n[[bin]]\nname = \"y\"\n",
    )
    .unwrap();
    let mut a = app(&root);
    a.open_file(root.join("Cargo.toml"));
    a.focus_on(Focus::Note);
    a.tick();
    let at = spot(&mut a, "[[bin]]", 3);
    click(&mut a, at, KeyModifiers::NONE);
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "{}",
        flash(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-5, NOTE-11, LINK-8: in a code file, a ctrl-click on a note link in a comment opens the
// note, and so does `ctrl-enter` in write mode; a note link in a string opens nothing.
#[tokio::test]
async fn a_note_link_of_code_opens_only_in_a_comment() {
    let root = scratch("code-comment", "# N\n");
    let code = "fn main() {\n    // see [[other]] here\n    let s = \"[[other]]\";\n}\n";
    fs::write(root.join("src/c.rs"), code).unwrap();
    let mut a = app(&root);
    for (text, at, opens) in [
        ("\"[[other]]\"", 4, "src/c.rs"),
        ("see [[other]]", 7, "2026-12-01-other.md"),
    ] {
        a.open_file(root.join("src/c.rs"));
        a.focus_on(Focus::Note);
        a.tick();
        draw(&mut a, 160, 40);
        let at = spot(&mut a, text, at);
        click(&mut a, at, KeyModifiers::CONTROL);
        assert!(
            current(&a).ends_with(opens),
            "{text}: {} {}",
            current(&a),
            flash(&a)
        );
    }
    a.open_file(root.join("src/c.rs"));
    draw(&mut a, 160, 40);
    let at = spot(&mut a, "see [[other]]", 7);
    click(&mut a, at, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 160, 40);
    a.on_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL));
    assert!(
        current(&a).ends_with("2026-12-01-other.md"),
        "ctrl-enter in write mode: {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

/// A transcript with the text `look at src/a.rs:30 please`, and the screen place of its link.
fn transcript_link(root: &Path) -> (App, (u16, u16)) {
    let mut a = on_note(root);
    a.open_panel();
    a.on_agent(Event::Text {
        key: session_key(0),
        text: "look at src/a.rs:30 please".into(),
    });
    a.tick();
    let at = spot(&mut a, "look at src/a.rs:30", 10);
    (a, at)
}

// LINK-1: some terminals send the release of a ctrl-click without ctrl: the press decides.
#[tokio::test]
async fn a_ctrl_click_opens_also_when_the_release_has_no_ctrl() {
    let root = scratch("release-no-ctrl", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a hand that shakes a little during a ctrl-click still opens the link: a drag
// within the same char is a click.
#[tokio::test]
async fn a_ctrl_click_with_a_drag_in_place_opens_the_link() {
    let root = scratch("drag-in-place", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::CONTROL,
        });
    }
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-9: a ctrl-drag over chars selects them and opens nothing.
#[tokio::test]
async fn a_ctrl_drag_selects_and_opens_nothing() {
    let root = scratch("ctrl-drag", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: x + 4,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x + 4,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    assert!(current(&a).ends_with("docs/notes/n.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, PANES-52: the edge scroll of the event loop runs between the press and the release; a
// press that did not move scrolls nothing, so the link under the pointer opens.
#[tokio::test]
async fn a_ctrl_click_on_the_transcript_survives_the_edge_scroll() {
    let root = scratch("edge-scroll", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    let edge = wake::timers(&a)
        .into_iter()
        .find(|(name, _)| *name == "edge")
        .and_then(|(_, at)| at);
    assert!(edge.is_none(), "a press is no drag");
    a.edge_scroll();
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a hand that moves one char during a ctrl-click still clicks: the link opens and
// nothing goes to the clipboard.
#[tokio::test]
async fn a_ctrl_click_that_moves_one_char_opens_the_link() {
    let root = scratch("jitter", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: x + 1,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x + 1,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    assert!(
        query::pointer(&a).view(Default::default()).sel.is_none(),
        "no selection is left"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a ctrl press on the last char of a link and a release one char right of it
// opens the link of the press.
#[tokio::test]
async fn a_ctrl_click_opens_the_link_of_the_press() {
    let root = scratch("press-char", "# N\n");
    let (mut a, (x, y)) = transcript_link(&root);
    // `look at src/a.rs:30`: the press on `0`, the last char of the link.
    let x = x - 10 + "look at src/a.rs:3".len() as u16;
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: x + 1,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    a.edge_scroll();
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x + 1,
        row: y,
        modifiers: KeyModifiers::CONTROL,
    });
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

/// The app with the message `text` of the agent in the transcript of session 0, drawn, and the
/// web addresses that it gives to the program of the system recorded.
fn agent_says(root: &Path, text: &str) -> App {
    let mut a = on_note(root);
    a.set_opener(record);
    a.open_panel();
    a.on_agent(Event::Text {
        key: session_key(0),
        text: text.into(),
    });
    a.on_agent(Event::TurnEnd {
        key: session_key(0),
        stop: "end_turn".into(),
    });
    a.tick();
    follow_out(&mut a);
    draw(&mut a, 160, 40);
    a
}

// LINK-1, LINK-2, LINK-4: the transcript shows a markdown link as its text; a ctrl-click on the
// text opens the target of the link: a web address in the program of the system, a file in a tab.
#[tokio::test]
async fn a_ctrl_click_on_a_markdown_link_in_the_transcript_opens_its_target() {
    let root = scratch("transcript-markdown", "# N\n");
    let mut a = agent_says(
        &root,
        "see [the docs](https://example.com/docs) and [the code](src/a.rs#L30) now",
    );
    let at = spot(&mut a, "the docs", 2);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        OPENED
            .lock()
            .unwrap()
            .contains(&PathBuf::from("https://example.com/docs")),
        "{:?} {}",
        OPENED.lock().unwrap(),
        flash(&a)
    );
    assert!(
        current(&a).ends_with("docs/notes/n.md"),
        "the note stays: {}",
        current(&a)
    );
    let at = spot(&mut a, "the code", 5);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        current(&a).ends_with("src/a.rs"),
        "{} {}",
        current(&a),
        flash(&a)
    );
    assert_eq!(line(&a), 30);
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-4, LINK-9, PANES-45: a press on a link of the transcript, plain or with ctrl, is a
// click, not a selection: the status bar shows no mouse selection while the button is down, and
// the release of the ctrl-press opens the link. A drag with ctrl from the link still selects: the
// release copies and opens nothing.
#[tokio::test]
async fn a_ctrl_press_on_a_link_of_the_transcript_starts_no_selection() {
    let root = scratch("transcript-ctrl-press", "# N\n");
    let url = "https://example.com/ctrl-press";
    let mut a = agent_says(
        &root,
        &format!("see [the press]({url}) here\n\nand a second row"),
    );
    let (x, y) = spot(&mut a, "the press", 2);
    let at = |kind, row| MouseEvent {
        kind,
        column: x,
        row,
        modifiers: KeyModifiers::CONTROL,
    };
    let opened = || {
        OPENED
            .lock()
            .unwrap()
            .iter()
            .filter(|p| *p == Path::new(url))
            .count()
    };
    let plain = |kind| MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(plain(MouseEventKind::Down(MouseButton::Left)));
    let bar = status_bar(&draw(&mut a, 160, 40));
    assert!(
        !bar.contains("MOUSE SELECTION"),
        "a plain press that does not move selects nothing: {bar}"
    );
    a.on_mouse(plain(MouseEventKind::Up(MouseButton::Left)));
    assert_eq!(
        (opened(), a.clip()),
        (0, None),
        "a plain click opens and copies nothing"
    );
    a.on_mouse(at(MouseEventKind::Down(MouseButton::Left), y));
    let bar = status_bar(&draw(&mut a, 160, 40));
    assert!(
        !bar.contains("MOUSE SELECTION"),
        "a ctrl-press on a link selects nothing: {bar}"
    );
    a.on_mouse(at(MouseEventKind::Up(MouseButton::Left), y));
    assert_eq!(opened(), 1, "the release opens the link: {}", flash(&a));
    assert_eq!(a.clip(), None, "a click copies nothing");
    a.on_mouse(at(MouseEventKind::Down(MouseButton::Left), y));
    a.on_mouse(at(MouseEventKind::Drag(MouseButton::Left), y + 2));
    let bar = status_bar(&draw(&mut a, 160, 40));
    assert!(
        bar.contains("MOUSE SELECTION"),
        "a drag with ctrl selects: {bar}"
    );
    a.on_mouse(at(MouseEventKind::Up(MouseButton::Left), y + 2));
    assert!(
        a.clip()
            .is_some_and(|c| c.contains("press here") && c.contains("and a")),
        "the release copies: {:?}",
        a.clip()
    );
    assert_eq!(opened(), 1, "a drag opens nothing");
    let _ = fs::remove_dir_all(&root);
}

// PANES-45, LINK-9: a plain drag of one char is a selection, not a click: the status bar shows the
// mouse selection while the button is down, and the release copies the char.
#[tokio::test]
async fn a_plain_drag_of_one_char_shows_the_mouse_selection() {
    let root = scratch("transcript-plain-char", "# N\n");
    let mut a = agent_says(&root, "see [the char](https://example.com/char) here");
    let (x, y) = spot(&mut a, "the char", 2);
    let plain = |kind, column| MouseEvent {
        kind,
        column,
        row: y,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(plain(MouseEventKind::Down(MouseButton::Left), x));
    a.on_mouse(plain(MouseEventKind::Drag(MouseButton::Left), x + 1));
    let bar = status_bar(&draw(&mut a, 160, 40));
    assert!(
        bar.contains("MOUSE SELECTION"),
        "a drag of one char selects: {bar}"
    );
    a.on_mouse(plain(MouseEventKind::Up(MouseButton::Left), x + 1));
    assert!(
        a.clip().is_some_and(|c| !c.is_empty()),
        "the release copies the char: {:?}",
        a.clip()
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-4: a web address that the transcript wraps over three rows opens whole, from a
// ctrl-click on any of its rows.
#[tokio::test]
async fn a_web_address_over_three_rows_of_the_transcript_opens_whole() {
    let root = scratch("transcript-wrap", "# N\n");
    let url = "https://example.com/a/very/long/path/that/wraps/over/rows/for/sure.html";
    let mut a = agent_says(&root, &format!("read {url} end"));
    let rows = draw(&mut a, 160, 40);
    let middle = rows
        .iter()
        .position(|r| r.contains("/path/") || r.contains("g/path"))
        .expect("the middle row of the address");
    let x = rows[middle]
        .rfind('│')
        .map(|b| rows[middle][..b].chars().count())
        .unwrap()
        + 5;
    click(&mut a, (x as u16, middle as u16), KeyModifiers::CONTROL);
    assert!(
        OPENED.lock().unwrap().contains(&PathBuf::from(url)),
        "{:?} {rows:#?}",
        OPENED.lock().unwrap()
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-2: in the transcript, as in the note, a path in inline code and in a code block
// is a link; and a ctrl-click opens it also after the wheel scrolled the transcript.
#[tokio::test]
async fn a_path_in_code_of_a_scrolled_transcript_opens() {
    let root = scratch("transcript-code", "# N\n");
    let filler: String = (1..=60).map(|i| format!("line {i}\n\n")).collect();
    let mut a = agent_says(
        &root,
        &format!("first `src/a.rs:12` here\n\n```\nsrc/a.rs:20\n```\n\n{filler}"),
    );
    let rows = draw(&mut a, 160, 40);
    let panel = rows[5]
        .rfind('│')
        .map(|b| rows[5][..b].chars().count())
        .unwrap()
        + 3;
    // A scroll that does not move fails here with the rows, and does not hang the suite.
    common::waits::wait_for("the scroll up to the row with `first`", || {
        let rows = draw(&mut a, 160, 40);
        if rows.iter().any(|r| r.contains("first")) {
            return Ok(());
        }
        a.on_mouse(MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: panel as u16,
            row: 10,
            modifiers: KeyModifiers::NONE,
        });
        Err(rows.join("\n"))
    });
    let at = spot(&mut a, "first", 0);
    let at = (at.0 + 7, at.1);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(
        current(&a).ends_with("src/a.rs"),
        "inline code: {} {}",
        current(&a),
        flash(&a)
    );
    assert_eq!(line(&a), 12);
    a.focus_on(Focus::Claude);
    let at = spot(&mut a, "src/a.rs:20", 2);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert_eq!(line(&a), 20, "a code block");
    let _ = fs::remove_dir_all(&root);
}

/// The app with 60 rows of links in the transcript, `go link NN now`, and the screen place of the
/// char `at` of `link 55`. The address of each link names `name`, so that `wheel_opened(name)`
/// sees only the links of this test: `OPENED` is shared by the tests of the process.
fn rows_of_links(name: &str) -> (PathBuf, App, (u16, u16)) {
    let root = scratch(name, "# N\n");
    let text: String = (0..60)
        .map(|i| format!("go [link {i}](https://example.com/{name}/wheel-{i}) now\n\n"))
        .collect();
    let mut a = agent_says(&root, &text);
    let at = spot(&mut a, "link 55", 2);
    (root, a, at)
}

/// The links of `rows_of_links(name)` that opened.
fn wheel_opened(name: &str) -> Vec<PathBuf> {
    let links = format!("https://example.com/{name}/wheel-");
    OPENED
        .lock()
        .unwrap()
        .iter()
        .filter(|p| p.to_string_lossy().starts_with(&links))
        .cloned()
        .collect()
}

fn mouse_at(a: &mut App, kind: MouseEventKind, (x, y): (u16, u16), modifiers: KeyModifiers) {
    a.on_mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers,
    });
}

// LINK-1, LINK-9, PANES-43, PANES-50: the wheel in a drag moves the text under the pointer: the
// press is no click any more. Ctrl at the end of the drag selects whole lines, the release copies
// the selection that shows and opens no link, also not the one that scrolled under the press.
#[tokio::test]
async fn a_ctrl_release_after_the_wheel_in_a_drag_copies_and_opens_nothing() {
    let name = "transcript-wheel-ctrl";
    let (root, mut a, (x, y)) = rows_of_links(name);
    mouse_at(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        (x, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::ScrollUp,
        (x + 1, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    let bar = status_bar(&draw(&mut a, 160, 40));
    assert!(
        bar.contains("MOUSE SELECTION"),
        "a drag that the wheel scrolled selects: {bar}"
    );
    let t = query::agent(&a).view().transcript();
    let shows = t.text(&query::agent(&a).view().rows(query::agent(&a).threads()));
    assert!(
        shows.contains("link 54"),
        "the rows that the wheel showed are selected: {shows:?}"
    );
    mouse_at(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    assert_eq!(
        wheel_opened(name),
        Vec::<PathBuf>::new(),
        "no link opens: {}",
        flash(&a)
    );
    assert_eq!(
        a.clip(),
        Some(shows.as_str()),
        "the release copies the selection that shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-9, PANES-50: a ctrl drag of one char is a click; a wheel turn ends it: the release opens no
// link, also not the one that scrolled under the press, and nothing stays selected.
#[tokio::test]
async fn the_wheel_ends_a_ctrl_click_and_the_release_opens_nothing() {
    let name = "transcript-wheel-click";
    let (root, mut a, (x, y)) = rows_of_links(name);
    mouse_at(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        (x, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    mouse_at(
        &mut a,
        MouseEventKind::ScrollUp,
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    draw(&mut a, 160, 40);
    mouse_at(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    assert_eq!(
        wheel_opened(name),
        Vec::<PathBuf>::new(),
        "no link opens: {}",
        flash(&a)
    );
    assert_eq!(
        (a.clip(), query::agent(&a).view().transcript().selection()),
        (None, None),
        "nothing is copied or stays selected"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-9: a wheel turn that scrolls nothing moves no text under the pointer: a drag of one
// char stays a click, and the release with ctrl opens the link and copies nothing, as without the
// wheel.
#[tokio::test]
async fn a_wheel_turn_that_scrolls_nothing_keeps_the_click() {
    let root = scratch("transcript-wheel-still", "# N\n");
    let url = "https://example.com/wheel-still";
    let mut a = agent_says(&root, &format!("go [link A]({url}) now"));
    let (x, y) = spot(&mut a, "link A", 2);
    mouse_at(
        &mut a,
        MouseEventKind::Down(MouseButton::Left),
        (x, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::NONE,
    );
    mouse_at(
        &mut a,
        MouseEventKind::ScrollUp,
        (x + 1, y),
        KeyModifiers::NONE,
    );
    draw(&mut a, 160, 40);
    mouse_at(
        &mut a,
        MouseEventKind::Up(MouseButton::Left),
        (x + 1, y),
        KeyModifiers::CONTROL,
    );
    assert_eq!(
        OPENED
            .lock()
            .unwrap()
            .iter()
            .filter(|p| *p == Path::new(url))
            .count(),
        1,
        "the link opens: {}",
        flash(&a)
    );
    assert_eq!(a.clip(), None, "a click copies nothing");
    let _ = fs::remove_dir_all(&root);
}

// LINK-1, LINK-2, LINK-7, TABS-11 (seam 4 of the flows): the answer of the mock agent names a file
// at a line while the user writes in the note with unsaved text; a ctrl-click on it in the
// transcript opens the file at the line in a tab, and the tab that the user leaves saves the text
// of the user in its note.
#[tokio::test]
async fn a_link_of_the_agent_opens_from_write_mode_and_keeps_the_text() {
    let root = scratch("agent-link-write", "# N\n\nThe text.\n");
    let mut cfg = common::config(&root);
    cfg.agent_env
        .vars
        .insert("ZENDO_MOCK_REPLY".into(), "look at src/a.rs:30 now".into());
    let mut a = App::new(cfg).unwrap();
    // The clock of the driver stands: no autosave writes the text of the user before the link.
    a.freeze();
    a.open_file(root.join("docs/notes/n.md"));
    a.open_panel();
    a.focus_on(Focus::Claude);
    common::typ(&mut a, "where is f30");
    key(&mut a, KeyCode::Enter);
    a.focus_on(Focus::Note);
    draw(&mut a, 160, 40);
    key(&mut a, KeyCode::Char('i'));
    a.editor(editor::Msg::Cursor { row: 2, col: 9 });
    common::typ(&mut a, " Mine.");
    common::until(&mut a, "the end of the answer", |a| {
        query::agent(a)
            .threads()
            .get(&session_key(0))
            .is_some_and(|t| t.busy.is_none() && !t.items.is_empty())
    })
    .await;
    follow_out(&mut a);
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write, "write mode");
    assert_eq!(
        fs::read_to_string(root.join("docs/notes/n.md")).unwrap(),
        "# N\n\nThe text.\n",
        "the text of the user is not saved yet"
    );
    let at = spot(&mut a, "look at src/a.rs:30", 10);
    click(&mut a, at, KeyModifiers::CONTROL);
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    assert_eq!(line(&a), 30, "the line of the link");
    let tabs: Vec<String> = note_tabs::tabs(&a)
        .unwrap()
        .docs()
        .iter()
        .map(|d| d.path.clone())
        .collect();
    assert_eq!(tabs, ["docs/notes/n.md", "src/a.rs"], "a tab of the file");
    assert_eq!(
        fs::read_to_string(root.join("docs/notes/n.md")).unwrap(),
        "# N\n\nThe text. Mine.\n",
        "the text of the user is in its note"
    );
    let _ = fs::remove_dir_all(&root);
}
