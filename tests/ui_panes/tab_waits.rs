//! The tabs, the links and the jumps between a key and the answer of the runtime
//! (docs/zendo/panes/tabs.md, links.md, jumps.md): the session key and its look, the write that a
//! tab change waits for, the search of a link and its limit, and the commands that they ask for.
use crate::common;
use crate::common::docs_mode;
use common::{after_a_pause, app, draw, key, repo, typ};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app::query;
use zendo::core::app::{Cmd, Focus, Mode, Msg, SafeCmd, Task, Ticket, note_tabs};
use zendo::core::shared::disk::Source;
use zendo::core::shared::link_ask::NoLink;
use zendo::core::shared::link_io::{Cmd as LinkCmd, News, Opening};
use zendo::core::shared::read_place;
use zendo::core::shared::writes_io;
use zendo::core::{app as core_app, docs};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;

fn scratch(name: &str) -> PathBuf {
    let code: String = (1..=50).map(|i| format!("fn f{i}() {{}}\n")).collect();
    repo(
        &format!("tab-waits-{name}"),
        &[
            (
                "docs/a.md",
                "# A\n\nsee docs/b.md and src/a.rs:30 here\n\nplain words\n\nlook at src/none.rs too\n",
            ),
            ("docs/b.md", "# B\n\nbee\n"),
            ("docs/c.md", "# C\n\nsea\n"),
            ("src/a.rs", code.as_str()),
        ],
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
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers,
        });
    }
    a.tick();
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
    a.tick();
}

fn tabs(a: &App) -> (Vec<String>, usize) {
    let t = note_tabs::tabs_view(a).unwrap_or_default();
    (t.paths, t.active)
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

/// A key whose commands the executor still works on: they are done with the next step.
fn key_not_done_yet(a: &mut App, key: KeyEvent) {
    let at = a.now();
    a.send_waiting_at(Msg::Key(key), at);
}

// TABS-3: a key of an agent session, as the user presses it. The session that the user
// comes back to shows its own tabs and its own active tab.
#[tokio::test]
async fn a_session_key_keeps_the_tabs_of_the_session() {
    let root = scratch("session-key");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    after_a_pause(&mut a, Duration::from_millis(300));
    key(&mut a, KeyCode::F(8));
    a.tick();
    assert_eq!(query::state(&a).session, 2);
    a.focus_on(Focus::Tree);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert_eq!(
        tabs(&a).0,
        ["docs/c.md"],
        "session 2 has the document of the tree"
    );
    after_a_pause(&mut a, Duration::from_millis(300));
    key(&mut a, KeyCode::F(6));
    a.tick();
    assert_eq!(query::state(&a).session, 0);
    assert_eq!(
        tabs(&a),
        (vec!["docs/a.md".into(), "docs/b.md".into()], 1),
        "session 0 keeps its tabs"
    );
    assert!(current(&a).ends_with("docs/b.md"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// TABS-11: the tab changes at once, and a key that comes after the tab key in write mode goes
// into the document of the new tab; the document that the user left is saved with the text that
// it had at the tab key.
#[tokio::test]
async fn a_key_after_the_tab_key_goes_into_the_document_of_the_new_tab() {
    let root = scratch("key-after-tab");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    typ(&mut a, "zz");
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char(','), KeyModifiers::ALT)),
        clock::now(),
    );
    assert_eq!(
        (docs_mode(query::docs(&a)), tabs(&a).1),
        (Mode::Read, 0),
        "the tab changed in the step of the key"
    );
    let saved = cmds
        .iter()
        .find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) = c {
                Some((path.clone(), body.clone()))
            } else {
                None
            }
        })
        .expect("the tab key saves the document left");
    assert!(
        saved.0.ends_with("docs/b.md") && saved.1.contains("zz"),
        "{saved:?}"
    );
    // The same keys with a runtime that does each command: `i` and `q` are for `a.md`.
    drop(a);
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    key_not_done_yet(&mut a, KeyEvent::new(KeyCode::Char(','), KeyModifiers::ALT));
    a.tick();
    typ(&mut a, "iq");
    a.tick();
    assert!(current(&a).ends_with("docs/a.md"), "{}", current(&a));
    assert!(
        query::docs(&a).edit_text().contains('q'),
        "the key is in the text of the new tab"
    );
    let b = fs::read_to_string(root.join("docs/b.md")).unwrap();
    assert!(
        b.contains("zz") && !b.contains('q'),
        "b.md has the text of the tab key: {b:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// `enter` on the cursor, at `at`: the command that looks for the link, not done.
fn enter_asks(a: &mut App, at: Instant) -> (Ticket, NoLink) {
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        clock::at(at),
    );
    cmds.iter()
        .find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Link(LinkCmd::Find { ticket, or, .. })) = c {
                Some((*ticket, *or))
            } else {
                None
            }
        })
        .expect("enter asks for the link")
}

// LINK-8: the answer of a link that comes when the user shows another document opens nothing.
#[tokio::test]
async fn a_late_answer_of_a_link_opens_nothing() {
    let root = scratch("late-link");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    let asked_at = a.now().instant;
    let (ticket, or) = enter_asks(&mut a, asked_at);
    a.pass(Duration::from_secs(3));
    a.tick();
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert!(current(&a).ends_with("docs/c.md"));
    a.send(Msg::docs(News::Found {
        ticket,
        or,
        opening: Some(Opening::File(root.join("src/a.rs"), Some(30))),
    }));
    a.tick();
    assert!(
        current(&a).ends_with("docs/c.md"),
        "the late answer opened {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-8: the late answer "no link" of `enter` starts no write mode on another document.
#[tokio::test]
async fn a_late_answer_of_no_link_starts_no_write_mode() {
    let root = scratch("late-no-link");
    let mut a = on_a(&root);
    click(&mut a, "src/none.rs", 1, KeyModifiers::NONE);
    let asked_at = a.now().instant;
    let (ticket, or) = enter_asks(&mut a, asked_at);
    a.pass(Duration::from_secs(3));
    assert_eq!(or, NoLink::Write);
    a.tick();
    a.open_file(root.join("docs/c.md"));
    a.tick();
    a.send(Msg::docs(News::Found {
        ticket,
        or,
        opening: None,
    }));
    assert_eq!(
        docs_mode(query::docs(&a)),
        Mode::Read,
        "the late answer started write mode on {}",
        current(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// TABS-4: a tab whose file came back a moment ago, after a look found it missing, opens with
// no "is not here".
#[tokio::test]
async fn a_file_made_a_moment_ago_is_here() {
    let root = scratch("made-now");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    alt(&mut a, ',');
    fs::remove_file(root.join("docs/b.md")).unwrap();
    a.look();
    a.look();
    a.tick();
    fs::write(root.join("docs/b.md"), "# B\n\nbee again\n").unwrap();
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/b.md"), "{}", current(&a));
    assert!(!flash(&a).contains("is not here"), "{}", flash(&a));
    let rows = draw(&mut a, 120, 30);
    assert!(
        rows.iter().any(|r| r.contains("bee again")),
        "the file shows: {rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// JUMP-2, DOC-4: the way back of a jump leads to the text of the link, also when the
// width of the pane changed since the jump.
#[tokio::test]
async fn the_way_back_survives_a_new_width() {
    let para = "word ".repeat(70);
    let paras: String = (0..6).map(|_| format!("{}\n\n", para.trim())).collect();
    let text =
        format!("# A\n\n## Assignment\n\ntext\n\n{paras}see [the assignment](#assignment) here\n");
    let root = repo("tab-waits-back-width", &[("docs/a.md", text.as_str())]);
    let mut a = on_a(&root);
    let line = text.lines().position(|l| l.starts_with("see [")).unwrap();
    let row = common::shown(&a, read_place::Pass::Front).rows[line];
    a.reader(docs::Msg::read_jump(row));
    click(&mut a, "the assignment", 3, KeyModifiers::CONTROL);
    let at = |a: &mut App, w: u16| {
        draw(a, w, 30);
        common::shown(a, read_place::Pass::Front).text[query::docs(a).read_cursor().0]
            .trim()
            .to_string()
    };
    assert_eq!(at(&mut a, 120), "Assignment");
    draw(&mut a, 70, 30);
    a.on_key(KeyEvent::new(KeyCode::Left, KeyModifiers::ALT));
    a.tick();
    let back = at(&mut a, 70);
    assert!(
        back.contains("the assignment"),
        "the way back leads to: {back:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

fn alt_key(c: char) -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT))
}

// JUMP-3, LINK-8: `ctrl-enter` in write mode asks for the write of the edited document before the
// search of the link, and the runtime does the search in the order of the writes: a heading of the
// new text is in the file when the search reads it. A document with no edit has nothing to write
// (NOTE-53), so the test edits another line first and puts the cursor back on the link.
#[tokio::test]
async fn ctrl_enter_writes_the_document_before_the_search() {
    let root = scratch("write-first");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('i'));
    let (row, col) = query::docs(&a).edit_cursor();
    a.editor(docs::Msg::editor_cursor(usize::MAX, usize::MAX));
    typ(&mut a, " more");
    a.editor(docs::Msg::editor_cursor(row, col));
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL)),
        clock::now(),
    );
    let write = cmds
        .iter()
        .position(|c| {
            matches!(
                c,
                Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { .. }))
            )
        })
        .expect("the write of the document");
    let find = cmds
        .iter()
        .position(|c| matches!(c, Cmd::Docs(docs::Cmd::Link(LinkCmd::Find { .. }))))
        .expect("the search of the link");
    assert!(write < find, "the write comes first: {cmds:?}");
    assert!(
        cmds[find].in_order(),
        "the search waits for the writes before it"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-8, JUMP-3, seam 4 (step 2): the search of `ctrl-enter` in write mode names the document of
// the editor, and its candidates come from the line of the cursor.
#[tokio::test]
async fn ctrl_enter_asks_for_the_link_of_the_line_of_the_cursor() {
    let root = scratch("write-place");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('i'));
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL)),
        clock::now(),
    );
    let ask = cmds
        .iter()
        .find_map(|c| match c {
            Cmd::Docs(docs::Cmd::Link(LinkCmd::Find { ask, .. })) => Some(ask.clone()),
            _ => None,
        })
        .expect("the search of the link");
    assert_eq!(ask.doc, Some(root.join("docs/a.md")), "the document");
    assert!(
        ask.found.first().is_some_and(|f| !f.is_empty()),
        "a candidate of the line of the cursor: {ask:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// LINK-8: `enter` where no text can be a link asks the runtime for nothing and starts write mode
// in the step of the key.
#[tokio::test]
async fn enter_on_plain_words_asks_for_nothing() {
    let root = scratch("plain");
    let mut a = on_a(&root);
    click(&mut a, "plain words", 1, KeyModifiers::NONE);
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        clock::now(),
    );
    assert!(
        !cmds
            .iter()
            .any(|c| matches!(c, Cmd::Docs(docs::Cmd::Link(LinkCmd::Find { .. })))),
        "{cmds:?}"
    );
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    let _ = fs::remove_dir_all(&root);
}

// LINK-4, LINK-12: the answer "a web address" asks the runtime to give it to the program of the
// system, and the failure of the program is said.
#[tokio::test]
async fn a_web_address_is_a_command_and_its_failure_is_said() {
    let root = repo(
        "tab-waits-url",
        &[("docs/a.md", "# A\n\nsee https://example.com/x here\n")],
    );
    let mut a = on_a(&root);
    click(&mut a, "https://example.com/x", 9, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now());
    let cmds = a.commands_of(
        Msg::docs(News::Found {
            ticket,
            or,
            opening: Some(Opening::Url("https://example.com/x".into())),
        }),
        clock::now(),
    );
    assert!(
        cmds.iter().any(
            |c| matches!(c, Cmd::Docs(docs::Cmd::Link(LinkCmd::Open(url))) if url == "https://example.com/x")
        ),
        "{cmds:?}"
    );
    assert_eq!(
        docs_mode(query::docs(&a)),
        Mode::Read,
        "a web address starts no write mode"
    );
    a.send(Msg::docs(News::Opened {
        target: "https://example.com/x".into(),
        failure: Some("no program".into()),
    }));
    assert!(
        flash(&a).contains("could not open https://example.com/x: no program"),
        "{}",
        flash(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// TABS-11, FAIL-1: the write of the document that the user left fails after the tab changed:
// the failure is said once, as for each write of a document, and the tab that shows stays.
#[tokio::test]
async fn a_failed_write_of_the_document_left_is_said() {
    let root = scratch("write-fails");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    a.commands_of(alt_key(','), clock::now());
    a.send(Msg::docs(writes_io::News::Written {
        path: root.join("docs/b.md"),
        result: Err("disk full".into()),
        request: 0,
    }));
    assert!(flash(&a).contains("not saved: disk full"), "{}", flash(&a));
    assert_eq!(tabs(&a).1, 0, "the new tab stays");
    let _ = fs::remove_dir_all(&root);
}

// LINK-8, TICKET-1: `enter` on a second link before the answer of the first: only the answer of
// the newer search opens its target.
#[tokio::test]
async fn the_answer_of_an_older_search_opens_nothing() {
    let root = scratch("older-search");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    let (old, or) = enter_asks(&mut a, Instant::now());
    let (new, _) = enter_asks(&mut a, Instant::now());
    a.send(Msg::docs(News::Found {
        ticket: old,
        or,
        opening: Some(Opening::File(root.join("docs/c.md"), None)),
    }));
    assert!(
        current(&a).ends_with("docs/a.md"),
        "the older answer opened {}",
        current(&a)
    );
    a.send(Msg::docs(News::Found {
        ticket: new,
        or,
        opening: Some(Opening::File(root.join("src/a.rs"), Some(30))),
    }));
    assert!(current(&a).ends_with("src/a.rs"), "{}", current(&a));
    let _ = fs::remove_dir_all(&root);
}

// LINK-8, TABS-3: the answer of a search comes when the user chose another agent session: it
// opens nothing there.
#[tokio::test]
async fn an_answer_in_another_session_opens_nothing() {
    let root = scratch("other-session");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    let (ticket, or) = enter_asks(&mut a, Instant::now());
    key(&mut a, KeyCode::F(8));
    a.tick();
    a.send(Msg::docs(News::Found {
        ticket,
        or,
        opening: Some(Opening::File(root.join("src/a.rs"), Some(30))),
    }));
    assert!(current(&a).ends_with("docs/a.md"), "{}", current(&a));
    assert_eq!(tabs(&a).0, ["docs/a.md"], "no tab opened in session 2");
    let _ = fs::remove_dir_all(&root);
}

/// The tab of `b.md` behind the tab of `a.md`, and `b.md` deleted; with `looked`, a look found
/// it missing. Then the user shows the tab of `b.md`.
fn shows_the_tab_of_a_deleted_file(name: &str, looked: bool) -> (PathBuf, App) {
    let root = scratch(name);
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    alt(&mut a, ',');
    fs::remove_file(root.join("docs/b.md")).unwrap();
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
    let _ = fs::remove_dir_all(&root);
}

// TABS-4, TABS-8: a tab whose file a look found missing says that the file is not here when the
// user shows it.
#[tokio::test]
async fn a_tab_of_a_file_that_a_look_found_gone_says_it_is_not_here() {
    let (root, a) = shows_the_tab_of_a_deleted_file("gone-looked", true);
    assert!(flash(&a).contains("docs/b.md is not here"), "{}", flash(&a));
    let _ = fs::remove_dir_all(&root);
}

// FILES-50, TABS-3: between the key of a session and the answer of its look, the document of the
// session that the user left is not the last document of the new session.
#[tokio::test]
async fn the_last_document_waits_for_the_screen_to_follow_the_session() {
    let root = scratch("last-doc");
    let mut a = on_a(&root);
    // The key comes after a pause, on the clock of the driver.
    let at = a.now().instant + Duration::from_millis(300);
    a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)),
        clock::at(at),
    );
    a.commands_of(Msg::Tick, clock::at(at + Duration::from_millis(400)));
    assert_eq!(query::state(&a).session, 2);
    assert!(
        query::docs(&a).follows(),
        "the screen has not followed the session yet"
    );
    assert!(
        !query::state(&a).session_docs.contains_key(&2),
        "session 2 has no last document yet"
    );
    assert!(
        query::docs(&a)
            .tabs_view(2)
            .is_none_or(|t| t.paths.is_empty()),
        "and no tab"
    );
    // FAIL-1: the look of the key got no answer; the next look of the disk source, which looks
    // each second, ends the wait, and the session gets the document on the screen.
    a.look();
    a.tick();
    assert!(
        !query::docs(&a).follows(),
        "the look of the source ends the wait"
    );
    assert_eq!(tabs(&a).0, ["docs/a.md"]);
    let _ = fs::remove_dir_all(&root);
}

// TABS-4, TABS-8: a tab of a file that is there but is no UTF-8 text never says "is not here";
// the tab key asks the runtime only whether the path is a file, with no read of its content.
#[tokio::test]
async fn a_tab_of_a_file_that_is_not_utf8_is_here() {
    let root = scratch("not-utf8");
    fs::write(root.join("docs/l.txt"), [b'l', b'a', b't', 0xe9, b'\n']).unwrap();
    let mut a = on_a(&root);
    a.open_in_tab(root.join("docs/l.txt"), None);
    alt(&mut a, ',');
    let cmds = a.commands_of(alt_key('.'), clock::now());
    let asks: Vec<&Cmd> = cmds
        .iter()
        .filter(|c| {
            matches!(
                c,
                Cmd::Read {
                    why: core_app::Why::Tab(_),
                    ..
                }
            )
        })
        .collect();
    assert!(
        matches!(
            asks[..],
            [Cmd::Read {
                source: Source::IsFile(_),
                ..
            }]
        ),
        "one question, whether the path is a file: {asks:?}"
    );
    alt(&mut a, ',');
    alt(&mut a, '.');
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/l.txt".into()], 1));
    assert!(!flash(&a).contains("is not here"), "{}", flash(&a));
    let _ = fs::remove_dir_all(&root);
}

// TABS-4, TICKET-1 (B4A-4): the answer about the file of a tab counts only while that tab is the
// active one: the user passed over the tab of a missing file to another tab before the answer
// came, and no "is not here" shows for a tab that does not show.
#[tokio::test]
async fn a_late_answer_about_a_tab_that_is_not_active_says_nothing() {
    let root = scratch("late-tab-answer");
    let mut a = on_a(&root);
    click(&mut a, "docs/b.md", 2, KeyModifiers::CONTROL);
    alt(&mut a, ',');
    fs::remove_file(root.join("docs/b.md")).unwrap();
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::ALT)),
        clock::now(),
    );
    let why = cmds
        .iter()
        .find_map(|c| {
            if let Cmd::Read {
                why: why @ core_app::Why::Tab(_),
                ..
            } = c
            {
                Some(why.clone())
            } else {
                None
            }
        })
        .expect("the tab asks whether its file is there");
    alt(&mut a, ',');
    assert!(current(&a).ends_with("docs/a.md"), "{}", current(&a));
    a.send(Msg::WasRead { why, text: None });
    assert!(!flash(&a).contains("is not here"), "{}", flash(&a));
    let _ = fs::remove_dir_all(&root);
}

// TICKET-6, LINK-8 (B4A-10): a second `enter` on a link while the search of the first waits
// cancels the task of the first search, as the task of a link.
#[tokio::test]
async fn a_second_search_of_a_link_cancels_the_first() {
    let root = scratch("link-cancel");
    let mut a = on_a(&root);
    click(&mut a, "src/a.rs:30", 3, KeyModifiers::NONE);
    let at = a.now().instant;
    let (first, _) = enter_asks(&mut a, at);
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        clock::at(a.now().instant),
    );
    let cancels: Vec<_> = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::Safe(SafeCmd::Cancel(task, ticket)) = c {
                Some((*task, *ticket))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(cancels, [(Task::Link, first)], "{cmds:?}");
    let _ = fs::remove_dir_all(&root);
}
