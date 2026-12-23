//! The driver of the tests draws as the loop of the program draws (MSG-8, LAYOUT-3): after
//! messages it sends `Frame`, and the core lays the rows that the frame shows; `update` skips the
//! fit for an event of the agent that leaves the layout equal. Each script here plays in two apps,
//! one drawn as the driver and the loop draw and one with the full fit of an input before each
//! draw, and each frame of the two is the same screen.

use crate::common;
use common::{app, rekey, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use zendo::core::agent;
use zendo::core::agent::transcript;
use zendo::core::app::{At, Item, Msg, ViewMsg, info};
use zendo::core::shared::agent::{Event, ToolState};
use zendo::keys::Pane;
use zendo::runtime::platform::{Driver as App, clock};

fn rows(buf: &Buffer, w: u16, h: u16) -> Vec<String> {
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// A frame as the loop draws it, through the driver: no fit before the draw; after messages,
/// `Frame` first (MSG-8), and none for the frame of an animation (VIEW-10).
fn loop_draw(a: &mut App, at: At, w: u16, h: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.draw_at(f, at)).unwrap();
    rows(term.backend().buffer(), w, h)
}

/// A frame of the model with the full fit that `update` runs after an input (LAYOUT-3): a message
/// that changes nothing, whose step ends with the fit, and the draw of the view alone.
fn fitted_draw(a: &mut App, at: At, w: u16, h: u16) -> Vec<String> {
    a.send_at(Msg::Highlighted, at);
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

fn after(start: At, ms: u64) -> At {
    let mut at = start;
    at.instant += Duration::from_millis(ms);
    at.local += chrono::Duration::milliseconds(ms as i64);
    at
}

// MSG-8, LAYOUT-3: the loop draws after an event of the agent with no fit, after `Frame`; the
// model with a full fit shows the same screen for the same messages, here with a view away from
// the end.
#[test]
fn the_loop_and_the_full_fit_show_the_same_screen_under_a_stream() {
    let (w, h) = (140u16, 40u16);
    let (root_a, mut a) = chat("driver-draw-loop", 300);
    let (root_b, mut b) = chat("driver-draw-fitted", 300);
    let start = clock::now();
    for app in [&mut a, &mut b] {
        app.send_at(
            Msg::Resize {
                width: w,
                height: h,
            },
            start,
        );
    }
    let _ = (
        loop_draw(&mut a, start, w, h),
        fitted_draw(&mut b, start, w, h),
    );
    // The user scrolls the transcript up, away from the end.
    for app in [&mut a, &mut b] {
        app.agent_msg(agent::Msg::View(ViewMsg::Scroll { up: true, n: 200 }));
    }
    let key = info::key(&a);
    let mut diffs = Vec::new();
    for step in 0..60u64 {
        let at = after(start, 100 + step * 120);
        let event = || Event::Text {
            key: key.clone(),
            text: format!("streamed {step} {}\n\n", "more ".repeat(40)),
        };
        a.send_at(Msg::agent(event()), at);
        b.send_at(Msg::agent(event()), at);
        let (sa, sb) = (loop_draw(&mut a, at, w, h), fitted_draw(&mut b, at, w, h));
        if sa != sb {
            let row = sa.iter().zip(&sb).position(|(x, y)| x != y).unwrap();
            diffs.push(format!(
                "step {step} row {row}:\n  loop  : {}\n  fitted: {}",
                sa[row].trim_end(),
                sb[row].trim_end()
            ));
        }
    }
    let _ = (fs::remove_dir_all(&root_a), fs::remove_dir_all(&root_b));
    assert!(
        diffs.is_empty(),
        "{} of 60 frames differ:\n{}",
        diffs.len(),
        diffs.iter().take(4).cloned().collect::<Vec<_>>().join("\n")
    );
}

// LAYOUT-3 (review W53X-9): a step of the core alone, here the open of a file with no message,
// gets the corrections of `update` before the next draw of the driver: the frame shows the file,
// and it is the frame of the full fit, as after the message that would open it.
#[test]
fn a_step_alone_gets_the_full_fit_before_the_draw() {
    let (w, h) = (140u16, 40u16);
    let open = |name: &str| {
        let root = repo(
            name,
            &[
                ("docs/notes/2026-11-18-n.md", "# N\n\nthe first note\n"),
                ("docs/b.md", "# B\n\nthe text of the other file\n"),
            ],
        );
        // The head of the file shows the minute of its last change: the two copies get one time,
        // so two repositories written on both sides of a minute show the same frame.
        let changed = SystemTime::UNIX_EPOCH + Duration::from_secs(1_795_000_000);
        fs::File::options()
            .write(true)
            .open(root.join("docs/b.md"))
            .unwrap()
            .set_modified(changed)
            .unwrap();
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: w,
            height: h,
        });
        (root, a)
    };
    let ((root_a, mut a), (root_b, mut b)) =
        (open("driver-draw-alone"), open("driver-draw-alone-fitted"));
    let start = clock::now();
    let _ = (
        loop_draw(&mut a, start, w, h),
        fitted_draw(&mut b, start, w, h),
    );
    for (root, app) in [(&root_a, &mut a), (&root_b, &mut b)] {
        app.open_waiting(root.join("docs/b.md"));
    }
    let at = after(start, 100);
    let (sa, sb) = (loop_draw(&mut a, at, w, h), fitted_draw(&mut b, at, w, h));
    let _ = (fs::remove_dir_all(&root_a), fs::remove_dir_all(&root_b));
    assert!(
        sb.join("\n").contains("the text of the other file"),
        "the file opens: {sb:#?}"
    );
    assert_eq!(sa, sb, "the frame after a step alone");
}

#[derive(Clone)]
enum Do {
    Text(&'static str),
    Tool(&'static str, ToolState),
    TurnEnd,
    Act(Pane, &'static str),
    Char(char),
    Code(KeyCode),
    Resize(u16, u16),
    Tick,
    /// A frame of an animation: no message.
    Frame,
}

fn msg_of(a: &App, what: &Do, key: &str) -> Option<Msg> {
    Some(match what {
        Do::Text(t) => Msg::agent(Event::Text {
            key: key.into(),
            text: (*t).into(),
        }),
        Do::Tool(id, state) => Msg::agent(Event::Tool {
            key: key.into(),
            id: (*id).into(),
            title: format!("run {id}"),
            kind: "execute".into(),
            state: *state,
            info: Default::default(),
        }),
        Do::TurnEnd => Msg::agent(Event::TurnEnd {
            key: key.into(),
            stop: "end_turn".into(),
        }),
        Do::Act(pane, name) => {
            let k = a
                .keys
                .keys_of(*pane, name)
                .first()
                .unwrap_or_else(|| panic!("no key for {name}"))
                .first;
            Msg::Key(KeyEvent::new(k.code, rekey::mods(k)))
        }
        Do::Char(c) => Msg::Key(KeyEvent::new(KeyCode::Char(*c), KeyModifiers::NONE)),
        Do::Code(c) => Msg::Key(KeyEvent::new(*c, KeyModifiers::NONE)),
        Do::Resize(w, h) => Msg::Resize {
            width: *w,
            height: *h,
        },
        Do::Tick => Msg::Tick,
        Do::Frame => return None,
    })
}

/// Plays `script` in two apps, one drawn as the loop draws and one with the full fit before each
/// draw; the frames that differ.
fn play(name: &str, items: usize, script: &[Do]) -> Vec<String> {
    let (mut w, mut h) = (140u16, 40u16);
    let (root_a, mut a) = chat(&format!("{name}-loop"), items);
    let (root_b, mut b) = chat(&format!("{name}-fitted"), items);
    let start = clock::now();
    for app in [&mut a, &mut b] {
        app.send_at(
            Msg::Resize {
                width: w,
                height: h,
            },
            start,
        );
    }
    let _ = (
        loop_draw(&mut a, start, w, h),
        fitted_draw(&mut b, start, w, h),
    );
    let key = info::key(&a);
    let mut diffs = Vec::new();
    for (step, what) in script.iter().enumerate() {
        let at = after(start, 100 + step as u64 * 700);
        if let Do::Resize(nw, nh) = what {
            (w, h) = (*nw, *nh);
        }
        if let (Some(ma), Some(mb)) = (msg_of(&a, what, &key), msg_of(&b, what, &key)) {
            a.send_at(ma, at);
            b.send_at(mb, at);
        }
        let (sa, sb) = (loop_draw(&mut a, at, w, h), fitted_draw(&mut b, at, w, h));
        if sa != sb {
            let row = sa.iter().zip(&sb).position(|(x, y)| x != y).unwrap();
            diffs.push(format!(
                "step {step} row {row}:\n  loop  : {}\n  fitted: {}",
                sa[row].trim_end(),
                sb[row].trim_end()
            ));
        }
    }
    let _ = (fs::remove_dir_all(&root_a), fs::remove_dir_all(&root_b));
    diffs
}

fn report(diffs: Vec<String>) {
    assert!(
        diffs.is_empty(),
        "{} frames differ:\n{}",
        diffs.len(),
        diffs.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
    );
}

const STREAM: &str = "streamed text with many words that wrap over the rows of the pane again and again and again\n\nand more\n\n";

// MSG-8, LAYOUT-3: write mode with keys between the events of the agent.
#[test]
fn write_mode_under_a_stream() {
    use zendo::core::shared::agent::ToolState::{Done, Running};
    let mut s = vec![
        Do::Act(Pane::Read, "bottom"),
        Do::Text(STREAM),
        Do::Act(Pane::Read, "write"),
    ];
    for c in "hello world ".chars() {
        s.extend([Do::Char(c), Do::Text(STREAM)]);
    }
    s.extend([
        Do::Tool("t1", Running),
        Do::Frame,
        Do::Frame,
        Do::Code(KeyCode::Enter),
        Do::Text(STREAM),
        Do::Tool("t1", Done),
        Do::Frame,
    ]);
    s.extend([
        Do::Act(Pane::Write, "page_up"),
        Do::Text(STREAM),
        Do::Act(Pane::Write, "page_up"),
        Do::Text(STREAM),
        Do::Frame,
        Do::Act(Pane::Write, "done"),
        Do::Text(STREAM),
        Do::TurnEnd,
        Do::Frame,
    ]);
    report(play("driver-draw-write", 120, &s));
}

// MSG-8, LAYOUT-3: moves in read mode.
#[test]
fn read_moves_under_a_stream() {
    let mut s = vec![];
    for _ in 0..12 {
        s.extend([
            Do::Text(STREAM),
            Do::Act(Pane::Read, "page_down"),
            Do::Text(STREAM),
            Do::Frame,
        ]);
    }
    s.extend([
        Do::Act(Pane::Global, "wider"),
        Do::Text(STREAM),
        Do::Act(Pane::Read, "bottom"),
        Do::Text(STREAM),
        Do::Act(Pane::Read, "top"),
        Do::Text(STREAM),
    ]);
    report(play("driver-draw-read", 120, &s));
}

// MSG-8, LAYOUT-3: a resize, the theme list, the tree and the column width.
#[test]
fn a_resize_and_a_theme_under_a_stream() {
    let s = vec![
        Do::Text(STREAM),
        Do::Resize(100, 30),
        Do::Text(STREAM),
        Do::Frame,
        Do::Resize(160, 50),
        Do::Text(STREAM),
        Do::Act(Pane::Read, "theme"),
        Do::Text(STREAM),
        Do::Act(Pane::Theme, "down"),
        Do::Text(STREAM),
        Do::Frame,
        Do::Act(Pane::Theme, "keep"),
        Do::Text(STREAM),
        Do::Frame,
        Do::Act(Pane::Global, "toggle_tree"),
        Do::Text(STREAM),
        Do::Frame,
        Do::Act(Pane::Global, "wider"),
        Do::Text(STREAM),
        Do::Act(Pane::Global, "narrower"),
        Do::Text(STREAM),
        Do::Resize(80, 24),
        Do::Text(STREAM),
        Do::Frame,
    ];
    report(play("driver-draw-resize", 200, &s));
}

// MSG-8, LAYOUT-3: a float over the pane, with a resize.
#[test]
fn the_float_under_a_stream() {
    let mut s = vec![
        Do::Text(STREAM),
        Do::Act(Pane::Global, "new_note"),
        Do::Text(STREAM),
    ];
    for c in "a float note\n\nwith text ".chars() {
        s.extend([
            if c == '\n' {
                Do::Code(KeyCode::Enter)
            } else {
                Do::Char(c)
            },
            Do::Text(STREAM),
        ]);
    }
    s.extend([
        Do::Frame,
        Do::Resize(110, 32),
        Do::Text(STREAM),
        Do::Frame,
        Do::Tick,
        Do::Text(STREAM),
        Do::Frame,
    ]);
    report(play("driver-draw-float", 80, &s));
}

// MSG-8, LAYOUT-3: the keys of the transcript with a tool that runs.
#[test]
fn the_transcript_keys_under_a_stream() {
    use zendo::core::shared::agent::ToolState::{Done, Running};
    let mut s = vec![
        Do::Act(Pane::Global, "next_pane"),
        Do::Text(STREAM),
        Do::Code(KeyCode::Tab),
        Do::Text(STREAM),
    ];
    for _ in 0..6 {
        s.extend([
            Do::Act(Pane::Transcript, "page_up"),
            Do::Text(STREAM),
            Do::Frame,
            Do::Tool("t2", Running),
            Do::Frame,
        ]);
    }
    s.extend([
        Do::Act(Pane::Transcript, "select"),
        Do::Act(Pane::Transcript, "select_up"),
        Do::Text(STREAM),
        Do::Act(Pane::Transcript, "top"),
        Do::Text(STREAM),
        Do::Frame,
        Do::Act(Pane::Transcript, "bottom"),
        Do::Text(STREAM),
        Do::Act(Pane::Transcript, "input"),
        Do::Text(STREAM),
        Do::Tool("t2", Done),
        Do::TurnEnd,
        Do::Frame,
    ]);
    report(play("driver-draw-keys", 300, &s));
}

// LAYOUT-3, PANES-60 (review R-1): a stream of one row at a time, with no fit between its events,
// and bursts of many rows, with the timers of the scroll to the end: the loop shows the same
// screen as the full fit.
#[test]
fn single_rows_and_bursts_under_a_stream() {
    let mut s = vec![Do::Text("\n\nthe answer starts")];
    for _ in 0..8 {
        s.extend([
            Do::Text("\none more row"),
            Do::Text("\none more row"),
            Do::Frame,
        ]);
    }
    for _ in 0..4 {
        s.extend([
            Do::Text(STREAM),
            Do::Tick,
            Do::Text("\none more row"),
            Do::Tick,
            Do::Frame,
        ]);
    }
    s.extend([Do::TurnEnd, Do::Tick, Do::Frame]);
    report(play("driver-draw-single-rows", 60, &s));
}

/// A text of about 1.5 KB: a burst of them is more than one budget of counts.
const LONG: &str = "a longer text after the tool, with words that wrap over the rows of the pane again and again, and again and again and again, so that the count of its rows is a guess until a fit counts it. a longer text after the tool, with words that wrap over the rows of the pane again and again, and again and again and again, so that the count of its rows is a guess until a fit counts it. a longer text after the tool, with words that wrap over the rows of the pane again and again, and again and again and again, so that the count of its rows is a guess until a fit counts it. a longer text after the tool, with words that wrap over the rows of the pane again and again, and again and again and again, so that the count of its rows is a guess until a fit counts it. a longer text after the tool, with words that wrap over the rows of the pane again and again, and again and again and again, so that the count of its rows is a guess until a fit counts it.";

// LAYOUT-3, PANES-65 (review M-1): a burst of many items, more than four screens below a view at
// the end and more than one budget of counts, and the timers of the scroll to the end: the speed
// is the same in the loop and with the full fit, which counts other items meanwhile.
#[test]
fn a_burst_of_items_under_a_stream() {
    use zendo::core::shared::agent::ToolState::Done;
    let mut s = vec![Do::Text("\n\nthe answer starts")];
    for k in 0..120 {
        let id: &'static str = Box::leak(format!("burst-{k}").into_boxed_str());
        s.extend([Do::Tool(id, Done), Do::Text(LONG)]);
    }
    for _ in 0..30 {
        s.extend([Do::Tick, Do::Frame]);
    }
    s.extend([Do::TurnEnd, Do::Tick, Do::Frame]);
    report(play("driver-draw-burst", 60, &s));
}
