//! The laid rows of a thread in its model are what the view draws (MODEL-7, VIEW-1, BUDGET-1):
//! `update` lays the rows of each item with no theme, and in the colors of a theme they are a
//! full render of each item at the width of the pane, row by row, with the places of the shell
//! blocks, the steps and the chips, and the same count of rows. The draw changes nothing.
use super::probe::{chat_app, long_app};
use super::tests::{Op, assert_same, message, op, reference};
use super::*;
use crate::core::app::{At, Rows, Shown, Thread};
use crate::core::transcript::{Msg, update};
use proptest::prelude::*;
use std::ops::Range;

/// The rows `rows` of the items of `th` from its model, in the colors of `t`, with the places
/// that start in them, in rows of the thread.
fn model_window(th: &Thread, rows: Range<usize>, t: &Theme, now: At) -> Rows {
    Shown::new(th.laid(), &th.items, &[], Some(now)).window(rows, |row| row.line(t))
}

/// The rows `rows` of `all`, with the places that start in them.
fn part(all: &Rows, rows: Range<usize>) -> Rows {
    let inside = |r: &usize| rows.contains(r);
    Rows {
        lines: all.lines[rows.clone()].to_vec(),
        blocks: all.blocks.iter().filter(|b| inside(&b.0)).cloned().collect(),
        steps: all.steps.iter().filter(|s| inside(&s.0)).cloned().collect(),
        chips: all.chips.iter().filter(|c| inside(&c.0)).cloned().collect(),
    }
}

/// The places of `rows` from the row `start`: two windows of the same items compare, also when
/// the counts of the items above them are guesses in one and counted in the other.
fn from_row(mut rows: Rows, start: usize) -> Rows {
    rows.blocks.iter_mut().for_each(|b| (b.0, b.1) = (b.0 - start, b.1 - start));
    rows.steps.iter_mut().for_each(|s| s.0 -= start);
    rows.chips.iter_mut().for_each(|c| c.0 -= start);
    rows
}

/// The model settles the rows that `rows` gives for its count of rows, until none moves.
fn settle_model(app: &mut App, key: &str, h: usize, rows: impl Fn(usize) -> Range<usize>) {
    for _ in 0..crate::core::transcript::laid::settles(h) {
        let laid = app.agent.threads()[key].laid();
        let (moves, range) = (laid.moves(), rows(laid.rows()));
        update(app.agent.threads_mut(), Msg::Settle { key: key.to_string(), rows: range });
        if app.agent.threads()[key].laid().moves() == moves {
            break;
        }
    }
}

/// After a cycle at the width `w`, the last `h` rows of the items from the model are the end of a
/// full render of each item; `whole`: so are all rows, and their count.
fn compare(app: &mut App, key: &str, (w, t): (usize, &Theme), now: At, whole: bool, what: &str) {
    const H: usize = 12;
    update(app.agent.threads_mut(), Msg::Fit { key: key.to_string(), width: w });
    let tail = |n: usize| n.saturating_sub(H)..n;
    settle_model(app, key, H, tail);
    let want = reference(app, t, w, now);
    let th = &app.agent.threads()[key];
    let (n, items) = (th.laid().rows(), want.lines.len() - after_items(app, th, t, w, now).len());
    assert_eq!(th.laid().work().miscounted, 0, "a count with no layout is the count of the layout, {what}");
    assert_same(&from_row(model_window(th, tail(n), t, now), tail(n).start), &from_row(part(&want, tail(items)), tail(items).start), &format!("the end, {what}"));
    if whole {
        settle_model(app, key, H, |_| 0..usize::MAX);
        let th = &app.agent.threads()[key];
        assert_eq!(th.laid().rows(), items, "the count of the rows, {what}");
        assert_same(&model_window(th, 0..items, t, now), &part(&want, 0..items), what);
    }
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 48,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // MODEL-7, VIEW-1, BUDGET-1: for any events of the agent and of the user (streamed text, tool
    // calls, questions, a replay, a resumed session that goes before the first item, folds of
    // steps), at each width and theme, the rows that `update` laid in the model of the thread
    // are, in the colors of the theme, a full render of each item at the width: after each event
    // the end of the thread, and after some of them all rows with their places and their count.
    #[test]
    fn the_rows_of_the_model_are_a_render_of_each_item(ops in proptest::collection::vec(op(), 1..40)) {
        let (mut app, mut now) = chat_app();
        let k = crate::core::app::info::key(&app);
        let (themes, mut shown) = (crate::core::ui::theme::THEMES, (70, 0));
        for (n, op) in ops.iter().enumerate() {
            let len = app.agent.threads().get(&k).map_or(0, |t| t.items.len());
            if let Some(msg) = message(op, &k, now, len) {
                update(app.agent.threads_mut(), msg);
            }
            match *op {
                Op::Later => now = At { instant: now.instant + std::time::Duration::from_millis(1700), ..now },
                Op::Check(w, t) => shown = (w, t),
                _ => {}
            }
            if app.agent.threads().get(&k).is_none_or(|th| th.items.is_empty() && th.busy.is_none()) {
                continue;
            }
            compare(&mut app, &k, (shown.0, &themes[shown.1]), now, n % 3 == 2, &format!("after {n} of {ops:?}"));
        }
    }
}

/// The width and the rows of the transcript in the chat pane.
fn body(app: &App) -> (usize, usize) {
    let area = crate::core::ui::layout(app, crate::core::editor::Pass::Front).pane(Focus::Claude).expect("the chat pane");
    let body = crate::core::ui::chat_places(app, area).rows.expect("the rows of the chat").body;
    (usize::from(body.width), usize::from(body.height))
}

// MODEL-7, VIEW-1, BUDGET-1: `update` lays the window of the chat in the model of the thread with
// its fit, with no draw: after a message, the rows of the screen are in the model, and they are
// the end of a full render. A streamed chunk lays nothing, and the next cycle lays its message
// once, in a thread of 400 items as in one of 2,000 (review W52X-1).
#[test]
fn update_lays_the_window_of_the_chat_in_the_model() {
    let cost = |items: usize| {
        let (mut app, at) = long_app(items - 20);
        let k = crate::core::app::info::key(&app);
        (0..20).for_each(|i| app.agent.threads_mut().entry(&k).push(Item::Agent(format!("A short answer {i}.")), at.instant));
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
        let ((w, h), t) = (body(&app), *crate::core::app::info::theme(&app));
        let th = &app.agent.threads()[&k];
        let laid = th.laid();
        assert_eq!((laid.width(), laid.len()), (w, items));
        let n = laid.rows();
        let window = laid.items_in(n.saturating_sub(h)..n);
        assert!(window.len() > 10 && window.clone().all(|i| laid.rows_of(i).is_some()), "the items of the screen are laid");
        let want = reference(&app, &t, w, at);
        let end = want.lines.len() - after_items(&app, th, &t, w, at).len();
        assert_same(&from_row(model_window(th, n - h..n, &t, at), n - h), &from_row(part(&want, end - h..end), end - h), "the screen");
        let before = laid.work();
        let chunk = crate::core::agent::Msg::Transcript(Msg::Text { key: k.clone(), text: " and more".into(), now: at.instant });
        crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, chunk));
        let chunk = app.agent.threads()[&k].laid().work();
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
        let cycle = app.agent.threads()[&k].laid().work();
        ((chunk.laid - before.laid, chunk.counted - before.counted, chunk.visited - before.visited), cycle.laid - chunk.laid)
    };
    let (short, long) = (cost(400), cost(2000));
    assert_eq!(short, long, "the work of a chunk does not grow with the thread");
    assert_eq!(short.0, (0, 0, 1), "a chunk lays nothing");
    assert!((1..=20).contains(&short.1), "the cycle after it lays its message and the part of its budget: {}", short.1);
}

// MODEL-7, VIEW-4, BUDGET-1 (review W52X-9): an event of the agent that leaves the layout as it was
// skips the fit and lays nothing; the message of the frame before the draw is the cycle of the
// thread that shows: after a streamed chunk, a tool call and its result, with no tick and no key,
// the items of the window are laid, and their rows are the rows of a full render of each item at
// the width of the pane.
#[test]
fn the_frame_after_an_event_lays_the_window_of_the_thread() {
    let (mut app, at) = long_app(300);
    let k = crate::core::app::info::key(&app);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let ((w, h), t) = (body(&app), *crate::core::app::info::theme(&app));
    let tool = |state| crate::agent::Event::Tool { key: k.clone(), id: "x".into(), title: "Read a.md".into(), kind: "read".into(), state, info: Default::default() };
    let events = [crate::agent::Event::Text { key: k.clone(), text: " and **more** text at the end".into() }, tool(crate::agent::ToolState::Running), tool(crate::agent::ToolState::Done), crate::agent::Event::Text { key: k.clone(), text: "A new message.".into() }];
    for (n, event) in events.into_iter().enumerate() {
        let before = app.agent.threads()[&k].laid().work();
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(event), at);
        assert_eq!(app.agent.threads()[&k].laid().work().laid, before.laid, "event {n} lays nothing");
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
        let th = &app.agent.threads()[&k];
        let laid = th.laid();
        let n_rows = laid.rows();
        let window = laid.items_in(n_rows.saturating_sub(h)..n_rows);
        assert!(window.clone().all(|i| laid.rows_of(i).is_some() && laid.sure(i)), "the items of the window are laid after event {n}");
        let whole = reference(&app, &t, w, at);
        let items = whole.lines.len() - after_items(&app, th, &t, w, at).len();
        assert_eq!(model_window(th, n_rows - h..n_rows, &t, at).lines, whole.lines[items - h..items], "the rows of the window after event {n}");
    }
}

/// What a draw could change of the model of the chat: the laid rows of the thread, the cursor,
/// the selection and the rows that it reads.
fn chat_state(app: &App) -> String {
    let k = crate::core::app::info::key(app);
    let (view, th) = (app.agent.view(), &app.agent.threads()[&k]);
    let rows = view.rows(app.agent.threads());
    format!("{:?} {:?} {:?} {:?} {}", th.laid(), view.transcript().cursor(), view.transcript().selection(), rows.texts(), view.transcript().on())
}

// VIEW-1, MODEL-7: a draw of the chat pane with a transcript that has the keys, a selection and
// frozen rows with new rows below them, and with a view away from the end, leaves the model as it
// was: the laid rows, the cursor, the selection and the rows that the cursor reads.
#[test]
fn a_draw_leaves_the_model_of_the_chat_as_it_was() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let (mut app, at) = long_app(200);
    let k = crate::core::app::info::key(&app);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let key = |app: &mut App, code, mods| drop(crate::core::app::step::update(app, crate::core::app::Msg::Key(KeyEvent::new(code, mods)), at));
    key(&mut app, KeyCode::Tab, KeyModifiers::NONE);
    (0..30).for_each(|_| key(&mut app, KeyCode::Up, KeyModifiers::NONE));
    (0..4).for_each(|_| key(&mut app, KeyCode::Down, KeyModifiers::SHIFT));
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(crate::agent::Event::Text { key: k.clone(), text: "\n\nnew rows below".into() }), at);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    for round in 0..3 {
        let before = chat_state(&app);
        super::probe::draw(&mut term, &app, At { instant: at.instant + std::time::Duration::from_secs(round), ..at });
        assert_eq!(chat_state(&app), before, "draw {round} with the keys in the transcript");
    }
    assert!(app.agent.view().transcript().selection().is_some(), "a selection");
    (0..2).for_each(|_| key(&mut app, KeyCode::Esc, KeyModifiers::NONE));
    let scroll = crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up: true, n: 300 });
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, scroll));
    let before = chat_state(&app);
    super::probe::draw(&mut term, &app, at);
    assert_eq!(chat_state(&app), before, "a draw of a view away from the end with no fit before it");
}
