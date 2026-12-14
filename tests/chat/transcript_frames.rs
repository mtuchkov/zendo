//! A frame is no message (VIEW-1, MSG-4, VIEW-10, BUDGET-1): a draw changes nothing that `update`
//! reads of the transcript, so a click after a frame takes the row that the frame showed
//! (PANES-46), also while the counts of the rows of a long thread are guesses.
use crate::common;
use common::{app, draw, rekey, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::agent::Event;
use zendo::core::app::{At, Item, Msg, ViewMsg};
use zendo::keys::Pane;
use zendo::runtime::Driver as App;
use zendo::text::select::Region;

fn rows(buf: &ratatui::buffer::Buffer, w: u16, h: u16) -> Vec<String> {
    (0..h).map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>()).collect()
}

/// A frame as the loop draws it: no fit before the draw.
fn loop_draw(a: &mut App, at: At, w: u16, h: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, at))).unwrap();
    rows(term.backend().buffer(), w, h)
}

fn long_text(i: usize) -> String {
    (0..(3 + i % 7)).map(|k| format!("item {i} paragraph {k} {}", "word ".repeat(10 + (i * 7 + k * 3) % 60))).collect::<Vec<_>>().join("\n\n")
}

/// An app with the chat open and a thread of `n` items. The folder of an interrupted earlier run
/// goes first (`repo`).
fn chat(name: &str, n: usize) -> (std::path::PathBuf, App) {
    let doc: String = (0..400).map(|i| format!("line {i} of the note {}\n\n", "text ".repeat(i % 30))).collect();
    let root = repo(name, &[("docs/notes/2026-11-18-n.md", &format!("# N\n\n{doc}"))]);
    let mut a = app(&root);
    a.agent_msg(zendo::core::agent::Msg::View(ViewMsg::Show));
    let k = zendo::core::app::info::key(&a);
    (0..n).for_each(|i| a.transcript(zendo::core::transcript::Msg::Item { key: k.clone(), item: if i % 2 == 0 { Item::User(format!("question {i}")) } else { Item::Agent(long_text(i)) }, now: std::time::Instant::now() }));
    (root, a)
}

fn body_of(a: &App) -> ratatui::layout::Rect {
    a.screen().regions().iter().find(|(r, _)| *r == Region::Panel).map(|(_, r)| *r).expect("the transcript is on the screen")
}

fn body_rows(screen: &[String], b: ratatui::layout::Rect) -> Vec<String> {
    screen[b.y as usize..b.bottom() as usize].iter().map(|r| r.chars().skip(b.x as usize).take(b.width as usize).collect::<String>().trim_end().to_string()).collect()
}

const W2: u16 = 172;

// PANES-46, VIEW-1, MSG-4, BUDGET-1: a click in the transcript puts the cursor under the pointer,
// also after a frame with no message, while the counts of the rows of the thread are guesses: the
// frame counts no item of the rows that the model holds.
#[test]
fn a_click_in_a_long_thread_takes_the_row_under_the_pointer() {
    let (root, mut a) = chat("r2b-click", 2);
    let _ = draw(&mut a, 140, 40);
    // A thread that comes back from the agent: its items come in a burst, with no fit between.
    let key = zendo::core::app::info::key(&a);
    let at = zendo::runtime::clock::now();
    (0..1200).for_each(|i| a.send_at(Msg::Agent(Event::Replay { key: key.clone(), user: i % 2 == 0, text: if i % 2 == 0 { format!("question {i}") } else { long_text(i) } }), at));
    let _ = draw(&mut a, 140, 40);
    a.agent_msg(zendo::core::agent::Msg::View(ViewMsg::Scroll { up: true, n: 6000 }));
    let mut wrong = Vec::new();
    for round in 0..12 {
        let screen = draw(&mut a, 140, 40);
        let b = body_of(&a);
        let rows = body_rows(&screen, b);
        let k = rows.iter().position(|r| r.contains("paragraph")).expect("a row with text");
        let guesses_before = a.agent.view().rows(a.agent.threads()).len();
        {
            // The loop draws again with no message (VIEW-10): a frame of an animation.
            let mut term = Terminal::new(TestBackend::new(140, 40)).unwrap();
            let at = zendo::runtime::clock::now();
            term.draw(|f| drop(a.draw_alone(f, at))).unwrap();
        }
        a.on_mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: b.x + 2, row: b.y + k as u16, modifiers: KeyModifiers::NONE });
        let (row, _) = a.agent.view().transcript().cursor();
        let text = a.agent.view().transcript().row_text(row, &a.agent.view().rows(a.agent.threads()));
        let moved = body_rows(&draw(&mut a, 140, 40), b) != rows;
        if text.trim() != rows[k].trim() || moved {
            wrong.push(format!("round {round}: the view moved: {moved}"));
            wrong.push(format!("round {round}: clicked {:?}, the cursor is on {:?} (rows {guesses_before})", rows[k].trim(), text.trim()));
        }
        a.on_mouse(MouseEvent { kind: MouseEventKind::Up(MouseButton::Left), column: b.x + 2, row: b.y + k as u16, modifiers: KeyModifiers::NONE });
        // Back to the input, so that the rows are not frozen for the next round.
        let key = a.keys.keys_of(Pane::Transcript, "input").first().unwrap().first;
        a.on_key(KeyEvent::new(key.code, rekey::mods(key)));
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "{} of 12 clicks:\n{}", wrong.len(), wrong.join("\n"));
}

// PANES-46, VIEW-1, MSG-4, BUDGET-1: a click in the transcript puts the cursor under the pointer,
// also after a frame with no message, while the counts of the rows of the thread are guesses: the
// frame counts no item of the rows that the model holds.
#[test]
fn a_click_after_a_new_width_takes_the_row_under_the_pointer() {
    // A thread that grew item by item: each count is sure at the first width.
    let (root, mut a) = chat("r2b-click-width", 1200);
    let _ = draw(&mut a, 140, 40);
    // The user makes the terminal wider: the chat pane has a new width.
    let _ = draw(&mut a, W2, 40);
    a.agent_msg(zendo::core::agent::Msg::View(ViewMsg::Scroll { up: true, n: 6000 }));
    let mut wrong = Vec::new();
    for round in 0..12 {
        let screen = draw(&mut a, W2, 40);
        let b = body_of(&a);
        let rows = body_rows(&screen, b);
        let k = rows.iter().position(|r| r.contains("paragraph")).expect("a row with text");
        let guesses_before = a.agent.view().rows(a.agent.threads()).len();
        {
            // The loop draws again with no message (VIEW-10): a frame of an animation.
            let mut term = Terminal::new(TestBackend::new(W2, 40)).unwrap();
            let at = zendo::runtime::clock::now();
            term.draw(|f| drop(a.draw_alone(f, at))).unwrap();
        }
        a.on_mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: b.x + 2, row: b.y + k as u16, modifiers: KeyModifiers::NONE });
        let (row, _) = a.agent.view().transcript().cursor();
        let text = a.agent.view().transcript().row_text(row, &a.agent.view().rows(a.agent.threads()));
        let moved = body_rows(&draw(&mut a, W2, 40), b) != rows;
        if text.trim() != rows[k].trim() || moved {
            wrong.push(format!("round {round}: the view moved: {moved}"));
            wrong.push(format!("round {round}: clicked {:?}, the cursor is on {:?} (rows {guesses_before})", rows[k].trim(), text.trim()));
        }
        a.on_mouse(MouseEvent { kind: MouseEventKind::Up(MouseButton::Left), column: b.x + 2, row: b.y + k as u16, modifiers: KeyModifiers::NONE });
        // Back to the input, so that the rows are not frozen for the next round.
        let key = a.keys.keys_of(Pane::Transcript, "input").first().unwrap().first;
        a.on_key(KeyEvent::new(key.code, rekey::mods(key)));
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "{} of 12 clicks:\n{}", wrong.len(), wrong.join("\n"));
}

// VIEW-1, MSG-4, BUDGET-1: a frame with no message (VIEW-10) changes nothing that `update` reads:
// the rows of the transcript of the model stay, while the counts of most items are guesses.
#[test]
fn a_frame_leaves_the_rows_of_the_transcript_of_the_model() {
    let (root, mut a) = chat("r2b-frame", 2);
    let _ = draw(&mut a, 140, 40);
    let key = zendo::core::app::info::key(&a);
    let at = zendo::runtime::clock::now();
    (0..1200).for_each(|i| a.send_at(Msg::Agent(Event::Replay { key: key.clone(), user: i % 2 == 0, text: if i % 2 == 0 { format!("question {i}") } else { long_text(i) } }), at));
    a.send_at(Msg::Tick, at);
    let before = a.agent.view().rows(a.agent.threads()).len();
    let _ = loop_draw(&mut a, at, 140, 40);
    let after_one = a.agent.view().rows(a.agent.threads()).len();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(before, after_one, "the rows of the transcript in the model before and after one frame");
}

// PANES-50, PANES-46, VIEW-1, MSG-4 (the review of the fix of R2B-2): a drag in the transcript
// after events of the agent that skipped the fit, and a frame after them, selects the rows that
// the frame showed, while the counts of the rows of the thread are guesses; the release copies
// their text.
#[test]
fn a_drag_after_an_event_of_the_agent_selects_the_rows_that_show() {
    let (root, mut a) = chat("frames-drag", 600);
    let _ = draw(&mut a, 140, 40);
    let _ = draw(&mut a, W2, 40);
    a.agent_msg(zendo::core::agent::Msg::View(ViewMsg::Scroll { up: true, n: 3000 }));
    let key = zendo::core::app::info::key(&a);
    let mut wrong = Vec::new();
    for round in 0..6 {
        let _ = draw(&mut a, W2, 40);
        let at = zendo::runtime::clock::now();
        (0..3).for_each(|i| a.send_at(Msg::Agent(Event::Text { key: key.clone(), text: format!("\n\nstreamed {round} {i} {}", "more ".repeat(30)) }), at));
        let b = body_of(&a);
        let rows = body_rows(&loop_draw(&mut a, at, W2, 40), b);
        let k = rows.iter().position(|r| r.contains("paragraph")).expect("a row with text");
        let mouse = |a: &mut App, kind: MouseEventKind, row: usize, column: u16| a.on_mouse(MouseEvent { kind, column, row: b.y + row as u16, modifiers: KeyModifiers::NONE });
        mouse(&mut a, MouseEventKind::Down(MouseButton::Left), k, b.x);
        mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), k + 2, b.x + 9);
        let selected = a.agent.view().transcript().selection().map(|((r1, _), (r2, _))| (r1..=r2).map(|r| a.agent.view().transcript().row_text(r, &a.agent.view().rows(a.agent.threads())).trim_end().to_string()).collect::<Vec<_>>());
        mouse(&mut a, MouseEventKind::Up(MouseButton::Left), k + 2, b.x + 9);
        let copied: Vec<String> = a.take_clip().unwrap_or_default().lines().map(String::from).collect();
        let want = rows[k..k + 3].to_vec();
        let first_words = |row: &str| row.chars().take(10).collect::<String>().trim_end().to_string();
        if selected.as_ref() != Some(&want) || copied.len() != 3 || copied[0] != want[0] || copied[2] != first_words(&want[2]) {
            wrong.push(format!("round {round}: dragged over {want:?}, selected {selected:?}, copied {copied:?}"));
        }
        let key = a.keys.keys_of(Pane::Transcript, "input").first().unwrap().first;
        a.on_key(KeyEvent::new(key.code, rekey::mods(key)));
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(wrong.is_empty(), "{} of 6 drags:\n{}", wrong.len(), wrong.join("\n"));
}

// PANES-51 (W45-8), by keys alone: `tab` gives the keys to the transcript, a selection starts,
// and the key of the file tree takes the focus away and leaves the transcript on. While the
// counts of the rows of the thread arrive, the cursor and the selection keep their text.
fn act(a: &mut App, pane: Pane, name: &str) {
    let k = a.keys.keys_of(pane, name).first().unwrap().first;
    a.on_key(KeyEvent::new(k.code, rekey::mods(k)));
}

#[tokio::test]
async fn the_cursor_keeps_its_text_after_the_key_of_the_tree() {
    let root = repo("transcript-frames-tree-key", &[("docs/notes/2026-11-18-n.md", "# N\n\ntext\n")]);
    let mut a = app(&root);
    a.agent_msg(zendo::core::agent::Msg::View(ViewMsg::Show));
    a.focus_on(zendo::core::app::Focus::Claude);
    draw(&mut a, 160, 40);
    let key = zendo::core::app::info::key(&a);
    let at = zendo::runtime::clock::now();
    let text = |i: usize| (0..3 + i % 7).map(|k| format!("item {i} paragraph {k} {}", "word ".repeat(10 + (i * 7 + k * 3) % 60))).collect::<Vec<_>>().join("\n\n");
    (0..1200).for_each(|i| a.send_at(Msg::Agent(Event::Replay { key: key.clone(), user: i % 2 == 0, text: if i % 2 == 0 { format!("question {i}") } else { text(i) } }), at));
    draw(&mut a, 160, 40);
    a.on_key(KeyEvent::new(ratatui::crossterm::event::KeyCode::Tab, KeyModifiers::NONE));
    (0..8).for_each(|_| act(&mut a, Pane::Transcript, "page_up"));
    act(&mut a, Pane::Transcript, "select");
    (0..3).for_each(|_| act(&mut a, Pane::Transcript, "up"));
    let cursor = |a: &App| {
        let (t, rows) = (a.agent.view().transcript(), a.agent.view().rows(a.agent.threads()));
        format!("{}|{}", t.row_text(t.cursor().0, &rows), t.row_text(t.cursor().0 + 1, &rows))
    };
    let before = cursor(&a);
    let len = a.agent.view().rows(a.agent.threads()).len();
    act(&mut a, Pane::Global, "toggle_tree");
    assert!(a.agent.view().transcript().on() && a.focus == zendo::core::app::Focus::Tree);
    let mut moved = Vec::new();
    for cycle in 0..60 {
        a.send(Msg::Tick);
        if cycle % 10 == 5 {
            a.send(Msg::Agent(Event::Text { key: key.clone(), text: " more".into() }));
        }
        draw(&mut a, 160, 40);
        if cursor(&a) != before {
            moved.push(format!("cycle {cycle}: {:?}", cursor(&a)));
        }
    }
    let now = a.agent.view().rows(a.agent.threads()).len();
    let _ = std::fs::remove_dir_all(&root);
    assert!(len != now, "the counts arrived: {len} rows, then {now}");
    assert!(moved.is_empty(), "the cursor was on {before:?}\n{}", moved.iter().take(3).cloned().collect::<Vec<_>>().join("\n"));
}
