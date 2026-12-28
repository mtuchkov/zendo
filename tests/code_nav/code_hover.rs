//! The hover in code (docs/zendo/panes/code-hover.md, ADR 0037): a pause of the mouse pointer on a
//! name, or `K`, shows the type and the documentation that the mock language server gives, over the
//! code; a move off the name, a key or the wheel over the code hides it.
use crate::common;
use crate::common::docs_mode;
use common::lsp::{MAIN, Mock, click_on, mock, read_cursor, ready};
use common::{draw, key, until, until_mut};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use std::{fs, process};
use zendo::core::app;
use zendo::core::app::code_nav::hover;
use zendo::core::app::query;
use zendo::core::app::{Cmd, Focus, Mode, Msg, wake};
use zendo::core::codenav;
use zendo::core::codenav::{LspCmd, News, Run};
use zendo::core::shared::lsp::client::{self, Answer, Event};
use zendo::core::shared::lsp::shows::Shows;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;
use zendo::text::select::Region;

const HOVER: &str = "```rust\npub struct Store\n```\n\nThe store of the notes.";

/// The answer of the mock for a hover with the markdown `value`.
fn answer(value: &str) -> Value {
    json!({"contents": {"kind": "markdown", "value": value}})
}

/// A repository with `src/main.rs` and `src/store.rs`, and a mock server that gives the hover
/// `value` for the name `Store` of `src/main.rs`, with the keys `extra` of its script.
fn hover_mock(name: &str, value: &str, extra: Value) -> Mock {
    let value = value.to_string();
    let p = mock(name, move |_| vec![("textDocument/hover", answer(&value))]);
    let path = p.dir.join("script.json");
    let mut script: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    script
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    fs::write(&path, script.to_string()).unwrap();
    p
}

/// The pointer moves onto the cell `(x, y)` of the screen.
fn point_at(a: &mut App, (x, y): (usize, usize)) {
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column: x as u16,
        row: y as u16,
        modifiers: KeyModifiers::NONE,
    });
}

/// The cell of the char `at` of `text` on a frame of 120 by 30.
fn cell_of(a: &mut App, text: &str, at: usize) -> (usize, usize) {
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        rows[y][..rows[y].find(text).unwrap()].chars().count() + at,
        y,
    )
}

/// The rows of a frame that show `text`.
fn rows_with(a: &mut App, text: &str) -> Vec<usize> {
    draw(a, 120, 30)
        .iter()
        .enumerate()
        .filter(|(_, r)| r.contains(text))
        .map(|(y, _)| y)
        .collect()
}

/// The disk source looks, and the messages come, until `done` holds: the file changed on disk.
/// The failure names `what`.
async fn reloaded(a: &mut App, what: &str, done: impl Fn(&mut App) -> bool) {
    until_mut(a, what, |a| {
        a.look();
        done(a)
    })
    .await;
}

/// zendo with the server of the mock ready and `src/main.rs` in the note pane, with a clock that
/// only the test moves: a pause takes the time that the test gives it.
async fn frozen(p: &Mock) -> App {
    let mut a = ready(p, "").await;
    a.freeze();
    a
}

/// The time of the wake of the pause of the pointer.
fn hover_timer(a: &App) -> Option<Instant> {
    wake::timers(a)
        .into_iter()
        .find(|(name, _)| *name == "hover")
        .and_then(|(_, at)| at)
}

/// The request of a hover that the timer message at `at` sends, which the driver does not send:
/// its server and its ticket.
fn asked(a: &mut App, at: Instant) -> Option<(Run, u64)> {
    let at = app::At {
        instant: at,
        local: a.now().local,
    };
    a.commands_of(Msg::Tick, at)
        .into_iter()
        .find_map(|cmd| match cmd {
            Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(
                run,
                client::Cmd::Ask {
                    ticket,
                    kind: client::Kind::Hover,
                    ..
                },
            ))) => Some((run, ticket)),
            _ => None,
        })
}

// NAV-11, NAV-14: the acceptance test of code-hover.md. The pointer rests on `Store` for half a
// second: the hover shows the signature and the documentation under the name, and the cursor stays;
// a move to an empty row hides it.
#[tokio::test]
async fn a_pause_on_a_name_shows_its_hover_and_a_move_hides_it() {
    let p = hover_mock("pause", HOVER, json!({}));
    let mut a = frozen(&p).await;
    let cursor = read_cursor(&mut a);
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    point_at(&mut a, (x, y));
    // The core keeps the timer of the pause: its wake comes half a second after the move.
    let due = hover_timer(&a).expect("the pause has a wake");
    assert_eq!(due, query::now(&a).instant + Duration::from_millis(500));
    a.pass(Duration::from_millis(500));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    let (signature, documentation) = (
        rows_with(&mut a, "pub struct Store"),
        rows_with(&mut a, "The store of the notes."),
    );
    assert_eq!(
        signature,
        [y + 2],
        "the signature is in the first row of the hover, under its border under the name"
    );
    assert!(
        documentation.first().is_some_and(|row| *row > y + 2),
        "{documentation:?}"
    );
    assert_eq!(read_cursor(&mut a), cursor, "the cursor stays");
    let (_, empty) = cell_of(&mut a, "use store::Store;", 0);
    point_at(&mut a, (x, empty + 1));
    assert!(hover::shown(&a).is_none());
    assert!(
        rows_with(&mut a, "pub struct Store").is_empty(),
        "the hover is gone"
    );
}

// NAV-11, NAV-16: the acceptance test of code-hover.md. A pause of 0.2 s asks nothing and shows
// nothing. A pause of half a second asks; an answer that comes after the pointer moved on shows
// nothing, and one that comes while it stays shows the hover.
#[tokio::test]
async fn a_short_pause_shows_nothing() {
    let p = hover_mock("short", HOVER, json!({}));
    let mut a = frozen(&p).await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    let (_, empty) = cell_of(&mut a, "use store::Store;", 0);
    point_at(&mut a, (x, y));
    a.pass(Duration::from_millis(200));
    point_at(&mut a, (x, empty + 1));
    assert!(hover_timer(&a).is_none(), "the pause ended with the move");
    let later = a.now().instant + Duration::from_secs(1);
    assert!(asked(&mut a, later).is_none(), "no hover is asked");
    assert!(hover::shown(&a).is_none());
    // The answer comes after the pointer moved on: it shows nothing.
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    let (run, ticket) = asked(&mut a, pause).expect("half a second asks the hover");
    point_at(&mut a, (x, empty + 1));
    a.send(Msg::code(News::Event(
        run,
        Event::Answer {
            ticket,
            answer: Answer::Hover(Some(HOVER.into())),
        },
    )));
    assert!(
        hover::shown(&a).is_none() && rows_with(&mut a, "pub struct Store").is_empty(),
        "the late answer shows nothing"
    );
    // The same answer while the pointer stays shows the hover: the answer above came as it would.
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    let (run, ticket) = asked(&mut a, pause).expect("half a second asks the hover");
    a.send(Msg::code(News::Event(
        run,
        Event::Answer {
            ticket,
            answer: Answer::Hover(Some(HOVER.into())),
        },
    )));
    assert_eq!(rows_with(&mut a, "pub struct Store").len(), 1);
}

// NAV-12, NAV-20, NAV-13, NAV-14: `K` shows the hover of the name under the cursor; a long hover is
// half as high as the note pane, and the wheel scrolls it while the pointer is on it; `esc` closes
// it and keeps read mode.
#[tokio::test]
async fn k_shows_the_hover_of_the_cursor_and_the_wheel_scrolls_it() {
    let doc: String = (1..=40)
        .map(|n| format!("Line {n} of the documentation.\n\n"))
        .collect();
    let p = hover_mock(
        "key",
        &format!("```rust\npub struct Store\n```\n\n{doc}"),
        json!({}),
    );
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    a.on_key(KeyEvent::new(KeyCode::Char('K'), KeyModifiers::SHIFT));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    draw(&mut a, 120, 30);
    let (_, area) = a
        .screen()
        .regions()
        .into_iter()
        .find(|(r, _)| *r == Region::Hover)
        .expect("the hover shows");
    let pane = a
        .screen()
        .pane_rects()
        .into_iter()
        .find(|(p, _)| *p == Focus::Note)
        .map(|(_, r)| r)
        .unwrap();
    assert!(area.height + 2 <= pane.height / 2, "{area:?} in {pane:?}");
    assert_eq!(rows_with(&mut a, "pub struct Store").len(), 1);
    let wheel = MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: area.x + 1,
        row: area.y + 1,
        modifiers: KeyModifiers::NONE,
    };
    for _ in 0..3 {
        a.on_mouse(wheel);
    }
    assert!(
        hover::shown(&a).is_some_and(|h| h.scroll > 0),
        "the wheel scrolls the hover"
    );
    assert!(
        rows_with(&mut a, "pub struct Store").is_empty(),
        "the signature scrolled out"
    );
    key(&mut a, KeyCode::Esc);
    assert!(hover::shown(&a).is_none());
    assert_eq!(docs_mode(query::docs(&a)), Mode::Read);
}

// NAV-15: while the server reads the code, a pause of the pointer asks nothing, and nothing shows.
#[tokio::test]
async fn a_pause_while_the_server_reads_the_code_shows_nothing() {
    let p = hover_mock(
        "reading",
        HOVER,
        json!({"progress": [{"title": "Indexing", "percents": [42], "end": false}]}),
    );
    fs::write(p.root.join("src/main.rs"), MAIN).unwrap();
    let mut a = App::new(p.config("on")).unwrap();
    // The clock moves only by the test, from before the handshake: a stall of the machine between
    // the handshake and the first progress does not end the wait for the first indexing (NAV-40).
    a.freeze();
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    until(&mut a, "the server reads at 42 %", |a| {
        matches!(
            app::lsp::shows(a),
            Some(Shows::Reading {
                percent: Some(42),
                ..
            })
        )
    })
    .await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    let flash = |a: &App| query::status(a).view().said;
    let before = flash(&a);
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(600);
    assert!(asked(&mut a, pause).is_none(), "no hover is asked");
    assert!(hover::shown(&a).is_none());
    assert!(
        flash(&a).is_none_or(|text| Some(text) == before),
        "the flash line says nothing new"
    );
}

// NAV-14: the pointer moves from the name into the hover, and the hover stays; a drag there
// selects its text, and the release copies it, as each mouse selection.
#[tokio::test]
async fn the_pointer_moves_into_the_hover_and_selects_its_text() {
    use zendo::keys::MouseButton;
    let p = hover_mock("select", HOVER, json!({}));
    let mut a = frozen(&p).await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    point_at(&mut a, (x, y));
    a.pass(Duration::from_millis(500));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    let (from, row) = cell_of(&mut a, "pub struct Store", 0);
    point_at(&mut a, (x, y + 1));
    point_at(&mut a, (from + 2, row));
    assert!(hover::shown(&a).is_some(), "the pointer is on the hover");
    let mouse = |kind, column: usize| MouseEvent {
        kind,
        column: column as u16,
        row: row as u16,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), from));
    a.on_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), from + 15));
    a.on_mouse(mouse(MouseEventKind::Up(MouseButton::Left), from + 15));
    assert_eq!(a.take_clip().as_deref(), Some("pub struct Store"));
    assert!(
        hover::shown(&a).is_some(),
        "the hover stays after the selection"
    );
    point_at(&mut a, (0, 0));
    assert!(
        hover::shown(&a).is_none(),
        "the pointer left the name and the hover"
    );
}

/// The cells of a frame of 120 by 30, with their styles.
fn cells(a: &mut App) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

// NAV-11, NAV-14 (issue #152): a still hover. The pointer that crosses the cells of one name keeps
// its pause, and the hover of the name stays with no change of a cell; only a move onto another
// name ends the hover and starts a new pause.
#[tokio::test]
async fn the_hover_stays_while_the_pointer_crosses_its_name() {
    let p = hover_mock("still", HOVER, json!({}));
    let mut a = frozen(&p).await;
    // The mock answers the hover at the third char of `Store`, where the pause starts.
    let (x, y) = cell_of(&mut a, "Store::new", 0);
    point_at(&mut a, (x + 2, y));
    let due = hover_timer(&a).expect("the pause has a wake");
    a.pass(Duration::from_millis(300));
    point_at(&mut a, (x + 4, y));
    assert_eq!(
        hover_timer(&a),
        Some(due),
        "a move within the name keeps its pause"
    );
    a.pass(Duration::from_millis(200));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    let shown = cells(&mut a);
    for dx in 0..5 {
        point_at(&mut a, (x + dx, y));
        assert!(hover::shown(&a).is_some(), "the hover stays on cell {dx}");
        let now = cells(&mut a);
        let changed: Vec<(u16, u16)> = shown.diff(&now).iter().map(|c| (c.0, c.1)).collect();
        assert!(
            changed.is_empty(),
            "a move on cell {dx} changed {changed:?}"
        );
    }
    point_at(&mut a, (x + 7, y));
    assert!(hover::shown(&a).is_none(), "the pointer is on another name");
    assert_eq!(
        hover_timer(&a),
        Some(query::now(&a).instant + Duration::from_millis(500)),
        "a new pause starts on `new`"
    );
}

// NAV-11, NAV-14: the pause of the pointer counts only while the note pane has the focus: with the
// focus in the tree, a pause on a name asks nothing.
#[tokio::test]
async fn a_pause_asks_nothing_while_another_pane_has_the_focus() {
    let p = hover_mock("focus", HOVER, json!({}));
    let mut a = frozen(&p).await;
    if query::state(&a).tree {
        a.focus_on(Focus::Tree);
    } else {
        a.toggle_tree();
    }
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    assert_eq!(
        query::focus(&a),
        Focus::Tree,
        "the tree shows and has the focus"
    );
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    assert!(asked(&mut a, pause).is_none());
}

// NAV-14: a reload of the file in read mode, as after a write of the agent, moves its names: the
// hover goes, and a pause on the old text asks nothing.
#[tokio::test]
async fn a_reload_of_the_file_closes_the_hover_and_ends_the_pause() {
    let p = hover_mock("reload", HOVER, json!({}));
    let mut a = frozen(&p).await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    point_at(&mut a, (x, y));
    a.pass(Duration::from_millis(500));
    until(&mut a, "the hover", |a| hover::shown(a).is_some()).await;
    fs::write(
        p.root.join("src/main.rs"),
        format!("// a new first line\n{MAIN}"),
    )
    .unwrap();
    reloaded(&mut a, "the reload closes the hover", |a| {
        hover::shown(a).is_none()
    })
    .await;
    // A pause that starts on the old text ends with the reload.
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    point_at(&mut a, (x, y));
    fs::write(p.root.join("src/main.rs"), MAIN).unwrap();
    reloaded(&mut a, "the reload of the old text", |a| {
        draw(a, 120, 30)
            .iter()
            .all(|r| !r.contains("a new first line"))
    })
    .await;
    let pause = a.now().instant + Duration::from_millis(500);
    assert!(
        asked(&mut a, pause).is_none(),
        "the pause on the old text asks nothing"
    );
}

// NAV-11, FILES-45: while `m` shows the version of main, the names on the screen are not the text
// that the server has: a pause asks nothing.
#[tokio::test]
async fn a_pause_asks_nothing_while_another_version_shows() {
    let p = hover_mock("peek", HOVER, json!({}));
    // Main has `src/main.rs` with another name on the line of `Store`.
    fs::remove_dir_all(p.root.join(".git")).unwrap();
    fs::write(
        p.root.join("src/main.rs"),
        MAIN.replace("Store::new", "Other::new"),
    )
    .unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "main"],
    ] {
        let out = process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(&p.root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    fs::write(p.root.join("src/main.rs"), MAIN).unwrap();
    let mut a = frozen(&p).await;
    key(&mut a, KeyCode::Char('m'));
    until(&mut a, "the peek of the note", |a| {
        query::docs(a).library_view().peek.is_some() && query::docs(a).note_facts().is_some()
    })
    .await;
    let (x, y) = cell_of(&mut a, "Other::new", 2);
    assert!(
        query::docs(&a).library_view().peek.is_some(),
        "m shows the version of main"
    );
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    assert!(asked(&mut a, pause).is_none());
}

// NAV-11, NAV-14: a terminal that tells the moves of the pointer while its window has no focus
// starts no pause; with the focus back, a pause asks again.
#[tokio::test]
async fn a_pause_asks_nothing_while_the_window_has_no_focus() {
    let p = hover_mock("window", HOVER, json!({}));
    let mut a = frozen(&p).await;
    let (x, y) = cell_of(&mut a, "Store::new", 2);
    a.on_focus(false);
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    assert!(asked(&mut a, pause).is_none(), "no pause without the focus");
    a.on_focus(true);
    point_at(&mut a, (x, y + 1));
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    assert!(asked(&mut a, pause).is_some(), "the focus is back");
}

// NAV-14: a key closes the hover of the cursor while the pause of the pointer asks another hover:
// the hover goes, and the request that waits ends at its server.
#[tokio::test]
async fn a_key_closes_the_hover_and_ends_the_request_that_waits() {
    let p = hover_mock("cancel", HOVER, json!({}));
    let mut a = frozen(&p).await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    let now = a.now();
    let shift_k = Msg::Key(KeyEvent::new(KeyCode::Char('K'), KeyModifiers::SHIFT));
    let of_cursor = a
        .commands_of(shift_k, now)
        .into_iter()
        .find_map(|cmd| match cmd {
            Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(
                run,
                client::Cmd::Ask {
                    ticket,
                    kind: client::Kind::Hover,
                    ..
                },
            ))) => Some((run, ticket)),
            _ => None,
        });
    let (run, ticket) = of_cursor.expect("`K` asks the hover of the cursor");
    a.send(Msg::code(News::Event(
        run,
        Event::Answer {
            ticket,
            answer: Answer::Hover(Some(HOVER.into())),
        },
    )));
    assert!(hover::shown(&a).is_some(), "the hover of the cursor");
    let (x, y) = cell_of(&mut a, "use store::Store;", 12);
    point_at(&mut a, (x, y));
    let pause = a.now().instant + Duration::from_millis(500);
    let (_, waits) = asked(&mut a, pause).expect("the pause of the pointer asks its hover");
    assert!(
        hover::shown(&a).is_some(),
        "the hover of the cursor stays while the pointer moves"
    );
    let now = a.now();
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)),
        now,
    );
    let cancels = cmds.iter().any(|cmd| matches!(cmd, Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(_, client::Cmd::Cancel { ticket }))) if *ticket == waits));
    assert!(hover::shown(&a).is_none(), "the key closes the hover");
    assert!(
        cancels,
        "the request of the pointer ends at its server: {cmds:?}"
    );
}
