//! A probe of the work of the chat pane with a long transcript: 5,000 items, about 5 MB (BUDGET-1,
//! VIEW-4, VIEW-6). The timing test is ignored; run it in release:
//! `cargo test --release --lib thread_probe -- --ignored --nocapture`.
use crate::core::app::{App, At, Item, Msg, ToolUse};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Instant;

/// A message of the agent of about 1.9 KB: a heading, a paragraph, a list, a code fence, a table.
pub(super) fn agent_text(i: usize) -> String {
    let words = "The parser keeps each block of the text with its rows, so a change renders only its block. ";
    let mut s = format!("## Part {i}\n\n{}\n\n", words.repeat(5));
    s.push_str(&(1..=6).map(|k| format!("- item {k} of part {i}: {}\n", &words[..60])).collect::<String>());
    s.push_str("\n```rust\n");
    s.push_str(&(0..12).map(|k| format!("let value_{k} = compute({i}, {k}) + offset; // step {k}\n")).collect::<String>());
    s.push_str("```\n\n| name | rows | bytes |\n| ---- | ---- | ----- |\n");
    s.push_str(&(0..6).map(|k| format!("| block {k} | {} | {} |\n", k * 3 + i % 7, k * 512)).collect::<String>());
    s.push_str(&format!("\n{}\n", &words[..80]));
    s
}

/// A question of the user of about 300 bytes.
pub(super) fn user_text(i: usize) -> String {
    format!("Question {i}: why does the transcript draw all of its rows on each key? {}", "Look at the view and the cache of the rows. ".repeat(5))
}

/// A run of three tool calls.
pub(super) fn tools(i: usize, now: Instant) -> Item {
    let tool = |k: usize, kind: &str| ToolUse {
        id: format!("t{i}-{k}"),
        title: format!("Read src/core/part_{i}_{k}.rs"),
        kind: kind.into(),
        state: crate::agent::ToolState::Done,
        info: crate::agent::ToolInfo { place: Some(format!("src/core/part_{i}_{k}.rs")), input: Some("cargo test".into()), output: vec!["ok".into(); 4], ..Default::default() },
        ..Default::default()
    };
    Item::Tools { uses: vec![tool(0, "read"), tool(1, "search"), tool(2, "execute")], started: now, took: Some(std::time::Duration::from_secs(3)) }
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
    let mut app = crate::core::app::new::tests::app();
    let at = crate::runtime::clock::now();
    crate::core::app::step::update(&mut app, Msg::Resize { width: 160, height: 48 }, at);
    crate::core::app::step::run(&mut app, crate::core::app::chat::toggle_chat);
    app.focus = crate::core::app::Focus::Claude;
    (app, at)
}

/// The same with a thread of `n` items, the last a message of the agent, and a question of the
/// agent before it.
pub(super) fn long_app(n: usize) -> (App, At) {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry(&key);
    (0..n.saturating_sub(2)).for_each(|i| th.push(item(i, at.instant), at.instant));
    let q = crate::agent::Question { field: "f".into(), text: "Which one?".into(), choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())], many: false, other: None };
    th.push(Item::Question(Box::new(crate::core::app::Ask::new(1, vec![q]))), at.instant);
    th.push(Item::Agent(agent_text(n)), at.instant);
    (app, at)
}

/// The work of one action: its time, the items that the cache of the view made new, of them the
/// items whose rows it styled, the rows that windows copied, the bytes that the cache hashed, and
/// the items that the model walked.
#[derive(Debug)]
pub(super) struct Work {
    pub ms: f64,
    pub items: usize,
    pub styled: usize,
    pub copied: usize,
    pub bytes: usize,
    pub walked: usize,
}

pub(super) fn measure(f: impl FnOnce()) -> Work {
    use crate::core::app::shown::{items_made, rows_copied};
    let (items, styled, copied, bytes) = (super::thread_rows::items_made(), items_made(), rows_copied(), crate::core::ui::bytes_hashed());
    let walked = crate::core::shared::items::items_walked();
    let t0 = Instant::now();
    f();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    Work { ms, items: super::thread_rows::items_made() - items, styled: items_made() - styled, copied: rows_copied() - copied, bytes: crate::core::ui::bytes_hashed() - bytes, walked: crate::core::shared::items::items_walked() - walked }
}

pub(super) fn draw(term: &mut ratatui::Terminal<ratatui::backend::TestBackend>, app: &App, at: At) {
    term.draw(|f| drop(crate::core::ui::draw(f, app, at, crate::core::editor::Pass::Screen))).expect("a draw");
}

fn key(app: &mut App, code: KeyCode, at: At) {
    crate::core::app::step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), at);
}

/// The rows that the items of the thread of the last fit hold, their bytes, and the rows that the
/// items of all threads and widths hold.
fn held(app: &App) -> (usize, usize, usize) {
    let (rows, bytes) = app.agent.view().transcript().rows().held();
    (rows, bytes, crate::core::app::shown_held::rows_held().0)
}

/// Ten streamed chunks into a last message of the agent of about 110 KB, each with its draw.
fn stream_into_a_long_message() -> Work {
    let (mut app, at) = long_app(100);
    let k = crate::core::app::info::key(&app);
    let big: String = (0..60).map(agent_text).collect::<Vec<_>>().join("\n");
    app.agent.threads_mut().entry(&k).push(Item::Agent(big), at.instant);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    draw(&mut term, &app, at);
    measure(|| {
        for c in 0..10 {
            crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Text { key: k.clone(), text: format!(" more words {c}") }), at);
            draw(&mut term, &app, at);
        }
    })
}

/// The replay of `n` items at the open of a chat, with a draw after each batch of 256 messages:
/// the work of all of it, and the longest batch with its draw in milliseconds.
fn replay(n: usize) -> (Work, f64) {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let (mut worst, mut batch) = (0f64, Instant::now());
    let all = measure(|| {
        for i in 0..n {
            let (user, text) = if i % 2 == 0 { (true, user_text(i)) } else { (false, agent_text(i)) };
            crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Replay { key: key.clone(), user, text }), at);
            if i % 256 == 255 || i + 1 == n {
                draw(&mut term, &app, at);
                worst = worst.max(batch.elapsed().as_secs_f64() * 1000.0);
                batch = Instant::now();
            }
        }
    });
    (all, worst)
}

/// Keys in the chat input, each with its fit and draw, until the rows of all items are counted, at
/// most `most`: the number of the cycles, the longest in milliseconds, and the guesses that stay.
fn count_all(app: &mut App, term: &mut ratatui::Terminal<ratatui::backend::TestBackend>, at: At, most: usize) -> (usize, f64, usize) {
    let (mut cycles, mut worst) = (0, 0f64);
    key(app, KeyCode::Char('x'), at);
    while cycles < most && app.agent.view().transcript().rows().guesses() > 0 {
        let w = measure(|| {
            key(app, KeyCode::Char('x'), at);
            draw(term, app, at);
        });
        (cycles, worst) = (cycles + 1, worst.max(w.ms));
    }
    (cycles, worst, app.agent.view().transcript().rows().guesses())
}

/// An event of the agent in the thread `k`, with its draw.
fn event(app: &mut App, term: &mut ratatui::Terminal<ratatui::backend::TestBackend>, e: crate::agent::Event, at: At) -> Work {
    measure(|| {
        crate::core::app::step::update(app, Msg::Agent(e), at);
        draw(term, app, at);
    })
}

/// The events of a turn and of a resume on the long transcript of `app`, each with its draw: a tool
/// call, its result, the end of the turn, and a resumed session.
fn agent_events(app: &mut App, term: &mut ratatui::Terminal<ratatui::backend::TestBackend>, at: At) -> Vec<(&'static str, Work)> {
    use crate::agent::{Event, ToolInfo, ToolState};
    let key = crate::core::app::info::key(app);
    let tool = |state: ToolState, title: &str| Event::Tool { key: key.clone(), id: "probe-1".into(), title: title.into(), kind: "execute".into(), state, info: ToolInfo::default() };
    let call = event(app, term, tool(ToolState::Running, "Run cargo test"), at);
    let result = event(app, term, tool(ToolState::Done, ""), at);
    let end = event(app, term, Event::TurnEnd { key: key.clone(), stop: "end_turn".into() }, at);
    let resumed = event(app, term, Event::Session { key: key.clone(), id: "earlier".into(), resumed: true }, at);
    vec![("tool call + draw", call), ("tool result + draw", result), ("end of a turn + draw", end), ("resumed session + draw", resumed)]
}

// BUDGET-1, VIEW-4, VIEW-6: the probe of W4.0, in release. It prints the work of a streamed chunk
// with its draw, of a key in the chat input with its fit and draw, of a page up in the transcript,
// and of the open of a chat with a replay of 5,000 items.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_a_long_transcript() {
    // The first draw of a process loads the themes and the grammars: not the cost of a thread.
    let (warm, warm_at) = long_app(4);
    draw(&mut ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal"), &warm, warm_at);
    let (mut app, at) = long_app(5000);
    let k = crate::core::app::info::key(&app);
    let bytes: usize = app.agent.threads().get(&k).map_or(0, |t| t.items.iter().map(|i| if let Item::Agent(s) | Item::User(s) = i { s.len() } else { 300 }).sum());
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let first = measure(|| draw(&mut term, &app, at));
    let second = measure(|| draw(&mut term, &app, at));
    let chunk = measure(|| {
        crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Text { key: k.clone(), text: " more words".into() }), at);
        draw(&mut term, &app, at);
    });
    let typed = measure(|| {
        key(&mut app, KeyCode::Char('x'), at);
        draw(&mut term, &app, at);
    });
    let page = measure(|| {
        key(&mut app, KeyCode::PageUp, at);
        draw(&mut term, &app, at);
    });
    let held_now = held(&app);
    let mut narrow_term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(220, 48)).expect("a terminal");
    let narrow = measure(|| {
        crate::core::app::step::update(&mut app, Msg::Resize { width: 220, height: 48 }, at);
        draw(&mut narrow_term, &app, at);
    });
    let narrow_key = measure(|| {
        key(&mut app, KeyCode::Char('x'), at);
        draw(&mut narrow_term, &app, at);
    });
    let back = measure(|| {
        crate::core::app::step::update(&mut app, Msg::Resize { width: 160, height: 48 }, at);
        draw(&mut term, &app, at);
    });
    let back_key = measure(|| {
        key(&mut app, KeyCode::Char('x'), at);
        draw(&mut term, &app, at);
    });
    let held_back = held(&app);
    let events = agent_events(&mut app, &mut term, at);
    let t = *crate::core::app::info::theme(&app);
    let mut rows = 0;
    super::panel_lines(&app, crate::core::editor::Pass::Front, &t, 150, at);
    let walk = measure(|| rows = super::panel_lines(&app, crate::core::editor::Pass::Front, &t, 150, at).len());
    let (replayed, replay_worst) = replay(5000);
    let counting = count_all(&mut app, &mut term, at, 2000);
    println!("keys until all rows are counted: {} cycles, the longest {:.2} ms, {} guesses stay; the longest batch of the replay with its draw: {replay_worst:.2} ms", counting.0, counting.1, counting.2);
    let streamed = stream_into_a_long_message();
    println!("rows at 150 columns: {rows}");
    println!("transcript: {} items, {} KB", app.agent.threads().get(&k).map_or(0, |t| t.items.len()), bytes / 1024);
    let (a, b) = (held_now, held_back);
    println!("rows held by the drawn thread: {} rows, {} KB ({} rows by all); after a width that comes back: {} rows, {} KB ({} rows by all)", a.0, a.1 / 1024, a.2, b.0, b.1 / 1024, b.2);
    let steps = [("first draw", first), ("second draw", second), ("streamed chunk + draw", chunk), ("key + fit + draw", typed), ("page up + draw", page), ("new width + fit + draw", narrow), ("key after the new width", narrow_key), ("width back + fit + draw", back), ("key after the width back", back_key)];
    for (name, w) in steps.into_iter().chain(events).chain([("rows of the thread alone", walk), ("replay of 5,000 in chunks of 256", replayed), ("10 chunks into 110 KB + draws", streamed)]) {
        println!("{name:34} {:9.2} ms  items made {:5}  styled {:5}  rows copied {:6}  bytes hashed {:8}  walked {:6}", w.ms, w.items, w.styled, w.copied, w.bytes, w.walked);
    }
}

// BUDGET-1, VIEW-4: a probe, in release, of a message of 20,000 rows in the window, more than the
// limit of the rows: ten cycles of a key with its fit and draw.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_an_item_over_the_limit() {
    let (mut app, at) = long_app(10);
    let k = crate::core::app::info::key(&app);
    let big = format!("Here:\n\n```rust\n{}```\n\nDone.", (0..20_000).map(|i| format!("let v{i} = f({i});\n")).collect::<String>());
    app.agent.threads_mut().entry(&k).push(Item::Agent(big), at.instant);
    app.agent.threads_mut().entry(&k).push(Item::Info("last".into()), at.instant);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    key(&mut app, KeyCode::Char('x'), at);
    draw(&mut term, &app, at);
    let w = measure(|| {
        for _ in 0..10 {
            key(&mut app, KeyCode::Char('x'), at);
            draw(&mut term, &app, at);
        }
    });
    println!("10 keys + draws with an item of 20,000 rows: {:.2} ms, items styled {}", w.ms, w.styled);
}

// BUDGET-1, ACT-1: a probe, in release, of the draws of a turn that runs with 20,000 items after
// the question of the user: ten draws with no change.
#[test]
#[ignore = "a timing probe: run it in release"]
fn thread_probe_of_a_long_turn() {
    let (mut app, at) = chat_app();
    let k = crate::core::app::info::key(&app);
    let out = crate::core::app::Outgoing { question: "next".into(), text: "next".into(), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false };
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Send { key: k.clone(), out, known: None, now: at.instant });
    let th = app.agent.threads_mut().entry(&k);
    (0..20_000).for_each(|i| th.push(if i % 2 == 0 { tools(i, at.instant) } else { Item::Agent(format!("a{i}")) }, at.instant));
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    draw(&mut term, &app, at);
    let w = measure(|| (0..10).for_each(|_| draw(&mut term, &app, at)));
    println!("10 draws of a turn of 20,000 items: {:.2} ms, items walked {}", w.ms, w.walked);
}
