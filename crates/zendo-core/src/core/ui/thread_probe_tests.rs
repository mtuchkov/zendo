//! A probe of the work of the chat pane with a long transcript: 5,000 items, about 5 MB (BUDGET-1,
//! VIEW-4, VIEW-6). The timing test is ignored; run it in release:
//! `cargo test --release --lib thread_probe -- --ignored --nocapture`.
use crate::core::agent::transcript;
use crate::core::agent::transcript::laid;
use crate::core::app::new::tests;
use crate::core::app::new::tests::agent_in;
use crate::core::app::{App, At, Focus, Item, Msg, Outgoing, ToolUse, chat, info, query, step};
use crate::core::docs::editor;
use crate::core::shared::agent;
use crate::core::shared::items;
use crate::core::times;
use crate::core::{app, ui};
use crate::text::counts;
use crate::text::decor::Decor;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

/// A message of the agent of about 1.9 KB: a heading, a paragraph, a list, a code fence, a table.
pub(super) fn agent_text(i: usize) -> String {
    let words = "The parser keeps each block of the text with its rows, so a change renders only its block. ";
    let mut s = format!("## Part {i}\n\n{}\n\n", words.repeat(5));
    s.push_str(
        &(1..=6)
            .map(|k| format!("- item {k} of part {i}: {}\n", &words[..60]))
            .collect::<String>(),
    );
    s.push_str("\n```rust\n");
    s.push_str(
        &(0..12)
            .map(|k| format!("let value_{k} = compute({i}, {k}) + offset; // step {k}\n"))
            .collect::<String>(),
    );
    s.push_str("```\n\n| name | rows | bytes |\n| ---- | ---- | ----- |\n");
    s.push_str(
        &(0..6)
            .map(|k| format!("| block {k} | {} | {} |\n", k * 3 + i % 7, k * 512))
            .collect::<String>(),
    );
    s.push_str(&format!("\n{}\n", &words[..80]));
    s
}

/// A question of the user of about 300 bytes.
pub(super) fn user_text(i: usize) -> String {
    format!(
        "Question {i}: why does the transcript draw all of its rows on each key? {}",
        "Look at the view and the cache of the rows. ".repeat(5)
    )
}

/// A run of three tool calls.
pub(super) fn tools(i: usize, now: Instant) -> Item {
    let tool = |k: usize, kind: &str| ToolUse {
        id: format!("t{i}-{k}"),
        title: format!("Read src/core/part_{i}_{k}.rs"),
        kind: kind.into(),
        state: agent::ToolState::Done,
        info: agent::ToolInfo {
            place: Some(format!("src/core/part_{i}_{k}.rs")),
            input: Some("cargo test".into()),
            output: vec!["ok".into(); 4],
            ..Default::default()
        },
        ..Default::default()
    };
    Item::Tools {
        uses: vec![tool(0, "read"), tool(1, "search"), tool(2, "execute")],
        started: now,
        took: Some(Duration::from_secs(3)),
    }
}

/// The item `i` of a long transcript: a question, a run of tools, and two messages of the agent.
pub(super) fn item(i: usize, now: Instant) -> Item {
    match i % 4 {
        0 => Item::User(user_text(i)),
        1 => tools(i, now),
        _ => Item::Agent(agent_text(i)),
    }
}

/// A model of 160 × 48 with the chat open and its input focused.
pub(super) fn chat_app() -> (App, At) {
    let mut app = tests::app();
    let at = times::now();
    step::update(
        &mut app,
        Msg::Resize {
            width: 160,
            height: 48,
        },
        at,
    );
    step::run(&mut app, chat::toggle_chat);
    assert_eq!(
        query::focus(&app),
        Focus::Claude,
        "the open chat has the keys"
    );
    (app, at)
}

/// The same with a thread of `n` items, the last a message of the agent, and a question of the
/// agent before it.
pub(super) fn long_app(n: usize) -> (App, At) {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let th = agent_in(&mut app).threads_mut().entry_in_test(&key);
    (0..n.saturating_sub(2)).for_each(|i| th.push(item(i, at.instant), at.instant));
    let q = agent::Question {
        field: "f".into(),
        text: "Which one?".into(),
        choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
        many: false,
        other: None,
    };
    th.push(
        Item::Question(Box::new(app::Ask::new(1, vec![q]))),
        at.instant,
    );
    th.push(Item::Agent(agent_text(n)), at.instant);
    (app, at)
}

/// The work of one action: its time, the items that the model of the thread of the chat laid and
/// counted, the entries that it visited, the bytes that the cache of the view hashed, and the
/// items that the model walked.
#[derive(Debug)]
pub(super) struct Work {
    pub ms: f64,
    pub laid: usize,
    pub counted: usize,
    pub visited: usize,
    pub bytes: usize,
    pub walked: usize,
}

/// The work of the model of the thread of the chat of `app` so far.
fn laid_work(app: &App) -> laid::Work {
    query::agent(app)
        .threads()
        .get(&info::key(app))
        .map(|t| t.laid().work())
        .unwrap_or_default()
}

pub(super) fn measure(app: &mut App, f: impl FnOnce(&mut App)) -> Work {
    let (before, bytes, walked) = (
        laid_work(app),
        counts::bytes_hashed(),
        items::items_walked(),
    );
    let t0 = Instant::now();
    f(app);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let after = laid_work(app);
    Work {
        ms,
        laid: after.laid - before.laid,
        counted: after.counted - before.counted,
        visited: after.visited - before.visited,
        bytes: counts::bytes_hashed() - bytes,
        walked: items::items_walked() - walked,
    }
}

/// A draw after messages, as the loop draws: the message of the frame first.
pub(super) fn frame_draw(term: &mut ratatui::Terminal<TestBackend>, app: &mut App, at: At) {
    step::update(app, Msg::Frame, at);
    draw(term, app, at);
}

pub(super) fn draw(term: &mut ratatui::Terminal<TestBackend>, app: &App, at: At) {
    term.draw(|f| drop(ui::draw(f, app, at, editor::Pass::Screen, Decor::none())))
        .expect("a draw");
}

fn key(app: &mut App, code: KeyCode, at: At) {
    step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), at);
}

/// The rows that the items of the thread of the chat hold in its model.
fn held(app: &App) -> usize {
    query::agent(app)
        .threads()
        .get(&info::key(app))
        .map_or(0, |t| t.laid().held())
}

/// A message of the agent of about 110 KB at the end of a thread of 100 items, drawn once.
fn long_message() -> (App, At, ratatui::Terminal<TestBackend>) {
    let (mut app, at) = long_app(100);
    let k = info::key(&app);
    let big: String = (0..60).map(agent_text).collect::<Vec<_>>().join("\n");
    agent_in(&mut app)
        .threads_mut()
        .entry_in_test(&k)
        .push(Item::Agent(big), at.instant);
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal");
    step::update(&mut app, Msg::Tick, at);
    draw(&mut term, &app, at);
    (app, at, term)
}

/// Ten streamed chunks into a last message of the agent of about 110 KB, each with its draw.
fn stream_into_a_long_message() -> Work {
    let (mut app, at, mut term) = long_message();
    let k = info::key(&app);
    measure(&mut app, |app| {
        for c in 0..10 {
            step::update(
                app,
                Msg::agent(agent::Event::Text {
                    key: k.clone(),
                    text: format!(" more words {c}"),
                }),
                at,
            );
            frame_draw(&mut term, app, at);
        }
    })
}

/// A burst of 100 streamed chunks into the same message with one draw after them, as the loop
/// takes the results that wait before it draws.
fn burst_into_a_long_message() -> Work {
    let (mut app, at, mut term) = long_message();
    let k = info::key(&app);
    measure(&mut app, |app| {
        for c in 0..100 {
            step::update(
                app,
                Msg::agent(agent::Event::Text {
                    key: k.clone(),
                    text: format!(" more words {c}"),
                }),
                at,
            );
        }
        frame_draw(&mut term, app, at);
    })
}

/// The replay of `n` items at the open of a chat, with a draw after each batch of 256 messages:
/// the work of all of it, and the longest batch with its draw in milliseconds.
fn replay(n: usize) -> (Work, f64) {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal");
    let (mut worst, mut batch) = (0f64, Instant::now());
    let all = measure(&mut app, |app| {
        for i in 0..n {
            let (user, text) = if i % 2 == 0 {
                (true, user_text(i))
            } else {
                (false, agent_text(i))
            };
            step::update(
                app,
                Msg::agent(agent::Event::Replay {
                    key: key.clone(),
                    user,
                    text,
                }),
                at,
            );
            if i % 256 == 255 || i + 1 == n {
                frame_draw(&mut term, app, at);
                worst = worst.max(batch.elapsed().as_secs_f64() * 1000.0);
                batch = Instant::now();
            }
        }
    });
    (all, worst)
}

/// Keys in the chat input, each with its fit and draw, until the rows of all items are counted, at
/// most `most`: the number of the cycles, the longest in milliseconds, and whether counts are left.
fn count_all(
    app: &mut App,
    term: &mut ratatui::Terminal<TestBackend>,
    at: At,
    most: usize,
) -> (usize, f64, bool) {
    let (mut cycles, mut worst) = (0, 0f64);
    let left = |app: &App| {
        query::agent(app)
            .threads()
            .get(&info::key(app))
            .is_some_and(|t| t.laid().counts_left())
    };
    key(app, KeyCode::Char('x'), at);
    while cycles < most && left(app) {
        let w = measure(app, |app| {
            key(app, KeyCode::Char('x'), at);
            frame_draw(term, app, at);
        });
        (cycles, worst) = (cycles + 1, worst.max(w.ms));
    }
    (cycles, worst, left(app))
}

/// An event of the agent in the thread `k`, with its draw.
fn event(
    app: &mut App,
    term: &mut ratatui::Terminal<TestBackend>,
    e: agent::Event,
    at: At,
) -> Work {
    measure(app, |app| {
        step::update(app, Msg::agent(e), at);
        frame_draw(term, app, at);
    })
}

/// The events of a turn and of a resume on the long transcript of `app`, each with its draw: a tool
/// call, its result, the end of the turn, and a resumed session.
fn agent_events(
    app: &mut App,
    term: &mut ratatui::Terminal<TestBackend>,
    at: At,
) -> Vec<(&'static str, Work)> {
    use crate::core::shared::agent::{Event, ToolInfo, ToolState};
    let key = info::key(app);
    let tool = |state: ToolState, title: &str| Event::Tool {
        key: key.clone(),
        id: "probe-1".into(),
        title: title.into(),
        kind: "execute".into(),
        state,
        info: ToolInfo::default(),
    };
    let call = event(app, term, tool(ToolState::Running, "Run cargo test"), at);
    let result = event(app, term, tool(ToolState::Done, ""), at);
    let end = event(
        app,
        term,
        Event::TurnEnd {
            key: key.clone(),
            stop: "end_turn".into(),
        },
        at,
    );
    let resumed = event(
        app,
        term,
        Event::Session {
            key: key.clone(),
            id: "earlier".into(),
            resumed: true,
        },
        at,
    );
    vec![
        ("tool call + draw", call),
        ("tool result + draw", result),
        ("end of a turn + draw", end),
        ("resumed session + draw", resumed),
    ]
}

/// The first steps of the probe on a thread of 5,000 items: the first cycle with its draw, a draw
/// with no change, a streamed chunk, a key, a page up, a new width and the width back.
fn first_steps(
    app: &mut App,
    term: &mut ratatui::Terminal<TestBackend>,
    at: At,
) -> Vec<(&'static str, Work)> {
    let k = info::key(app);
    let first = measure(app, |app| {
        step::update(app, Msg::Tick, at);
        frame_draw(term, app, at);
    });
    let second = measure(app, |app| draw(term, app, at));
    let chunk = measure(app, |app| {
        step::update(
            app,
            Msg::agent(agent::Event::Text {
                key: k.clone(),
                text: " more words".into(),
            }),
            at,
        );
        frame_draw(term, app, at);
    });
    let typed = measure(app, |app| {
        key(app, KeyCode::Char('x'), at);
        frame_draw(term, app, at);
    });
    let page = measure(app, |app| {
        key(app, KeyCode::PageUp, at);
        frame_draw(term, app, at);
    });
    let mut narrow_term = ratatui::Terminal::new(TestBackend::new(220, 48)).expect("a terminal");
    let resize = |width| Msg::Resize { width, height: 48 };
    let narrow = measure(app, |app| {
        step::update(app, resize(220), at);
        frame_draw(&mut narrow_term, app, at);
    });
    let narrow_key = measure(app, |app| {
        key(app, KeyCode::Char('x'), at);
        frame_draw(&mut narrow_term, app, at);
    });
    let back = measure(app, |app| {
        step::update(app, resize(160), at);
        frame_draw(term, app, at);
    });
    let back_key = measure(app, |app| {
        key(app, KeyCode::Char('x'), at);
        frame_draw(term, app, at);
    });
    vec![
        ("first cycle + draw", first),
        ("second draw", second),
        ("streamed chunk + draw", chunk),
        ("key + fit + draw", typed),
        ("page up + draw", page),
        ("new width + fit + draw", narrow),
        ("key after the new width", narrow_key),
        ("width back + fit + draw", back),
        ("key after the width back", back_key),
    ]
}

// BUDGET-1, VIEW-4, VIEW-6: the probe of W4.0, in release. It prints the work of the first cycle of
// a long thread with its draw, of a streamed chunk with its draw, of a key in the chat input with
// its fit and draw, of a page up in the transcript, of a new width, of the keys while counts are
// left, and of the open of a chat with a replay of 5,000 items.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_a_long_transcript() {
    // The first draw of a process loads the themes and the grammars: not the cost of a thread.
    let (mut warm, warm_at) = long_app(4);
    frame_draw(
        &mut ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal"),
        &mut warm,
        warm_at,
    );
    step::update(&mut warm, Msg::Tick, warm_at);
    let (mut app, at) = long_app(5000);
    let k = info::key(&app);
    let bytes: usize = query::agent(&app).threads().get(&k).map_or(0, |t| {
        t.items
            .iter()
            .map(|i| {
                if let Item::Agent(s) | Item::User(s) = i {
                    s.len()
                } else {
                    300
                }
            })
            .sum()
    });
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal");
    let steps = first_steps(&mut app, &mut term, at);
    let held_now = held(&app);
    let events = agent_events(&mut app, &mut term, at);
    let (replayed, replay_worst) = replay(5000);
    let counting = count_all(&mut app, &mut term, at, 2000);
    println!(
        "keys until all rows are counted: {} cycles, the longest {:.2} ms, counts left: {}; the longest batch of the replay with its draw: {replay_worst:.2} ms",
        counting.0, counting.1, counting.2
    );
    let (streamed, burst) = (stream_into_a_long_message(), burst_into_a_long_message());
    println!(
        "transcript: {} items, {} KB; rows held by the drawn thread: {held_now}",
        query::agent(&app)
            .threads()
            .get(&k)
            .map_or(0, |t| t.items.len()),
        bytes / 1024
    );
    for (name, w) in steps.into_iter().chain(events).chain([
        ("replay of 5,000 in chunks of 256", replayed),
        ("10 chunks into 110 KB + draws", streamed),
        ("100 chunks into 110 KB, 1 draw", burst),
    ]) {
        println!(
            "{name:34} {:9.2} ms  laid {:5}  counted {:5}  visited {:6}  bytes hashed {:8}  walked {:6}",
            w.ms, w.laid, w.counted, w.visited, w.bytes, w.walked
        );
    }
}

// BUDGET-1, VIEW-4: a probe, in release, of a message of 20,000 rows in the window, more than the
// limit of the rows: ten cycles of a key with its fit and draw.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_an_item_over_the_limit() {
    let (mut app, at) = long_app(10);
    let k = info::key(&app);
    let big = format!(
        "Here:\n\n```rust\n{}```\n\nDone.",
        (0..20_000)
            .map(|i| format!("let v{i} = f({i});\n"))
            .collect::<String>()
    );
    agent_in(&mut app)
        .threads_mut()
        .entry_in_test(&k)
        .push(Item::Agent(big), at.instant);
    agent_in(&mut app)
        .threads_mut()
        .entry_in_test(&k)
        .push(Item::Info("last".into()), at.instant);
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal");
    key(&mut app, KeyCode::Char('x'), at);
    draw(&mut term, &app, at);
    let w = measure(&mut app, |app| {
        for _ in 0..10 {
            key(app, KeyCode::Char('x'), at);
            frame_draw(&mut term, app, at);
        }
    });
    println!(
        "10 keys + draws with an item of 20,000 rows: {:.2} ms, items laid {}",
        w.ms, w.laid
    );
}

// BUDGET-1, ACT-1: a probe, in release, of the draws of a turn that runs with 20,000 items after
// the question of the user: ten draws with no change.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_a_long_turn() {
    let (mut app, at) = chat_app();
    let k = info::key(&app);
    let out = Outgoing {
        question: "next".into(),
        text: "next".into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    };
    transcript::update(
        agent_in(&mut app).threads_mut(),
        transcript::Msg::Send {
            key: k.clone(),
            out,
            known: None,
        },
        at,
    );
    let th = agent_in(&mut app).threads_mut().entry_in_test(&k);
    (0..20_000).for_each(|i| {
        th.push(
            if i % 2 == 0 {
                tools(i, at.instant)
            } else {
                Item::Agent(format!("a{i}"))
            },
            at.instant,
        )
    });
    let mut term = ratatui::Terminal::new(TestBackend::new(160, 48)).expect("a terminal");
    step::update(&mut app, Msg::Tick, at);
    draw(&mut term, &app, at);
    let w = measure(&mut app, |app| {
        (0..10).for_each(|_| draw(&mut term, app, at))
    });
    println!(
        "10 draws of a turn of 20,000 items: {:.2} ms, items walked {}",
        w.ms, w.walked
    );
}
