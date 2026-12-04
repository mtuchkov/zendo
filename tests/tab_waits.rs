//! The tabs, the links and the jumps between a key and the answer of the runtime
//! (docs/zendo/panes/tabs.md, links.md, jumps.md): the session key and its look, the write that a
//! tab change waits for, the search of a link and its limit, and the commands that they ask for.
mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app::{Cmd, Focus, Mode, Msg, NoLink, Ticket};
use zendo::docs::link_find::Opening;
use zendo::runtime::Driver as App;
use zendo::runtime::clock;

fn scratch(name: &str) -> PathBuf {
    let code: String = (1..=50).map(|i| format!("fn f{i}() {{}}\n")).collect();
    repo(
        &format!("tab-waits-{name}"),
        &[("docs/a.md", "# A\n\nsee docs/b.md and src/a.rs:30 here\n\nplain words\n\nlook at src/none.rs too\n"), ("docs/b.md", "# B\n\nbee\n"), ("docs/c.md", "# C\n\nsea\n"), ("src/a.rs", code.as_str())],
    )
}

fn on_a(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join("docs/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    draw(&mut a, 120, 30);
    a
}

fn click(a: &mut App, text: &str, at: usize, modifiers: KeyModifiers) {
    let rows = draw(a, 120, 30);
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers });
    }
    a.tick();
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
    a.tick();
}

fn tabs(a: &App) -> (Vec<String>, usize) {
    let t = zendo::core::app::note_tabs::tabs(a).cloned().unwrap_or_default();
    (t.docs().iter().map(|d| d.path.clone()).collect(), t.index())
}

fn current(a: &App) -> String {
    a.docs.files().current().map(|p| p.display().to_string()).unwrap_or_default()
}

fn flash(a: &App) -> String {
    a.status.flash().as_ref().map(|f| f.0.clone()).unwrap_or_default()
}

/// A key whose commands the executor still works on: they are done with the next step.
fn key_not_done_yet(a: &mut App, key: KeyEvent) {
    a.alone(|app, cmds| zendo::core::app::step::update(app, Msg::Key(key), clock::now()).into_iter().for_each(|c| cmds.push(c)));
}

// TABS-3: a key of an agent session, as the user presses it. The session that the user
// comes back to shows its own tabs and its own active tab.
#[tokio::test]
async fn a_session_key_keeps_the_tabs_of_the_session() {
    let root = scratch("session-key");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    std::thread::sleep(Duration::from_millis(300));
    key(&mut a, KeyCode::F(8));
    a.tick();
    assert_eq!(a.state.session, 2);
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert_eq!(tabs(&a).0, ["docs/c.md"], "session 2 has the document of the tree");
    std::thread::sleep(Duration::from_millis(300));
    key(&mut a, KeyCode::F(6));
    a.tick();
    assert_eq!(a.state.session, 0);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1), "session 0 keeps its tabs");
    assert!(current(&a).ends_with("docs/b.md"), "{}", current(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-11: a key that comes after the tab key in write mode, while the write is not
// answered yet, does not go into the text of the document that the user left.
#[tokio::test]
async fn a_key_after_the_tab_key_does_not_edit_the_document_left() {
    let root = scratch("key-after-tab");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    typ(&mut a, "zz");
    key_not_done_yet(&mut a, KeyEvent::new(KeyCode::Char(','), KeyModifiers::ALT));
    key(&mut a, KeyCode::Char('q'));
    a.tick();
    let b = std::fs::read_to_string(root.join("docs/b.md")).unwrap();
    assert!(b.contains("zz") && !b.contains('q'), "the key after `alt-,` is in b.md: {b:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// `enter` on the cursor, at `at`: the command that looks for the link, not done.
fn enter_asks(a: &mut App, at: Instant) -> (Ticket, NoLink) {
    let cmds = a.commands_of(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)), clock::at(at));
    cmds.iter().find_map(|c| if let Cmd::FindLink { ticket, or, .. } = c { Some((*ticket, *or)) } else { None }).expect("enter asks for the link")
}

// LINK-8: the answer of a link that comes after the wait of 2 s ended, when the user
// shows another document, opens nothing.
#[tokio::test]
async fn a_late_answer_of_a_link_opens_nothing() {
    let root = scratch("late-link");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now() - Duration::from_secs(3));
    a.tick();
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert!(current(&a).ends_with("docs/c.md"));
    a.send(Msg::LinkFound { ticket, or, opening: Some(Opening::File(root.join("src/a.rs"), Some(30))) });
    a.tick();
    assert!(current(&a).ends_with("docs/c.md"), "the late answer opened {}", current(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// LINK-8: the late answer "no link" of `enter` starts no write mode on another document.
#[tokio::test]
async fn a_late_answer_of_no_link_starts_no_write_mode() {
    let root = scratch("late-no-link");
    let mut a = on_a(&root);
    click(&mut a, "src/none.rs", 1, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now() - Duration::from_secs(3));
    assert_eq!(or, NoLink::Write);
    a.tick();
    a.open_file(root.join("docs/c.md"));
    a.tick();
    a.send(Msg::LinkFound { ticket, or, opening: None });
    assert_eq!(a.docs.writer().mode(), Mode::Read, "the late answer started write mode on {}", current(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// LINK-8: the keys that come before the answer of the search wait, and play after it in their
// order.
#[tokio::test]
async fn the_keys_before_the_answer_play_after_it() {
    let root = scratch("held-order");
    let mut a = on_a(&root);
    click(&mut a, "src/none.rs", 1, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now());
    typ(&mut a, "xyz");
    assert_eq!(a.docs.writer().mode(), Mode::Read, "the keys wait");
    a.send(Msg::LinkFound { ticket, or, opening: None });
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    assert!(a.docs.writer().editor().text().contains("look at sxyzrc/none.rs too"), "{}", a.docs.writer().editor().text());
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-4: a tab whose file came back a moment ago, after a look found it missing, opens with
// no "is not here".
#[tokio::test]
async fn a_file_made_a_moment_ago_is_here() {
    let root = scratch("made-now");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    alt(&mut a, ',');
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    a.look();
    a.look();
    a.tick();
    std::fs::write(root.join("docs/b.md"), "# B\n\nbee again\n").unwrap();
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/b.md"), "{}", current(&a));
    assert!(!flash(&a).contains("is not here"), "{}", flash(&a));
    let rows = draw(&mut a, 120, 30);
    assert!(rows.iter().any(|r| r.contains("bee again")), "the file shows: {rows:#?}");
    let _ = std::fs::remove_dir_all(&root);
}

// JUMP-2, DOC-4: the way back of a jump leads to the text of the link, also when the
// width of the pane changed since the jump.
#[tokio::test]
async fn the_way_back_survives_a_new_width() {
    let para = "word ".repeat(70);
    let paras: String = (0..6).map(|_| format!("{}\n\n", para.trim())).collect();
    let text = format!("# A\n\n## Assignment\n\ntext\n\n{paras}see [the assignment](#assignment) here\n");
    let root = repo("tab-waits-back-width", &[("docs/a.md", text.as_str())]);
    let mut a = on_a(&root);
    let line = text.lines().position(|l| l.starts_with("see [")).unwrap();
    let row = zendo::core::app::fit::shown(&a).rows[line];
    a.reader(zendo::core::editor::read::Msg::Jump(row));
    click(&mut a, "the assignment", 3, KeyModifiers::CONTROL);
    let at = |a: &mut App, w: u16| {
        draw(a, w, 30);
        zendo::core::app::fit::shown(a).text[a.docs.writer().view().row()].trim().to_string()
    };
    assert_eq!(at(&mut a, 120), "Assignment");
    draw(&mut a, 70, 30);
    a.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::ALT));
    a.tick();
    let back = at(&mut a, 70);
    assert!(back.contains("the assignment"), "the way back leads to: {back:?}");
    let _ = std::fs::remove_dir_all(&root);
}

fn alt_key(c: char) -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT))
}

// JUMP-3, LINK-8: `ctrl-enter` in write mode asks for the write of the document before the search
// of the link, and the runtime does the search in the order of the writes: a heading of the new
// text is in the file when the search reads it.
#[tokio::test]
async fn ctrl_enter_writes_the_document_before_the_search() {
    let root = scratch("write-first");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('i'));
    let cmds = a.commands_of(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL)), clock::now());
    let write = cmds.iter().position(|c| matches!(c, Cmd::WriteNote { .. })).expect("the write of the document");
    let find = cmds.iter().position(|c| matches!(c, Cmd::FindLink { .. })).expect("the search of the link");
    assert!(write < find, "the write comes first: {cmds:?}");
    assert!(cmds[find].in_order(), "the search waits for the writes before it");
    let _ = std::fs::remove_dir_all(&root);
}

// LINK-8: `enter` where no text can be a link asks the runtime for nothing and starts write mode
// in the step of the key.
#[tokio::test]
async fn enter_on_plain_words_asks_for_nothing() {
    let root = scratch("plain");
    let mut a = on_a(&root);
    click(&mut a, "plain words", 1, KeyModifiers::NONE);
    let cmds = a.commands_of(Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)), clock::now());
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::FindLink { .. })), "{cmds:?}");
    assert_eq!(a.docs.writer().mode(), Mode::Write);
    let _ = std::fs::remove_dir_all(&root);
}

// LINK-8: the input waits for the answer of the search for 2 seconds at most; then the keys play
// without it.
#[tokio::test]
async fn the_keys_play_when_the_answer_is_late() {
    let root = scratch("limit");
    let mut a = on_a(&root);
    click(&mut a, "src/none.rs", 1, KeyModifiers::NONE);
    let start = Instant::now();
    enter_asks(&mut a, start);
    a.send_at(Msg::Key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE)), clock::at(start + Duration::from_millis(100)));
    a.send_at(Msg::Tick, clock::at(start + Duration::from_millis(1900)));
    assert_eq!(a.docs.writer().mode(), Mode::Read, "the key waits before the limit");
    a.send_at(Msg::Tick, clock::at(start + Duration::from_millis(2100)));
    assert_eq!(a.docs.writer().mode(), Mode::Write, "the key played at the limit");
    let _ = std::fs::remove_dir_all(&root);
}

// LINK-4, LINK-12: the answer "a web address" asks the runtime to give it to the program of the
// system, and the failure of the program is said.
#[tokio::test]
async fn a_web_address_is_a_command_and_its_failure_is_said() {
    let root = repo("tab-waits-url", &[("docs/a.md", "# A\n\nsee https://example.com/x here\n")]);
    let mut a = on_a(&root);
    click(&mut a, "https://example.com/x", 9, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now());
    let cmds = a.commands_of(Msg::LinkFound { ticket, or, opening: Some(Opening::Url("https://example.com/x".into())) }, clock::now());
    assert!(cmds.iter().any(|c| matches!(c, Cmd::OpenOutside(url) if url == "https://example.com/x")), "{cmds:?}");
    assert_eq!(a.docs.writer().mode(), Mode::Read, "a web address starts no write mode");
    a.send(Msg::OpenedOutside { target: "https://example.com/x".into(), failure: Some("no program".into()) });
    assert!(flash(&a).contains("could not open https://example.com/x: no program"), "{}", flash(&a));
    let _ = std::fs::remove_dir_all(&root);
}

/// Write mode on `b.md` in its tab, with `zz` typed, and the tab key `alt-,` whose write is not
/// answered: its commands are dropped, and the test gives the answer.
fn tab_key_waits(root: &Path, at: Instant) -> App {
    let mut a = on_a(root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    let cmds = a.commands_of(alt_key(','), clock::at(at));
    assert!(cmds.iter().any(|c| matches!(c, Cmd::WriteNote { .. })), "the tab key saves: {cmds:?}");
    assert_eq!((a.docs.writer().mode(), tabs(&a).1), (Mode::Write, 1), "the change waits for the write");
    a
}

// TABS-11, TABS-15: the write that a tab change waits for fails: the change is dropped, the tab
// and the text stay in write mode, and the key that waited plays into the text.
#[tokio::test]
async fn a_failed_write_drops_the_tab_change_and_plays_the_keys() {
    let root = scratch("write-fails");
    let mut a = tab_key_waits(&root, Instant::now());
    key(&mut a, KeyCode::Char('q'));
    assert!(!a.docs.writer().editor().text().contains('q'), "the key waits for the write");
    a.send(Msg::NoteWritten { path: root.join("docs/b.md"), result: Err("disk full".into()) });
    assert_eq!((a.docs.writer().mode(), tabs(&a).1), (Mode::Write, 1), "the tab and write mode stay");
    assert!(a.docs.writer().editor().text().contains('q'), "the key played into the text");
    assert!(flash(&a).contains("not saved"), "{}", flash(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-11: the answer of the write does the tab change, and the key that waited plays on the new
// tab, in read mode.
#[tokio::test]
async fn the_answer_of_the_write_changes_the_tab_and_plays_the_keys() {
    let root = scratch("write-answers");
    let mut a = tab_key_waits(&root, Instant::now());
    key(&mut a, KeyCode::Char('i'));
    let text = a.docs.writer().editor().text().trim_end().to_string();
    a.send(Msg::NoteWritten { path: root.join("docs/b.md"), result: Ok(text) });
    assert!(current(&a).ends_with("docs/a.md"), "{}", current(&a));
    assert_eq!((a.docs.writer().mode(), tabs(&a).1), (Mode::Write, 0), "`i` played on the new tab");
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-15: the answer of the write does not come in 2 seconds: the tab and the text stay in
// write mode, the flash line says that the document is not saved yet, and a late answer changes
// no tab.
#[tokio::test]
async fn a_late_write_keeps_the_tab() {
    let root = scratch("write-late");
    let start = Instant::now();
    let mut a = tab_key_waits(&root, start);
    a.send_at(Msg::Tick, clock::at(start + Duration::from_millis(2100)));
    assert!(flash(&a).contains("not saved yet"), "{}", flash(&a));
    assert_eq!((a.docs.writer().mode(), tabs(&a).1), (Mode::Write, 1));
    let text = a.docs.writer().editor().text().trim_end().to_string();
    a.send_at(Msg::NoteWritten { path: root.join("docs/b.md"), result: Ok(text) }, clock::at(start + Duration::from_millis(2200)));
    assert_eq!((a.docs.writer().mode(), tabs(&a).1), (Mode::Write, 1), "the late answer changes no tab");
    let _ = std::fs::remove_dir_all(&root);
}

/// The tab of `b.md` behind the tab of `a.md`, and `b.md` deleted; with `looked`, a look found
/// it missing. Then the user shows the tab of `b.md`.
fn shows_the_tab_of_a_deleted_file(name: &str, looked: bool) -> (PathBuf, App) {
    let root = scratch(name);
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    alt(&mut a, ',');
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    if looked {
        a.look();
        a.look();
        a.tick();
    }
    alt(&mut a, '.');
    (root, a)
}

// TABS-4, TABS-8: a tab whose file was deleted a moment ago, before any look, says that the file
// is not here when the user shows it.
#[tokio::test]
async fn a_tab_of_a_deleted_file_says_it_is_not_here() {
    let (root, a) = shows_the_tab_of_a_deleted_file("gone", false);
    assert!(flash(&a).contains("docs/b.md is not here"), "{}", flash(&a));
    assert_eq!(tabs(&a).1, 1, "the tab stays the active one");
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-4, TABS-8: a tab whose file a look found missing says that the file is not here when the
// user shows it.
#[tokio::test]
async fn a_tab_of_a_file_that_a_look_found_gone_says_it_is_not_here() {
    let (root, a) = shows_the_tab_of_a_deleted_file("gone-looked", true);
    assert!(flash(&a).contains("docs/b.md is not here"), "{}", flash(&a));
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-50, TABS-3: between the key of a session and the answer of its look, the document of the
// session that the user left is not the last document of the new session.
#[tokio::test]
async fn the_last_document_waits_for_the_screen_to_follow_the_session() {
    let root = scratch("last-doc");
    let mut a = on_a(&root);
    std::thread::sleep(Duration::from_millis(300));
    let at = Instant::now();
    a.commands_of(Msg::Key(KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)), clock::at(at));
    a.commands_of(Msg::Tick, clock::at(at + Duration::from_millis(400)));
    assert_eq!(a.state.session, 2);
    assert!(a.docs.files().follows(), "the screen has not followed the session yet");
    assert!(!a.state.session_docs.contains_key(&2), "session 2 has no last document yet");
    assert!(a.docs.tabs(2).is_none_or(|t| t.docs().is_empty()), "and no tab");
    // FAIL-1: the look of the key got no answer; the next look of the disk source, which looks
    // each second, ends the wait, and the session gets the document on the screen.
    a.look();
    a.tick();
    assert!(!a.docs.files().follows(), "the look of the source ends the wait");
    assert_eq!(tabs(&a).0, ["docs/a.md"]);
    let _ = std::fs::remove_dir_all(&root);
}
