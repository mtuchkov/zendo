//! The diff of the delta pane is a command (ASYNC-4, VIEW-4): the runtime makes it away from the
//! loop of the UI into the cache of the view, and the pane shows the old diff until the new one
//! comes (VIEW-7). docs/zendo/work.md (WORK-5, WORK-7).
mod common;
use common::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use zendo::core::app::{Cmd, Focus, Msg};
use zendo::docs::delta;
use zendo::runtime::Driver as App;

const NOTE: &str = "docs/notes/2026-11-20-delta.md";
const W: u16 = 150;
const H: u16 = 50;

/// A line of prose of the note.
fn prose(i: usize) -> String {
    format!("Line {i} of the note says something about the work of the day, with words that wrap.")
}

/// The text of the last visit: `n` lines of prose.
fn base(n: usize) -> String {
    (0..n).map(|i| format!("{}\n", prose(i))).collect()
}

/// The text now: every fifth line changed, every seventh gone.
fn changed(n: usize) -> String {
    (0..n).filter(|i| i % 7 != 3).map(|i| format!("{}\n", if i % 5 == 1 { prose(i).replace("work", "play") } else { prose(i) })).collect()
}

/// The app of a repository with the note `now`, whose last visit kept `before`, open in read mode
/// with the delta pane open and drawn.
fn opened(name: &str, before: &str, now: &str) -> (std::path::PathBuf, App) {
    let root = repo(name, &[(NOTE, now)]);
    saved(&root, |s| {
        let at = chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
        s.file(NOTE).seen = Some(zendo::setup::state::Snapshot { hash: zendo::setup::state::hash(before), text: before.to_string(), at });
    });
    let mut a = app(&root);
    a.send(Msg::Resize { width: W, height: H });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('d'));
    draw(&mut a, W, H);
    (root, a)
}

/// The cells of a draw of the view alone, with the cache of the view as the runtime has it.
fn cells(a: &App) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(W, H)).unwrap();
    term.draw(|f| drop(zendo::core::app::fit::draw(a, f, zendo::runtime::clock::now(), &a.decor().lock().unwrap()))).unwrap();
    term.backend().buffer().clone()
}

/// The area of the delta pane.
fn pane(a: &App) -> Rect {
    zendo::core::ui::layout(a, zendo::core::editor::Pass::Front).pane(Focus::Delta).expect("the delta pane shows")
}

/// The cells of the area `r` of `buf`, row by row.
fn part(buf: &Buffer, r: Rect) -> Vec<Vec<ratatui::buffer::Cell>> {
    (r.y..r.bottom()).map(|y| (r.x..r.right()).map(|x| buf[(x, y)].clone()).collect()).collect()
}

/// The text of the area `r` of `buf`, row by row.
fn text(buf: &Buffer, r: Rect) -> Vec<String> {
    part(buf, r).into_iter().map(|row| row.iter().map(|c| c.symbol().to_string()).collect()).collect()
}

fn press(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

// ASYNC-4, VIEW-4, BUDGET-1, DOC-3: a key in write mode with the delta pane open diffs nothing in
// `update` or in the draw; the frame after it asks the runtime for the diff, which the command
// makes, once.
#[test]
fn a_key_in_write_mode_diffs_nothing_on_the_loop() {
    let (root, mut a) = opened("delta-loop", &base(300), &changed(300));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    for code in [KeyCode::Char('x'), KeyCode::Char('y'), KeyCode::Enter, KeyCode::Backspace, KeyCode::Down] {
        let (computed, now) = (delta::computed(), zendo::runtime::clock::now());
        let mut cmds = a.commands_of(press(code), now);
        let frame = a.commands_of(Msg::Frame, now);
        let _ = cells(&a);
        assert_eq!(delta::computed(), computed, "{code:?}: the loop diffs nothing");
        let asks = frame.iter().filter(|c| matches!(c, Cmd::Diff(_))).count();
        assert_eq!(asks, usize::from(code != KeyCode::Down), "{code:?}: the frame asks for the diff of a new text only");
        cmds.extend(frame);
        a.perform_now(cmds);
        assert_eq!(delta::computed(), computed + asks, "{code:?}: the command makes the diff");
    }
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-7, WORK-5: the delta pane shows a placeholder until the first diff comes, and after a key
// the old diff until the new one comes; then the new one, with the changed line.
#[test]
fn the_old_diff_stays_until_the_new_one_comes() {
    let root = repo("delta-old-diff", &[(NOTE, &changed(40))]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: W, height: H });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    let now = zendo::runtime::clock::now();
    let mut cmds = a.commands_of(press(KeyCode::Char('d')), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    let first = text(&cells(&a), pane(&a));
    assert!(first.iter().all(|row| !row.contains(" + ")), "no diff before its answer: {first:#?}");
    a.perform_now(cmds);
    // The text of git HEAD came with the answers: the next frame asks for its diff.
    let next = a.commands_of(Msg::Frame, zendo::runtime::clock::now());
    a.perform_now(next);
    let shown = text(&cells(&a), pane(&a));
    assert!(shown.iter().any(|row| row.contains(" + ")), "the diff after its answer: {shown:#?}");

    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    let before = cells(&a);
    let now = zendo::runtime::clock::now();
    let mut cmds = a.commands_of(press(KeyCode::Char('Z')), now);
    cmds.extend(a.commands_of(Msg::Frame, now));
    assert!(cmds.iter().any(|c| matches!(c, Cmd::Diff(_))), "the key asks for the new diff");
    let waiting = cells(&a);
    assert_eq!(part(&waiting, pane(&a)), part(&before, pane(&a)), "the old diff until the new one comes");
    a.perform_now(cmds);
    let after = text(&cells(&a), pane(&a));
    assert!(after.iter().any(|row| row.contains("ZLine 0")), "the new diff has the key: {after:#?}");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-7, WORK-7, LAYOUT-3: a change of the file outside zendo keeps the scroll and the mouse
// selection of the delta pane while its diff is made, and after the answer the pane starts at the
// same row of the diff.
#[test]
fn the_scroll_and_the_selection_of_the_delta_stay_across_an_answer() {
    let (root, mut a) = opened("delta-scroll", &base(300), &changed(300));
    a.focus_on(Focus::Delta);
    key(&mut a, KeyCode::PageDown);
    key(&mut a, KeyCode::PageDown);
    draw(&mut a, W, H);
    let r = pane(&a);
    let body = Rect { y: r.y + 3, height: r.height - 3, ..r };
    let mouse = |kind, column, row| MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE };
    a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), body.x + 2, body.y + 1));
    a.on_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), body.x + 20, body.y + 4));
    draw(&mut a, W, H);
    let (scroll, sel, shown) = (a.docs.work().delta_scroll(), a.pointer.sel(), text(&cells(&a), body));
    assert!(scroll > 0 && sel.is_some(), "the pane scrolled and has a selection");
    std::fs::write(root.join(NOTE), format!("{}The last line, new.\n", changed(300))).unwrap();
    a.look();
    let frame = a.commands_of(Msg::Frame, zendo::runtime::clock::now());
    assert!(frame.iter().any(|c| matches!(c, Cmd::Diff(_))), "the new text asks for its diff");
    assert_eq!((a.docs.work().delta_scroll(), a.pointer.sel()), (scroll, sel), "before the answer");
    assert_eq!(text(&cells(&a), body), shown, "the old diff at its scroll before the answer");
    a.perform_now(frame);
    draw(&mut a, W, H);
    assert_eq!((a.docs.work().delta_scroll(), a.pointer.sel()), (scroll, sel), "after the answer");
    assert_eq!(text(&cells(&a), body), shown, "the same rows of the diff after the answer");
    let _ = std::fs::remove_dir_all(&root);
}

// ASYNC-4, VIEW-7: one diff is asked for at a time: a key while the diff of the one before is made
// asks for nothing, and after the answer the next frame asks for the newest text.
#[test]
fn one_diff_is_asked_for_at_a_time() {
    let (root, mut a) = opened("delta-one-ask", &base(40), &changed(40));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, W, H);
    let now = zendo::runtime::clock::now();
    let mut first = a.commands_of(press(KeyCode::Char('P')), now);
    first.extend(a.commands_of(Msg::Frame, now));
    assert!(first.iter().any(|c| matches!(c, Cmd::Diff(_))), "the first key asks");
    let mut second = a.commands_of(press(KeyCode::Char('Q')), now);
    second.extend(a.commands_of(Msg::Frame, now));
    assert!(!second.iter().any(|c| matches!(c, Cmd::Diff(_))), "no second ask while the first runs");
    a.perform_now(first);
    a.perform_now(second);
    let next = a.commands_of(Msg::Frame, zendo::runtime::clock::now());
    let ask = next.iter().find_map(|c| if let Cmd::Diff(ask) = c { Some(ask) } else { None }).expect("the newest text is asked for after the answer");
    assert!(ask.new.contains("PQ"), "the ask has both keys");
    a.perform_now(next);
    let _ = std::fs::remove_dir_all(&root);
}
