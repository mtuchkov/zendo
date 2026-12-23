//! A frame is no message (VIEW-1, MSG-4, VIEW-10, BUDGET-1): a draw changes nothing that `update`
//! reads of the transcript, so a click after a frame takes the row that the frame showed
//! (PANES-46), also while the counts of the rows of a long thread are guesses.
use crate::common;
use common::{app, draw, rekey, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::fs;
use std::path::PathBuf;
use zendo::core::agent;
use zendo::core::agent::transcript;
use zendo::core::app::query;
use zendo::core::app::{At, Focus, Item, Msg, ViewMsg, info};
use zendo::core::shared::agent::Event;
use zendo::keys::Pane;
use zendo::runtime::platform::{Driver as App, clock};
use zendo::text::select::Region;

fn rows(buf: &Buffer, w: u16, h: u16) -> Vec<String> {
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// A frame as the loop draws it: no fit before the draw.
fn loop_draw(a: &mut App, at: At, w: u16, h: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, at))).unwrap();
    rows(term.backend().buffer(), w, h)
}

fn long_text(i: usize) -> String {
    (0..(3 + i % 7))
        .map(|k| {
            format!(
                "item {i} paragraph {k} {}",
                "word ".repeat(10 + (i * 7 + k * 3) % 60)
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// An app with the chat open and a thread of `n` items. The folder of an interrupted earlier run
/// goes first (`repo`).
fn chat(name: &str, n: usize) -> (PathBuf, App) {
    let doc: String = (0..400)
        .map(|i| format!("line {i} of the note {}\n\n", "text ".repeat(i % 30)))
        .collect();
    let root = repo(
        name,
        &[("docs/notes/2026-11-18-n.md", &format!("# N\n\n{doc}"))],
    );
    let mut a = app(&root);
    a.agent_msg(agent::Msg::View(ViewMsg::Show));
    let k = info::key(&a);
    (0..n).for_each(|i| {
        a.transcript(transcript::Msg::Item {
            key: k.clone(),
            item: if i % 2 == 0 {
                Item::User(format!("question {i}"))
            } else {
                Item::Agent(long_text(i))
            },
        })
    });
    (root, a)
}

fn body_of(a: &App) -> Rect {
    a.screen()
        .regions()
        .iter()
        .find(|(r, _)| *r == Region::Panel)
        .map(|(_, r)| *r)
        .expect("the transcript is on the screen")
}

fn body_rows(screen: &[String], b: Rect) -> Vec<String> {
    screen[b.y as usize..b.bottom() as usize]
        .iter()
        .map(|r| {
            r.chars()
                .skip(b.x as usize)
                .take(b.width as usize)
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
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
    replay_burst(&mut a, 1200);
    let _ = draw(&mut a, 140, 40);
    a.agent_msg(agent::Msg::View(ViewMsg::Scroll { up: true, n: 6000 }));
    let wrong = click_rounds(&mut a, 140);
    let _ = fs::remove_dir_all(&root);
    assert!(
        wrong.is_empty(),
        "{} of 12 clicks:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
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
    a.agent_msg(agent::Msg::View(ViewMsg::Scroll { up: true, n: 6000 }));
    let wrong = click_rounds(&mut a, W2);
    let _ = fs::remove_dir_all(&root);
    assert!(
        wrong.is_empty(),
        "{} of 12 clicks:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Twelve rounds of a click in the transcript on a screen `w` cells wide, each after a frame with
/// no message: what went wrong in each round.
fn click_rounds(a: &mut App, w: u16) -> Vec<String> {
    let mut wrong = Vec::new();
    for round in 0..12 {
        let screen = draw(a, w, 40);
        let b = body_of(a);
        let rows = body_rows(&screen, b);
        let k = rows
            .iter()
            .position(|r| r.contains("paragraph"))
            .expect("a row with text");
        let guesses_before = query::agent(a).view().rows(query::agent(a).threads()).len();
        // The loop draws again with no message (VIEW-10): a frame of an animation.
        let _ = loop_draw(a, clock::now(), w, 40);
        mouse_at(
            a,
            MouseEventKind::Down(MouseButton::Left),
            b.x + 2,
            b.y + k as u16,
        );
        let text = cursor_row(a, 0);
        let moved = body_rows(&draw(a, w, 40), b) != rows;
        if text.trim() != rows[k].trim() || moved {
            wrong.push(format!("round {round}: the view moved: {moved}"));
            wrong.push(format!(
                "round {round}: clicked {:?}, the cursor is on {:?} (rows {guesses_before})",
                rows[k].trim(),
                text.trim()
            ));
        }
        mouse_at(
            a,
            MouseEventKind::Up(MouseButton::Left),
            b.x + 2,
            b.y + k as u16,
        );
        // Back to the input, so that the rows are not frozen for the next round.
        act(a, Pane::Transcript, "input");
    }
    wrong
}

/// A thread of `n` items that comes back from the agent: the items come in a burst at one
/// instant, with no fit between.
fn replay_burst(a: &mut App, n: usize) {
    let key = info::key(a);
    let at = clock::now();
    (0..n).for_each(|i| {
        a.send_at(
            Msg::agent(Event::Replay {
                key: key.clone(),
                user: i % 2 == 0,
                text: if i % 2 == 0 {
                    format!("question {i}")
                } else {
                    long_text(i)
                },
            }),
            at,
        )
    });
}

/// The first ten characters of `row`, without trailing blanks: the part of the last row that a
/// drag to its tenth column copies.
fn first_words(row: &str) -> String {
    row.chars()
        .take(10)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// A mouse event of the `kind` at the cell (`column`, `row`) of the screen.
fn mouse_at(a: &mut App, kind: MouseEventKind, column: u16, row: u16) {
    a.on_mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

/// The text of the row `below` rows under the cursor of the transcript.
fn cursor_row(a: &App, below: usize) -> String {
    let t = query::agent(a).view().transcript();
    t.row_text(
        t.cursor().0 + below,
        &query::agent(a).view().rows(query::agent(a).threads()),
    )
}

/// The text of each row of the selection of the transcript, without its trailing blanks.
fn selected_rows(a: &App) -> Option<Vec<String>> {
    let t = query::agent(a).view().transcript();
    t.selection().map(|((r1, _), (r2, _))| {
        (r1..=r2)
            .map(|r| {
                t.row_text(r, &query::agent(a).view().rows(query::agent(a).threads()))
                    .trim_end()
                    .to_string()
            })
            .collect()
    })
}

// VIEW-1, MSG-4, BUDGET-1: a frame with no message (VIEW-10) changes nothing that `update` reads:
// the rows of the transcript of the model stay, while the counts of most items are guesses.
#[test]
fn a_frame_leaves_the_rows_of_the_transcript_of_the_model() {
    let (root, mut a) = chat("r2b-frame", 2);
    let _ = draw(&mut a, 140, 40);
    let key = info::key(&a);
    let at = clock::now();
    (0..1200).for_each(|i| {
        a.send_at(
            Msg::agent(Event::Replay {
                key: key.clone(),
                user: i % 2 == 0,
                text: if i % 2 == 0 {
                    format!("question {i}")
                } else {
                    long_text(i)
                },
            }),
            at,
        )
    });
    a.send_at(Msg::Tick, at);
    let before = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .len();
    let _ = loop_draw(&mut a, at, 140, 40);
    let after_one = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .len();
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        before, after_one,
        "the rows of the transcript in the model before and after one frame"
    );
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
    a.agent_msg(agent::Msg::View(ViewMsg::Scroll { up: true, n: 3000 }));
    let key = info::key(&a);
    let mut wrong = Vec::new();
    for round in 0..6 {
        let _ = draw(&mut a, W2, 40);
        let at = clock::now();
        (0..3).for_each(|i| {
            a.send_at(
                Msg::agent(Event::Text {
                    key: key.clone(),
                    text: format!("\n\nstreamed {round} {i} {}", "more ".repeat(30)),
                }),
                at,
            )
        });
        let b = body_of(&a);
        let rows = body_rows(&loop_draw(&mut a, at, W2, 40), b);
        let k = rows
            .iter()
            .position(|r| r.contains("paragraph"))
            .expect("a row with text");
        let row = |k: usize| b.y + k as u16;
        mouse_at(&mut a, MouseEventKind::Down(MouseButton::Left), b.x, row(k));
        mouse_at(
            &mut a,
            MouseEventKind::Drag(MouseButton::Left),
            b.x + 9,
            row(k + 2),
        );
        let selected = selected_rows(&a);
        mouse_at(
            &mut a,
            MouseEventKind::Up(MouseButton::Left),
            b.x + 9,
            row(k + 2),
        );
        let copied: Vec<String> = a
            .take_clip()
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect();
        let want = rows[k..k + 3].to_vec();
        if selected.as_ref() != Some(&want)
            || copied.len() != 3
            || copied[0] != want[0]
            || copied[2] != first_words(&want[2])
        {
            wrong.push(format!(
                "round {round}: dragged over {want:?}, selected {selected:?}, copied {copied:?}"
            ));
        }
        act(&mut a, Pane::Transcript, "input");
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        wrong.is_empty(),
        "{} of 6 drags:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

fn act(a: &mut App, pane: Pane, name: &str) {
    let k = a.keys.keys_of(pane, name).first().unwrap().first;
    a.on_key(KeyEvent::new(k.code, rekey::mods(k)));
}

// PANES-51 (W45-8), by keys alone: `tab` gives the keys to the transcript, a selection starts,
// and the key of the file tree takes the focus away and leaves the transcript on. While the
// counts of the rows of the thread arrive, the cursor and the selection keep their text.
#[tokio::test]
async fn the_cursor_keeps_its_text_after_the_key_of_the_tree() {
    let root = repo(
        "transcript-frames-tree-key",
        &[("docs/notes/2026-11-18-n.md", "# N\n\ntext\n")],
    );
    let mut a = app(&root);
    a.agent_msg(agent::Msg::View(ViewMsg::Show));
    a.focus_on(Focus::Claude);
    draw(&mut a, 160, 40);
    let key = info::key(&a);
    replay_burst(&mut a, 1200);
    draw(&mut a, 160, 40);
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    (0..8).for_each(|_| act(&mut a, Pane::Transcript, "page_up"));
    act(&mut a, Pane::Transcript, "select");
    (0..3).for_each(|_| act(&mut a, Pane::Transcript, "up"));
    let cursor = |a: &App| format!("{}|{}", cursor_row(a, 0), cursor_row(a, 1));
    let before = cursor(&a);
    let len = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .len();
    act(&mut a, Pane::Global, "toggle_tree");
    assert!(query::agent(&a).view().transcript().on() && query::focus(&a) == Focus::Tree);
    let mut moved = Vec::new();
    for cycle in 0..60 {
        a.send(Msg::Tick);
        if cycle % 10 == 5 {
            a.send(Msg::agent(Event::Text {
                key: key.clone(),
                text: " more".into(),
            }));
        }
        draw(&mut a, 160, 40);
        if cursor(&a) != before {
            moved.push(format!("cycle {cycle}: {:?}", cursor(&a)));
        }
    }
    let now = query::agent(&a)
        .view()
        .rows(query::agent(&a).threads())
        .len();
    let _ = fs::remove_dir_all(&root);
    assert!(len != now, "the counts arrived: {len} rows, then {now}");
    assert!(
        moved.is_empty(),
        "the cursor was on {before:?}\n{}",
        moved.iter().take(3).cloned().collect::<Vec<_>>().join("\n")
    );
}
