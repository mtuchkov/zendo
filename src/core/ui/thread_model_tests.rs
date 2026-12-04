//! The laid rows of a thread in its model, beside the rows of the cache of the view (MODEL-7,
//! VIEW-1, BUDGET-1; plan W5.2): `update` builds the rows of each item with no theme, and in the
//! colors of a theme they are the rows that the view draws today, row by row, with the places of
//! the shell blocks, the steps and the chips, and the same count of rows.
use super::probe::{chat_app, long_app};
use super::tests::{Op, message, op};
use super::*;
use crate::core::app::{At, Rows, Shown, Thread};
use crate::core::transcript::{Msg, update};
use proptest::prelude::*;
use std::ops::Range;

/// The rows `rows` of the items of `th` from its model, in the colors of `t`, with the places
/// that start in them, in rows of the thread: what `Shown::window` copies from the cache.
fn model_window(th: &Thread, rows: Range<usize>, t: &Theme, now: At) -> Rows {
    let laid = th.laid();
    let rows = rows.start.min(laid.rows())..rows.end.min(laid.rows());
    let mut out = Rows::default();
    for i in laid.items_in(rows.clone()) {
        let (first, count) = (laid.first(i), laid.count_at(i));
        let r = laid.rows_of(i).map(|r| r.clone().themed(ran(&th.items[i], now), t)).unwrap_or_default();
        let inside = |r: &usize| rows.contains(&(r + first));
        let (a, b) = (rows.start.max(first) - first, (rows.end - first).min(count + 1));
        out.lines.extend((a.min(count)..b.min(count)).map(|k| r.lines.get(k).cloned().unwrap_or_default()));
        out.lines.extend((b > count).then(Line::default));
        out.blocks.extend(r.blocks.iter().filter(|(a, ..)| inside(a)).map(|(a, z, c)| (a + first, z + first, c.clone())));
        out.steps.extend(r.steps.iter().filter(|(row, _)| inside(row)).map(|(row, u)| (row + first, i, *u)));
        out.chips.extend(r.chips.iter().filter(|(row, ..)| inside(row)).map(|(row, x, w, c)| (row + first, *x, *w, c.clone())));
    }
    out
}

/// The places of `rows` from the row `start`: two windows of the same items compare, also when
/// the counts of the items above them are guesses in one and counted in the other.
fn from_row(mut rows: Rows, start: usize) -> Rows {
    rows.blocks.iter_mut().for_each(|b| (b.0, b.1) = (b.0 - start, b.1 - start));
    rows.steps.iter_mut().for_each(|s| s.0 -= start);
    rows.chips.iter_mut().for_each(|c| c.0 -= start);
    rows
}

fn assert_rows(got: &Rows, want: &Rows, what: &str) {
    assert_eq!(got.lines, want.lines, "the lines, {what}");
    assert_eq!(got.blocks, want.blocks, "the blocks, {what}");
    assert_eq!(got.steps, want.steps, "the steps, {what}");
    assert_eq!(got.chips, want.chips, "the chips, {what}");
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

/// The cache of the view settles the rows that `rows` gives for the count of the rows of its
/// items, until none moves; that count.
fn settle_old(shown: &Shown, after: usize, h: usize, rows: impl Fn(usize) -> Range<usize>) -> usize {
    for _ in 0..crate::core::app::shown::settles(h) {
        if !shown.settle(rows(shown.len() - after)) {
            break;
        }
    }
    shown.len() - after
}

/// After a cycle at the width `w`, the last `h` rows of the items are the same from the model
/// and from the cache of the view; `whole`: so are all rows, and their count.
fn compare(app: &mut App, key: &str, (w, t): (usize, &Theme), now: At, whole: bool, what: &str) {
    const H: usize = 12;
    let pass = crate::core::editor::Pass::Front;
    update(app.agent.threads_mut(), Msg::Fit { key: key.to_string(), width: w });
    let shown = panel_lines(app, pass, t, w, now);
    let after = after_items(app, &app.agent.threads()[key], t, w, now).len();
    let tail = |n: usize| n.saturating_sub(H)..n;
    settle_model(app, key, H, tail);
    let (n_old, th) = (settle_old(&shown, after, H, tail), &app.agent.threads()[key]);
    let n = th.laid().rows();
    assert_eq!(th.laid().work().miscounted, 0, "a count with no layout is the count of the layout, {what}");
    assert_rows(&from_row(model_window(th, tail(n), t, now), tail(n).start), &from_row(shown.window(tail(n_old)), tail(n_old).start), &format!("the end, {what}"));
    if whole {
        settle_model(app, key, H, |_| 0..usize::MAX);
        let (n_old, th) = (settle_old(&shown, after, H, |n| 0..n), &app.agent.threads()[key]);
        assert_eq!(th.laid().rows(), n_old, "the count of the rows, {what}");
        assert_rows(&model_window(th, 0..n_old, t, now), &shown.window(0..n_old), what);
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
    // are, in the colors of the theme, the rows of the cache of the view: after each event the
    // end of the thread, and after some of them all rows with their places and their count.
    #[test]
    fn the_rows_of_the_model_are_the_rows_of_the_view(ops in proptest::collection::vec(op(), 1..40)) {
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

// MODEL-7, VIEW-1, BUDGET-1: `update` lays the window of the chat in the model of the thread with
// its fit, with no draw: after a message, the rows of the screen are in the model, and they are
// the rows that the cache of the view holds for the same fit. A streamed chunk whose event skips
// the fit lays nothing, and the next cycle lays its message once, in a thread of 400 items as in
// one of 2,000 (review W52X-1).
#[test]
fn update_lays_the_window_of_the_chat_in_the_model() {
    let cost = |items: usize| {
        let (mut app, at) = long_app(items - 20);
        let k = crate::core::app::info::key(&app);
        (0..20).for_each(|i| app.agent.threads_mut().entry(&k).push(Item::Agent(format!("A short answer {i}.")), at.instant));
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
        let area = crate::core::ui::layout(&app, crate::core::editor::Pass::Front).pane(Focus::Claude).expect("the chat pane");
        let body = crate::core::ui::chat_places(&app, area).rows.expect("the rows of the chat").body;
        let (w, h) = (usize::from(body.width), usize::from(body.height));
        let (th, t) = (&app.agent.threads()[&k], crate::core::app::info::theme(&app));
        let (laid, old) = (th.laid(), app.agent.view().transcript().rows().clone());
        assert_eq!((laid.width(), laid.len()), (w, items));
        // The rows after the items: of the thread, and what the chat pane adds to them.
        let pass = crate::core::editor::Pass::Front;
        let (live, thread) = (transcript_live(&app, pass, t, w, at), panel_lines(&app, pass, t, w, at));
        let added = live.len() - thread.len();
        let (n, n_old) = (laid.rows(), old.len() - after_items(&app, th, t, w, at).len() - added);
        let window = laid.items_in(n.saturating_sub(h)..n);
        assert!(window.len() > 10 && window.clone().all(|i| laid.rows_of(i).is_some()), "the items of the screen are laid");
        assert_rows(&from_row(model_window(th, n - h..n, t, at), n - h), &from_row(old.window(n_old - h..n_old), n_old - h), "the screen");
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
