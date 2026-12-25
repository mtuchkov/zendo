//! The scroll of the view of the chat transcript to the end (PANES-60 to PANES-68).
use super::super::settle::parent::send;
use super::super::{ChatView, Msg, Threads};
use super::Follow;
use crate::core::agent::TranscriptMsg;
use crate::core::agent::transcript_update;
use crate::core::app;
use crate::core::times;
use crate::text::ink::{Ink, Row, piece};
use std::iter;
use std::time::{Duration, Instant};
use zendo_test_support::testing;

const H: usize = 20;

/// A thread with one item, which the view shows, and `n` rows after it, at the time `at`, in a
/// view of `H` rows.
fn fit_at(t: &mut ChatView, th: &mut Threads, n: usize, at: Instant) {
    if th.get("a").is_none() {
        th.entry_in_test("a")
            .push(app::Item::Info("first".into()), at);
    }
    transcript_update(
        th,
        TranscriptMsg::Fit {
            key: "a".into(),
            width: 80,
        },
        times::now(),
    );
    let rows = (0..n)
        .map(|i| Row::of(vec![piece(format!("row {i}"), Ink::default())]))
        .collect();
    send(
        t,
        Msg::After {
            rows,
            names: Vec::new(),
        },
        th,
    );
    send(
        t,
        Msg::Fit {
            key: "a".into(),
            width: 80,
            height: H,
            hold: false,
            now: times::at(at),
        },
        th,
    );
}

/// A timer message at `at`, as the program sends it: the scroll moves, then the fit.
fn tick_at(t: &mut ChatView, th: &mut Threads, n: usize, at: Instant) {
    send(t, Msg::Follow { height: H, now: at }, th);
    fit_at(t, th, n, at);
}

/// The first row of a view at the end.
fn end(t: &ChatView, th: &Threads) -> usize {
    t.rows(th).len() - H
}

/// The first row that the draw shows.
fn start(t: &ChatView, th: &Threads) -> usize {
    t.start_rows(&t.rows(th), H, false)
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

// PANES-60: many rows at once do not move the view in one frame; the view then drives to the end.
#[test]
fn a_long_output_scrolls_to_the_end_over_time() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    let first = end(&t, &th);
    assert_eq!(start(&t, &th), first, "the end");
    fit_at(&mut t, &mut th, 160, t0);
    assert_eq!(start(&t, &th), first, "the first frame keeps the rows");
    let mut last = first;
    for k in 1..=500 {
        tick_at(&mut t, &mut th, 160, t0 + ms(10 * k));
        let now = start(&t, &th);
        assert!(now >= last, "the view goes only toward the end");
        if k < 15 {
            assert_eq!(now, first, "no row in the first 150 ms ({k})");
        }
        last = now;
    }
    assert_eq!(last, end(&t, &th), "the end after five seconds");
    assert!(
        t.follow_at(&t.rows(&th), t0 + ms(5000)).is_none(),
        "the scroll is over"
    );
}

// PANES-60: one new row keeps the frame of the fit, then comes in at the first timer message, as
// a stream shows it; two rows wait for the scroll.
#[test]
fn one_new_row_comes_in_at_the_next_timer() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    let first = end(&t, &th);
    fit_at(&mut t, &mut th, 101, t0 + ms(10));
    assert_eq!(start(&t, &th), first, "the first frame keeps the rows");
    assert_eq!(
        t.follow_at(&t.rows(&th), t0 + ms(10)),
        Some(t0 + ms(10)),
        "the timer is due at once"
    );
    tick_at(&mut t, &mut th, 101, t0 + ms(30));
    assert_eq!(
        start(&t, &th),
        end(&t, &th),
        "the row shows at the first timer message"
    );
    assert!(
        t.follow_at(&t.rows(&th), t0).is_none(),
        "the scroll is over"
    );
    fit_at(&mut t, &mut th, 103, t0 + ms(40));
    tick_at(&mut t, &mut th, 103, t0 + ms(60));
    assert_eq!(
        start(&t, &th),
        end(&t, &th) - 2,
        "two rows wait for the scroll"
    );
}

// PANES-61: a scroll of the user stops the scroll to the end; the end action goes there at once.
#[test]
fn a_scroll_of_the_user_stops_the_scroll_to_the_end() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    let first = end(&t, &th);
    fit_at(&mut t, &mut th, 160, t0);
    (0..=100).for_each(|k| tick_at(&mut t, &mut th, 160, t0 + ms(10 * k)));
    let stopped = start(&t, &th);
    assert!(
        stopped > first && stopped < end(&t, &th),
        "the view is on its way: {stopped}"
    );
    send(&mut t, Msg::Scroll { up: true, n: 3 }, &mut th);
    for k in 1..=300 {
        tick_at(&mut t, &mut th, 160, t0 + ms(1000 + 10 * k));
    }
    assert_eq!(start(&t, &th), stopped - 3, "the view keeps its rows");
    send(&mut t, Msg::ToEnd, &mut th);
    fit_at(&mut t, &mut th, 160, t0 + ms(5000));
    assert_eq!(start(&t, &th), end(&t, &th), "the end at once");
    // The keys of the transcript stop it too.
    fit_at(&mut t, &mut th, 220, t0 + ms(5000));
    (0..=100).for_each(|k| tick_at(&mut t, &mut th, 220, t0 + ms(5000 + 10 * k)));
    send(&mut t, Msg::Focus(true), &mut th);
    let held = start(&t, &th);
    (0..300).for_each(|k| tick_at(&mut t, &mut th, 220, t0 + ms(6010 + 10 * k)));
    assert_eq!(start(&t, &th), held, "the keys stop the scroll");
}

// PANES-65: the scroll asks for a timer at the time of its next row, and none at the end.
#[test]
fn the_scroll_to_the_end_asks_for_a_timer() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    assert!(
        t.follow_at(&t.rows(&th), t0).is_none(),
        "a view at the end waits for no time"
    );
    let rows = (0..160)
        .map(|i| Row::of(vec![piece(format!("row {i}"), Ink::default())]))
        .collect();
    send(
        &mut t,
        Msg::After {
            rows,
            names: Vec::new(),
        },
        &mut th,
    );
    assert_eq!(
        t.follow_at(&t.rows(&th), t0),
        Some(t0),
        "rows came before a fit: a timer now"
    );
    send(
        &mut t,
        Msg::Fit {
            key: "a".into(),
            width: 80,
            height: H,
            hold: false,
            now: times::at(t0),
        },
        &mut th,
    );
    assert_eq!(
        t.follow_at(&t.rows(&th), t0),
        Some(t0),
        "the fit keeps the rows, and the scroll waits for its first timer"
    );
    tick_at(&mut t, &mut th, 160, t0);
    let at = t.follow_at(&t.rows(&th), t0).expect("the next row");
    assert!(
        at > t0 + ms(150) && at <= t0 + ms(201),
        "the first row at 200 ms: {:?}",
        at - t0
    );
}

/// The rows that `f` moves in each 10 ms for `secs` seconds, from a gap of `lag` rows that does not
/// grow.
fn run(f: &mut Follow, mut lag: usize, t0: Instant, secs: u64) -> Vec<usize> {
    (1..=secs * 100)
        .map(|k| {
            let n = f.step((lag, lag), H, t0 + ms(10 * k));
            lag -= n;
            n
        })
        .collect()
}

/// The rows moved in each window of 200 ms.
fn per_window(moved: &[usize]) -> Vec<usize> {
    moved.chunks(20).map(|c| c.iter().sum()).collect()
}

// PANES-62, PANES-63: one row each 200 ms first, at most double the speed each 200 ms, and then
// the speed that closes a long gap in about 1 s.
#[test]
fn the_scroll_to_the_end_starts_slow_and_speeds_up() {
    let t0 = testing::now();
    let mut f = Follow::new();
    f.at = Some(t0);
    let moved = run(&mut f, 100_000, t0, 3);
    assert_eq!(moved[..19].iter().sum::<usize>(), 0, "no row before 200 ms");
    assert_eq!(moved[..21].iter().sum::<usize>(), 1, "one row at 200 ms");
    let w = per_window(&moved);
    for p in w.windows(2) {
        assert!(p[1] <= 2 * p[0] + 2, "the speed at most doubles: {w:?}");
    }
    assert!(w[14] > 10_000 / 5, "no top speed: {w:?}");
}

// PANES-64: on the last screen, a constant deceleration to the last row, never slower than one row
// each 200 ms.
#[test]
fn the_scroll_to_the_end_brakes_on_the_last_screen() {
    let t0 = testing::now();
    let mut f = Follow::new();
    (f.at, f.speed, f.moved) = (Some(t0), H as f64, true);
    let moved = run(&mut f, H, t0, 4);
    let rows: Vec<usize> = moved
        .iter()
        .enumerate()
        .flat_map(|(i, n)| iter::repeat_n(i, *n))
        .collect();
    assert_eq!(rows.len(), H, "it stops on the last row");
    let gaps: Vec<usize> = rows.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(
        gaps.windows(2).all(|p| p[1] + 1 >= p[0]),
        "it slows down: {gaps:?}"
    );
    assert!(
        gaps.iter().all(|g| *g <= 21),
        "never slower than one row each 200 ms: {gaps:?}"
    );
    let end = rows[H - 1];
    assert!(
        (150..=260).contains(&end),
        "a constant deceleration from 20 rows a second stops in about 2 s: {end}"
    );
}

/// The rows `n` after the item, with no fit: an event of the agent that changes no layout.
fn event(t: &mut ChatView, th: &mut Threads, n: usize) {
    let rows = (0..n)
        .map(|i| Row::of(vec![piece(format!("row {i}"), Ink::default())]))
        .collect();
    send(
        t,
        Msg::After {
            rows,
            names: Vec::new(),
        },
        th,
    );
}

// PANES-60, LAYOUT-3 (review R-1): rows that come one by one with no fit between them, and the
// fit after them, keep the rows of the view: the first row of the draw does not depend on the
// times of the fits, and the view never moves back.
#[test]
fn single_rows_between_fits_keep_the_view() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    let first = end(&t, &th);
    for n in 101..=110 {
        send(&mut t, Msg::Keep, &mut th);
        event(&mut t, &mut th, n);
        assert_eq!(start(&t, &th), first, "the draw keeps the rows ({n})");
    }
    fit_at(&mut t, &mut th, 110, t0 + ms(100));
    assert_eq!(start(&t, &th), first, "and so does the fit");
    let mut last = first;
    for k in 1..=300 {
        tick_at(&mut t, &mut th, 110, t0 + ms(100 + 10 * k));
        assert!(start(&t, &th) >= last, "the view never moves back");
        last = start(&t, &th);
    }
    assert_eq!(last, end(&t, &th), "the scroll shows the end");
}

// PANES-66 (review R-3, N-1, N-3, M-4): after a question of the user or an open of the chat pane
// (`ToEnd`), during a replay of the history of the thread, and after fits that showed no
// transcript, the rows that come show the end at once, with no fit or with one between them, and
// no scroll starts.
#[test]
fn a_replay_or_the_end_action_shows_the_end_at_once() {
    for (n, jump) in [
        (0, Msg::ToEnd),
        (1, Msg::Replayed("a".into())),
        (0, Msg::Away),
    ] {
        let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
        fit_at(&mut t, &mut th, 100, t0);
        for (k, rows) in [160, 220, 280].into_iter().enumerate() {
            if k == 0 || n == 1 {
                send(&mut t, jump.clone(), &mut th);
            }
            event(&mut t, &mut th, rows);
            assert_eq!(
                start(&t, &th),
                end(&t, &th),
                "{jump:?}: the draw shows the end ({rows})"
            );
            if n == 1 {
                fit_at(&mut t, &mut th, rows, t0 + ms(10 * k as u64));
                assert_eq!(start(&t, &th), end(&t, &th), "{jump:?}: so does the fit");
            }
        }
        fit_at(&mut t, &mut th, 280, t0 + ms(100));
        assert_eq!(start(&t, &th), end(&t, &th));
        assert!(
            t.follow_at(&t.rows(&th), t0).is_none(),
            "{jump:?}: no scroll"
        );
    }
}

// PANES-66 (review M-2): a replay of another thread does not move the view of this one.
#[test]
fn a_replay_of_another_thread_leaves_the_scroll() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    let first = end(&t, &th);
    send(&mut t, Msg::Replayed("b".into()), &mut th);
    event(&mut t, &mut th, 160);
    assert_eq!(start(&t, &th), first, "the draw keeps the rows");
    fit_at(&mut t, &mut th, 160, t0);
    assert_eq!(start(&t, &th), first, "and so does the fit");
    assert!(
        t.follow_at(&t.rows(&th), t0).is_some(),
        "the scroll to the end runs"
    );
    send(&mut t, Msg::Replayed("b".into()), &mut th);
    fit_at(&mut t, &mut th, 160, t0);
    assert_eq!(
        start(&t, &th),
        first,
        "a replay of another thread during the scroll keeps the rows"
    );
    assert!(
        t.follow_at(&t.rows(&th), t0).is_some(),
        "and the scroll goes on"
    );
}

// PANES-67 (review N-4, M-3): another thread or width ends the scroll to the end of the old one.
#[test]
fn another_thread_ends_the_scroll_to_the_end() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    fit_at(&mut t, &mut th, 160, t0);
    tick_at(&mut t, &mut th, 160, t0);
    send(
        &mut t,
        Msg::Fit {
            key: "a".into(),
            width: 60,
            height: H,
            hold: false,
            now: times::at(t0),
        },
        &mut th,
    );
    assert!(
        t.follow_at(&t.rows(&th), t0).is_none(),
        "another width: no scroll"
    );
    assert_eq!(start(&t, &th), end(&t, &th), "the end at the other width");
}

// PANES-67 (review N-4): another thread ends the scroll to the end of the old one.
#[test]
fn another_thread_ends_the_scroll_to_the_end_of_the_old() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    fit_at(&mut t, &mut th, 160, t0);
    tick_at(&mut t, &mut th, 160, t0);
    th.entry_in_test("b")
        .push(app::Item::Info("other".into()), t0);
    transcript_update(
        &mut th,
        TranscriptMsg::Fit {
            key: "b".into(),
            width: 80,
        },
        times::now(),
    );
    send(
        &mut t,
        Msg::Fit {
            key: "b".into(),
            width: 80,
            height: H,
            hold: false,
            now: times::at(t0),
        },
        &mut th,
    );
    assert!(t.follow_at(&t.rows(&th), t0).is_none(), "no scroll");
    assert_eq!(
        t.start_rows(&t.rows(&th), H, false),
        t.rows(&th).len().saturating_sub(H),
        "the end of the other thread"
    );
}

// PANES-61 (review R-5): a click or a drag in the transcript, and a chat pane that closes, stop
// the scroll to the end too.
#[test]
fn a_click_or_a_closed_pane_stops_the_scroll_to_the_end() {
    for stop in [
        Msg::Click { y: 3, h: H, x: 0 },
        Msg::Drag {
            y: 3,
            h: H,
            x: 2,
            free: false,
        },
        Msg::EdgeScroll(-1),
        Msg::Hide,
    ] {
        let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
        fit_at(&mut t, &mut th, 100, t0);
        fit_at(&mut t, &mut th, 160, t0);
        tick_at(&mut t, &mut th, 160, t0);
        assert!(t.follow_at(&t.rows(&th), t0).is_some(), "the scroll runs");
        tick_at(&mut t, &mut th, 160, t0 + ms(500));
        let name = format!("{stop:?}");
        send(&mut t, stop, &mut th);
        assert!(t.follow_at(&t.rows(&th), t0).is_none(), "{name} stops it");
        let kept = start(&t, &th);
        (1..=200).for_each(|k| tick_at(&mut t, &mut th, 160, t0 + ms(500 + 10 * k)));
        assert_eq!(start(&t, &th), kept, "{name}: the view keeps its rows");
    }
}

// PANES-66 (review P-2, Q-1): a pane that shows no transcript, or a replay of the thread, during
// the scroll ends it: the next fit shows the end.
#[test]
fn a_pane_away_during_the_scroll_shows_the_end_after() {
    for jump in [Msg::Away, Msg::Replayed("a".into())] {
        let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
        fit_at(&mut t, &mut th, 100, t0);
        fit_at(&mut t, &mut th, 160, t0);
        tick_at(&mut t, &mut th, 160, t0);
        let name = format!("{jump:?}");
        send(&mut t, jump, &mut th);
        event(&mut t, &mut th, 220);
        fit_at(&mut t, &mut th, 220, t0 + ms(10_000));
        assert_eq!(start(&t, &th), end(&t, &th), "{name}: the end at once");
        assert!(t.follow_at(&t.rows(&th), t0).is_none(), "{name}: no scroll");
    }
}

// PANES-67 (review P-3): a pane of no rows ends the scroll; its timer stops.
#[test]
fn a_pane_of_no_rows_ends_the_scroll() {
    let (mut t, mut th, t0) = (ChatView::default(), Threads::default(), testing::now());
    fit_at(&mut t, &mut th, 100, t0);
    fit_at(&mut t, &mut th, 160, t0);
    send(&mut t, Msg::Follow { height: 0, now: t0 }, &mut th);
    assert!(t.follow_at(&t.rows(&th), t0).is_none(), "no timer");
}

/// A long paragraph: at 100 columns its guess (64 bytes a row) is more rows than its count.
fn paragraph(i: usize) -> String {
    format!(
        "paragraph {i}: {}",
        "words that wrap over the rows of a wide pane again and again, ".repeat(24)
    )
}

/// A view and its threads with 41 items, fitted, and the cycle of the counts of each step: with
/// `counted` the rows are counted, else the fit guesses them.
fn fitted_copy(counted: bool, t0: Instant) -> (ChatView, Threads, impl Fn(&mut Threads)) {
    use crate::core::agent::TranscriptMsg as T;
    use crate::core::agent::transcript_update as update;
    let (mut t, mut th) = (ChatView::default(), Threads::default());
    th.entry_in_test("a")
        .push(app::Item::Info("first".into()), t0);
    let cycle = move |th: &mut Threads| {
        if !counted {
            update(
                th,
                T::Budget {
                    key: "a".into(),
                    bytes: 0,
                },
                times::now(),
            );
        }
        update(
            th,
            T::Fit {
                key: "a".into(),
                width: 100,
            },
            times::now(),
        );
        if counted {
            update(
                th,
                T::Settle {
                    key: "a".into(),
                    rows: 0..usize::MAX,
                },
                times::now(),
            );
        }
    };
    cycle(&mut th);
    send(
        &mut t,
        Msg::Fit {
            key: "a".into(),
            width: 100,
            height: H,
            hold: false,
            now: times::at(t0),
        },
        &mut th,
    );
    (0..40).for_each(|i| {
        th.entry_in_test("a")
            .push(app::Item::Agent(paragraph(i)), t0)
    });
    cycle(&mut th);
    send(
        &mut t,
        Msg::Fit {
            key: "a".into(),
            width: 100,
            height: H,
            hold: false,
            now: times::at(t0),
        },
        &mut th,
    );
    (t, th, cycle)
}

// PANES-65, LAYOUT-3 (review M-1, P-1): the scroll moves the same in a thread whose items a fit
// counted all and in one where no fit counted any: its speed comes from counted rows near the view
// and from guesses by the texts alone.
#[test]
fn the_scroll_does_not_depend_on_the_counts_of_the_fits() {
    let t0 = testing::now();
    let copy = |counted: bool| fitted_copy(counted, t0);
    let ((mut a, mut ta, ca), (mut b, mut tb, cb)) = (copy(true), copy(false));
    // Ticks of 10 ms, then late ticks of 300 ms: a step then passes more rows than the region of
    // the last step laid (review Q-2).
    let mut late = 0;
    for k in 0..=120 {
        let at = t0
            + if k <= 100 {
                ms(10 * k)
            } else {
                ms(1000 + 300 * (k - 100))
            };
        let before = start(&a, &ta);
        for (t, th, cycle) in [(&mut a, &mut ta, &ca), (&mut b, &mut tb, &cb)] {
            send(t, Msg::Follow { height: H, now: at }, th);
            cycle(th);
            send(
                t,
                Msg::Fit {
                    key: "a".into(),
                    width: 100,
                    height: H,
                    hold: false,
                    now: times::at(at),
                },
                th,
            );
        }
        late = if k > 100 {
            late.max(start(&a, &ta) - before)
        } else {
            late
        };
        let (sa, sb) = (
            a.rows(&ta).text(start(&a, &ta)),
            b.rows(&tb).text(start(&b, &tb)),
        );
        assert_eq!(
            sa.map(|r| r.to_string()),
            sb.map(|r| r.to_string()),
            "the same first row at tick {k}"
        );
    }
    // The test guards the settle of a step only while a late step passes more than a screen
    // (review S-1).
    assert!(late > H, "a late step passes more than a screen: {late}");
    assert_eq!(
        (start(&a, &ta), start(&b, &tb)),
        (end(&a, &ta), end(&b, &tb)),
        "both views reach the end"
    );
}
