//! The counts of the rows of a long chat thread arrive in parts (BUDGET-1, VIEW-4, VIEW-6, MODEL-7,
//! plan W4.5): no cycle counts or lays the whole thread, the screen stays on its text while the
//! counts arrive, and the rows are those of a render of each item once they are counted.
use super::probe::{agent_text, chat_app, draw, long_app, user_text};
use super::tests::{press, reference};
use super::{App, Focus, Item, panel_tail, thread_after, transcript_after};
use crate::core::agent::conversation::transcript::Msg as TranscriptMsg;
use crate::core::agent::conversation::transcript::laid::COUNT_BYTES;
use crate::core::agent::support;
use crate::core::app::new::tests as app_tests;
use crate::core::app::new::tests::{agent_in, state_in};
use crate::core::app::query;
use crate::core::app::{At, Msg, events, info, modes, selection, step, wake};
use crate::core::screen::look;
use crate::core::shared::agent as crate_agent;
use crate::core::shared::agent::session_key;
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::ui::transcript_holds;
use crate::core::{agent as core_agent, ui};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::decor::Decor;
use crate::text::rejoin::{self, Cont, Part};
use std::time::Duration;
use zendo_test_support::testing::screen::{TestTerminal, test_terminal};

fn term() -> TestTerminal {
    test_terminal(160, 48)
}

/// The width and the rows of the transcript in the chat pane.
fn body(app: &App) -> (usize, usize) {
    let area = ui::layout(app, read_place::Pass::Front)
        .pane(Focus::Claude)
        .expect("the chat pane");
    let body = ui::chat_places(app, area)
        .rows
        .expect("the rows of the chat")
        .body;
    (usize::from(body.width), usize::from(body.height))
}

/// The rows of the transcript that a draw shows now, as text, the first of them, and the number
/// of the rows that wait below them.
fn drawn(app: &App, at: At) -> (Vec<String>, usize, usize) {
    let ((w, h), t, key) = (body(app), info::theme(app), info::key(app));
    let hold = transcript_holds(app);
    let (rows, new) = support::chat_view(query::agent(app)).drawn(
        (&key, w),
        hold,
        query::agent(app).threads(),
        at,
    );
    let start = support::chat_view(query::agent(app))
        .start_rows(&rows, h, hold)
        .min(rows.len());
    (
        rows.window(start..start + h, |row| row.line(t))
            .lines
            .iter()
            .map(|l| l.to_string())
            .collect(),
        start,
        new,
    )
}

/// The rows of the transcript that a draw shows now, as text, and the first of them.
fn screen(app: &App, at: At) -> (Vec<String>, usize) {
    let (rows, start, _) = drawn(app, at);
    (rows, start)
}

/// The rows of a render of each item of the thread, then the rows after them, as text.
fn whole(app: &App, at: At) -> Vec<String> {
    let (t, w) = (info::theme(app), body(app).0);
    // The rows that the chat pane adds after the rows of the thread: the state of the agent.
    let pass = read_place::Pass::Front;
    let added =
        transcript_after(app, pass, t, w, at).split_off(thread_after(app, pass, t, w, at).len());
    reference(app, t, w, at)
        .lines
        .iter()
        .chain(&added)
        .map(|l| l.to_string())
        .collect()
}

/// The items whose count of rows is a guess in the rows of the transcript of the last fit.
fn guesses(app: &App) -> usize {
    support::chat_view(query::agent(app))
        .rows(query::agent(app).threads())
        .guesses()
}

/// The rows of the transcript of the last fit.
/// No step is under the cursor of the transcript: no row of a run of the thread of the chat is
/// there, which `o` would open (INTER-2).
fn off_step(app: &App) -> bool {
    let (key, g) = (info::key(app), query::agent(app));
    let row = g.transcript_cursor().0;
    let rows = support::chat_view(g).rows(g.threads());
    rows.step_at(row)
        .is_none_or(|(item, _)| g.threads().run_steps(&key, item).is_none())
}

fn rows_len(app: &App) -> usize {
    support::chat_view(query::agent(app))
        .rows(query::agent(app).threads())
        .len()
}

/// The message of the frame that the loop sends before a draw after messages.
fn frame(app: &mut App, at: At) {
    step::update(app, Msg::Frame, at);
}

/// A cycle with no input: a timer message with its fit.
fn tick(app: &mut App, at: At) {
    step::update(app, Msg::Tick, at);
}

/// The timers of the model run, as the program runs them, until the scroll of the transcript to
/// the end is over (PANES-60, PANES-65); the time of the last.
fn follow_out(app: &mut App, mut at: At) -> At {
    for _ in 0..2000 {
        let Some(due) = wake::timers(app)
            .into_iter()
            .find(|(name, _)| *name == "follow")
            .and_then(|(_, due)| due)
        else {
            return at;
        };
        at = times::at(due.max(at.instant + Duration::from_millis(20)));
        tick(app, at);
    }
    panic!("the scroll to the end does not end");
}

/// An action of the transcript, with its fit.
fn act(app: &mut App, act: &'static str, at: At) {
    let msg = core_agent::Msg::view_key(act, 20, at.instant);
    step::run(app, |a, c| events::agent_msg(a, c, msg));
    tick(app, at);
}

/// The work of the model of the thread of the chat: the items that it laid and counted.
fn done(app: &App) -> usize {
    query::agent(app)
        .threads()
        .get(&info::key(app))
        .map_or(0, |t| t.laid().work().laid + t.laid().work().counted)
}

/// The items that the model of the thread of the chat laid and counted during `f`.
fn work(app: &mut App, f: impl FnOnce(&mut App)) -> usize {
    let before = done(app);
    f(app);
    done(app) - before
}

/// The bytes of the items that a cycle of the thread of the chat counts.
fn budget(app: &mut App, bytes: usize) {
    let key = info::key(app);
    support::transcript(
        agent_in(app),
        TranscriptMsg::Budget { key, bytes },
        times::now(),
    );
}

/// The items that a cycle lays or counts at most, whatever the length of the thread: the items of
/// the window and of its margin, and of the budget of the fit.
const CYCLE: usize = 90;

// TRANS-9, BUDGET-1, VIEW-4, VIEW-6: the first cycle of a long thread, the first visit of a width, a width
// that comes back and the key after each lay and count a bounded number of items, the same for a
// thread of 600 items and of 3,000.
#[test]
fn the_first_draw_and_a_new_width_cost_a_bounded_part_of_the_thread() {
    for n in [600, 3000] {
        let (mut app, at) = long_app(n);
        let (mut wide, mut other) = (term(), test_terminal(220, 48));
        let mut cycle = |app: &mut App, what: &str, msg: Msg, wide_now: bool| {
            let items = work(app, |app| {
                step::update(app, msg, at);
                draw(if wide_now { &mut other } else { &mut wide }, app, at);
            });
            assert!(
                (1..=CYCLE).contains(&items),
                "{what} of {n} items lays and counts {items} items"
            );
        };
        let key = || Msg::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        cycle(&mut app, "the first cycle", key(), false);
        cycle(
            &mut app,
            "a new width",
            Msg::Resize {
                width: 220,
                height: 48,
            },
            true,
        );
        cycle(&mut app, "the key after it", key(), true);
        cycle(
            &mut app,
            "the width that comes back",
            Msg::Resize {
                width: 160,
                height: 48,
            },
            false,
        );
        cycle(&mut app, "the key after it", key(), false);
        assert!(
            guesses(&app) > n / 2,
            "most counts are guesses still: {}",
            guesses(&app)
        );
    }
}

// TRANS-9, BUDGET-1, MODEL-7 (plan W4.5, review W52X-9): the open of a chat with a replay of 1,500
// messages: each event lays nothing, each frame and its draw lay and count a bounded number of
// items, the items of its window, also late in the replay; and the chunks of one message join one
// item.
#[test]
fn a_frame_during_a_replay_costs_a_bounded_part() {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let mut term = term();
    let replay = |app: &mut App, user: bool, text: String| {
        step::update(
            app,
            Msg::agent(crate_agent::Event::Replay {
                key: key.clone(),
                user,
                text,
            }),
            at,
        )
    };
    for batch in 0..6 {
        let items = work(&mut app, |app| {
            for i in (0..250).map(|i| batch * 250 + i) {
                replay(
                    app,
                    i % 2 == 0,
                    if i % 2 == 0 {
                        user_text(i)
                    } else {
                        agent_text(i)
                    },
                );
                if i % 2 == 1 {
                    replay(app, false, " and a second chunk".into());
                }
            }
        });
        assert_eq!(items, 0, "the events of batch {batch} lay nothing");
        let items = work(&mut app, |app| {
            frame(app, at);
            draw(&mut term, app, at);
        });
        assert!(
            (1..=CYCLE).contains(&items),
            "the frame after batch {batch} lays and counts {items} items"
        );
    }
    assert_eq!(
        query::agent(&app)
            .threads()
            .get(&key)
            .map_or(0, |t| t.items.len()),
        1500,
        "the chunks of a message join its item"
    );
}

// VIEW-4, VIEW-6: once the counts of all items arrived, the rows are the rows of a render of each
// item, with no row padded or cut, and the screen is the end of them.
#[test]
fn the_rows_are_those_of_the_whole_render_once_they_are_counted() {
    let (mut app, at) = long_app(300);
    let mut cycles = 0;
    press(&mut app, KeyCode::Char('x'), at);
    assert!(
        guesses(&app) > 150,
        "a part of the counts at first: {} guesses",
        guesses(&app)
    );
    while guesses(&app) > 0 {
        tick(&mut app, at);
        cycles += 1;
        assert!(
            cycles < 400,
            "the counts arrive: {} guesses left",
            guesses(&app)
        );
    }
    let (want, rows, t) = (
        whole(&app, at),
        support::chat_view(query::agent(&app)).rows(query::agent(&app).threads()),
        info::theme(&app),
    );
    let got: Vec<String> = rows
        .window(0..rows.len(), |row| row.line(t))
        .lines
        .iter()
        .map(|l| l.to_string())
        .collect();
    assert_eq!(got.len(), want.len(), "the count of the rows");
    assert_eq!(got, want, "the rows of all items");
    let (shown, start) = screen(&app, at);
    assert_eq!(shown, want[start..], "the screen is the end of the rows");
}

// PANES-68, VIEW-4, BUDGET-1: a view at the end of the thread stays at the end while the counts of
// the items above it arrive: each cycle shows the same rows, the end of the whole render.
#[test]
fn the_end_stays_while_the_counts_arrive() {
    let (mut app, at) = long_app(300);
    press(&mut app, KeyCode::Char('x'), at);
    let (first, _) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(
        first,
        want[want.len() - first.len()..],
        "the first screen is the end of the whole render"
    );
    let mut moved = 0;
    while guesses(&app) > 0 {
        let before = screen(&app, at).1;
        tick(&mut app, at);
        let (shown, start) = screen(&app, at);
        assert_eq!(
            shown,
            first,
            "the screen stays while {} counts are guesses",
            guesses(&app)
        );
        moved += usize::from(start != before);
    }
    assert!(
        moved > 5,
        "the counts moved the number of the first row: {moved} times"
    );
}

/// The rows of `old` that `new` shows again after a scroll up: `new` from row `k` is the start of
/// `old`.
fn scrolled(old: &[String], new: &[String]) -> Option<usize> {
    (1..new.len()).find(|&k| new[k..] == old[..old.len() - k])
}

// PANES-58, VIEW-4, BUDGET-1: a view away from the end keeps its first row while the counts of the
// items above and below it arrive, also when it scrolled past the items that are counted; each page
// up shows the rows above the ones before it; and the screen is a part of the whole render.
#[test]
fn a_scrolled_view_keeps_its_rows_while_the_counts_arrive() {
    let (mut app, at) = long_app(300);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    let mut shown = screen(&app, at).0;
    for page in 0..12 {
        press(&mut app, KeyCode::PageUp, at);
        let next = screen(&app, at).0;
        assert!(
            scrolled(&shown, &next).is_some(),
            "page up {page} shows the rows above:\n{shown:#?}\n{next:#?}"
        );
        shown = next;
        tick(&mut app, at);
        assert_eq!(
            screen(&app, at).0,
            shown,
            "a cycle after page up {page} keeps the screen"
        );
    }
    budget(&mut app, COUNT_BYTES);
    let mut moved = 0;
    while guesses(&app) > 0 {
        let before = screen(&app, at).1;
        tick(&mut app, at);
        let (now, start) = screen(&app, at);
        assert_eq!(
            now,
            shown,
            "the screen stays while {} counts are guesses",
            guesses(&app)
        );
        moved += usize::from(start != before);
    }
    assert!(
        moved > 5,
        "the counts above the view moved the number of its first row: {moved} times"
    );
    let (now, start) = screen(&app, at);
    assert_eq!(
        now,
        whole(&app, at)[start..start + now.len()],
        "the screen is a part of the whole render"
    );
}

/// Ten pages up from the cursor with a selection, whose row `text` gives: each page up reaches
/// items whose counts are guesses, and the fit after it gives them their counts, which moves the
/// rows of the cursor and of the selection.
fn page_up_selects(app: &mut App, at: At, text: impl Fn(&App) -> String) {
    for page in 0..10 {
        let agent = query::agent(app);
        let above = agent.transcript_row(agent.transcript_cursor().0 - 20);
        let before = selection::transcript_text(app);
        act(app, "page_up", at);
        assert_eq!(
            text(app),
            above,
            "page up {page} goes to the row 20 rows above"
        );
        let selected = selection::transcript_text(app);
        let (old, new): (Vec<&str>, Vec<&str>) =
            (before.lines().skip(1).collect(), selected.lines().collect());
        assert!(
            new.len() > old.len() + 1 && new.ends_with(&old),
            "page up {page} adds rows above to the selection:\n{before}\n\n{selected}"
        );
    }
}

// PANES-51, PANES-54, VIEW-4: the cursor of the transcript, a selection and the frozen rows keep
// their text while the counts arrive, also after a jump to the first row, where no item is counted;
// the rows from the first row to the cursor are then those of the whole render.
#[test]
fn the_cursor_and_a_selection_keep_their_text_while_the_counts_arrive() {
    let (mut app, at) = long_app(600);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(
        query::agent(&app).transcript_on() && query::agent(&app).transcript_cursor().0 > 1000,
        "the transcript has the keys, the cursor at its end"
    );
    let text =
        |app: &App| query::agent(app).transcript_row(query::agent(app).transcript_cursor().0);
    act(&mut app, "select", at);
    page_up_selects(&mut app, at, text);
    let (cursor, selected, shown) = (
        text(&app),
        selection::transcript_text(&mut app),
        screen(&app, at).0,
    );
    let rows = query::agent(&app)
        .transcript_selection()
        .map_or(0, |(a, b)| b.0 - a.0);
    assert!(
        rows >= 150 && selected.lines().count() >= 50 && !cursor.is_empty(),
        "a selection of rows with text: {rows} rows, {selected:?}"
    );
    budget(&mut app, COUNT_BYTES);
    for cycle in 0..30 {
        tick(&mut app, at);
        assert_eq!(
            (
                text(&app),
                selection::transcript_text(&mut app),
                screen(&app, at).0
            ),
            (cursor.clone(), selected.clone(), shown.clone()),
            "cycle {cycle}"
        );
    }
    // The rows that the thread gets wait below the frozen rows (PANES-53): the frozen rows have
    // sums of their own.
    let (key, rows) = (info::key(&app), rows_len(&app));
    step::update(
        &mut app,
        Msg::agent(crate_agent::Event::Text {
            key,
            text: "\n\nOne more paragraph.\n\nAnd another.".into(),
        }),
        at,
    );
    frame(&mut app, at);
    let new = drawn(&app, at).2;
    tick(&mut app, at);
    assert_eq!(
        (rows_len(&app), text(&app), screen(&app, at).0),
        (rows, cursor, shown),
        "the frozen rows stay"
    );
    assert!((4..=5).contains(&new), "the new rows wait below: {new}");
}

// PANES-51, VIEW-4: a jump of the cursor to the first row of a thread, where no item is counted,
// shows the first rows of the whole render, and each page down from there the rows of its place:
// the rows above the cursor have their counts when it gets there.
#[test]
fn a_jump_to_the_first_row_shows_the_rows_of_the_whole_render() {
    let (mut app, at) = long_app(300);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    let text =
        |app: &App| query::agent(app).transcript_row(query::agent(app).transcript_cursor().0);
    assert!(
        query::agent(&app).transcript_cursor().0 > 1000,
        "the cursor at the end"
    );
    act(&mut app, "top", at);
    let want = whole(&app, at);
    assert_eq!(
        (query::agent(&app).transcript_cursor().0, text(&app)),
        (0, want[0].clone()),
        "the first row of the thread"
    );
    for page in 0..6 {
        act(&mut app, "page_down", at);
        let row = query::agent(&app).transcript_cursor().0;
        assert_eq!(
            (row, text(&app)),
            ((page + 1) * 20, want[row].clone()),
            "the row of the cursor after page down {page}"
        );
        let (shown, start) = screen(&app, at);
        assert_eq!(
            shown,
            want[start..start + shown.len()],
            "the screen after page down {page}"
        );
    }
    assert!(
        guesses(&app) > 100,
        "the counts of the items between are guesses still: {}",
        guesses(&app)
    );
    // CLAUDE-29: a selection from there to the end has the text of the whole render: the rows
    // between get their counts before the text is read.
    act(&mut app, "select", at);
    act(&mut app, "bottom", at);
    let last = want
        .iter()
        .rposition(|row| !row.trim().is_empty())
        .expect("a row with text");
    let selected = selection::transcript_text(&mut app);
    // PANES-70: the rows of the whole render, with the rows that the wrap broke joined as the
    // marks of the rows tell, but the last line, which the selection ends inside.
    let agent = query::agent(&app);
    let rows: Vec<(String, Option<Cont>)> = (120..=last)
        .map(|r| (agent.transcript_row(r), agent.transcript_cont(r)))
        .collect();
    assert_eq!(
        rows.iter().map(|(t, _)| t.trim_end()).collect::<Vec<_>>(),
        want[120..=last]
            .iter()
            .map(|t| t.trim_end())
            .collect::<Vec<_>>(),
        "the rows of the whole render"
    );
    let parts: Vec<Part> = rows.iter().map(|(t, c)| Part::whole(t, *c)).collect();
    let joined = rejoin::joined(&parts);
    let text: Vec<&str> = joined
        .lines()
        .map(|line| line.trim_start_matches(" › "))
        .collect();
    let lines: Vec<&str> = selected.lines().collect();
    assert_eq!(lines.len(), text.len(), "the lines of the selection");
    assert_eq!(
        lines[..text.len() - 1],
        text[..text.len() - 1],
        "the text of the selection"
    );
    assert!(rows.iter().any(|(_, c)| c.is_some()), "the wrap broke rows");
}

// VIEW-4, MODEL-7 (review W52X-9), PANES-66: after events of the agent that skipped the fit, the
// frame lays the items of the window: the draw after it shows the end of the whole render, also
// when no budget counted the new items; a replay shows the end at once.
#[test]
fn a_draw_after_events_of_the_agent_shows_the_end_of_the_whole_render() {
    let (mut app, at) = long_app(60);
    let key = info::key(&app);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    // Short messages: the window holds several items, and the count of each is a guess.
    for i in 0..12 {
        let (user, text) = if i % 2 == 0 {
            (true, user_text(i))
        } else {
            (false, format!("Answer {i}."))
        };
        step::update(
            &mut app,
            Msg::agent(crate_agent::Event::Replay {
                key: key.clone(),
                user,
                text,
            }),
            at,
        );
    }
    frame(&mut app, at);
    let laid = query::agent(&app).threads()[&key].laid();
    assert!(
        laid.items_in(laid.rows() - 20..laid.rows())
            .all(|i| laid.sure(i)),
        "the frame laid the window"
    );
    let (shown, _) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(
        shown,
        want[want.len() - shown.len()..],
        "the end of the whole render"
    );
}

// PANES-68, VIEW-4: a view at the end stays at the end when the items of its own window get their
// counts: the first fit of a thread of short messages, whose counts are all guesses, shows the end
// of the whole render.
#[test]
fn a_view_at_the_end_stays_there_when_its_own_items_get_their_counts() {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let items = (0..80).map(|i| {
        if i % 2 == 0 {
            Item::User(user_text(i))
        } else {
            Item::Agent(format!("Answer {i}."))
        }
    });
    support::items(agent_in(&mut app), &key, items, at);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    let (shown, start) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(
        shown,
        want[want.len() - body(&app).1..],
        "the end of the whole render"
    );
    tick(&mut app, at);
    assert_eq!(screen(&app, at).1, start, "and the next cycle stays there");
}

// VIEW-1, MSG-4, BUDGET-1 (review R2B-2): a draw with no message changes no sum of the rows that
// the model of the transcript holds, while most counts are guesses: it lays and counts no item,
// the length and the rows of the places stay, also over many frames, also for the tail of the
// session view; the next fit counts on.
#[test]
fn a_draw_with_no_message_leaves_the_sums_of_the_model() {
    let (mut app, at) = long_app(600);
    let mut term = term();
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::PageUp, at);
    let sums = |app: &App| {
        let rows = support::chat_view(query::agent(app)).rows(query::agent(app).threads());
        let places: Vec<usize> = (0..rows.len())
            .step_by(97)
            .map(|r| rows.row_of(rows.place_of(r)))
            .collect();
        (rows.len(), rows.guesses(), places, done(app))
    };
    let before = sums(&app);
    assert!(before.1 > 400, "most counts are guesses: {}", before.1);
    let (first, start) = screen(&app, at);
    for frame in 0..5 {
        draw(
            &mut term,
            &app,
            At {
                instant: at.instant + Duration::from_millis(300 * frame),
                ..at
            },
        );
        assert_eq!(sums(&app), before, "frame {frame}");
    }
    assert_eq!(
        screen(&app, at),
        (first, start),
        "and the frames show the same rows"
    );
    let tail = panel_tail(&app, info::theme(&app), (at, Decor::none()), 3000);
    assert_eq!(
        (tail.len(), sums(&app)),
        (3000, before.clone()),
        "the tail leaves the sums too"
    );
    tick(&mut app, at);
    assert!(sums(&app).3 > before.3, "the next fit counts on");
}

/// A thread of `n` replayed messages: each question of the user carries 12 KB of context before
/// it and shows one row; each answer is one row.
fn context_app(n: usize) -> (App, At) {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let context = "The note is not saved yet. Its text:\n".to_string()
        + &"A line of the note that went with the question as its context.\n".repeat(190);
    for i in 0..n {
        let (user, text) = if i % 2 == 0 {
            (true, format!("{context}Question: what about part {i}?"))
        } else {
            (false, format!("Answer {i}."))
        };
        step::update(
            &mut app,
            Msg::agent(crate_agent::Event::Replay {
                key: key.clone(),
                user,
                text,
            }),
            at,
        );
    }
    (app, at)
}

/// The end of the whole render: the rows of a screen.
fn end(app: &App, at: At) -> Vec<String> {
    let want = whole(app, at);
    want[want.len() - body(app).1..].to_vec()
}

// VIEW-4 (review W45-4): the first draw of a thread of replayed questions that carry their context,
// with no fit before it, shows the end of the whole render and no blank rows in the place of
// messages; so do the draw after a key, after a new width, and with the keys in the transcript.
#[test]
fn the_screens_of_replayed_questions_with_context_are_the_whole_render() {
    let (mut app, at) = context_app(120);
    frame(&mut app, at);
    assert_eq!(
        screen(&app, at).0,
        end(&app, at),
        "the first draw, after events that skipped the fit"
    );
    press(&mut app, KeyCode::Char('x'), at);
    assert_eq!(screen(&app, at).0, end(&app, at), "after a key");
    // The guess of the rows of a replayed question is of its question, not of its context.
    let (guessed, rows) = (rows_len(&app), whole(&app, at).len());
    assert!(
        guessed < 4 * rows,
        "{guessed} rows by the guesses, {rows} in the whole render"
    );
    step::update(
        &mut app,
        Msg::Resize {
            width: 220,
            height: 48,
        },
        at,
    );
    assert_eq!(screen(&app, at).0, end(&app, at), "after a new width");
    step::update(
        &mut app,
        Msg::Resize {
            width: 200,
            height: 48,
        },
        at,
    );
    press(&mut app, KeyCode::Tab, at);
    assert_eq!(
        screen(&app, at).0,
        end(&app, at),
        "with the keys in the transcript after a new width"
    );
}

// VIEW-4 (review W45-4, W45-7): a fit settles the items of its window until none moves, also when
// each round reaches only a few items: guesses of 40 rows for items of one row.
#[test]
fn a_fit_settles_its_window_in_as_many_rounds_as_it_needs() {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    // A link with a long address: 40 rows by its bytes, one row in its render.
    let items = (0..90).map(|i| {
        Item::Agent(format!(
            "[word {i}](https://example.org/{})",
            "a".repeat(1200)
        ))
    });
    support::items(agent_in(&mut app), &key, items, at);
    budget(&mut app, 0);
    press(&mut app, KeyCode::Char('x'), at);
    let (shown, _) = screen(&app, at);
    assert_eq!(
        shown,
        end(&app, at),
        "the end of the whole render after one fit"
    );
    assert!(
        shown.iter().filter(|row| row.starts_with("word")).count() >= 15,
        "the messages of the screen: {shown:?}"
    );
}

/// The transcript of a thread of 600 items gets the keys, after all counts arrived (`counted`) or
/// while most are guesses; the cursor then goes up to the line of a run of tools.
fn on_a_run(counted: bool) -> (App, At) {
    let (mut app, at) = long_app(600);
    press(&mut app, KeyCode::Char('x'), at);
    while counted && guesses(&app) > 0 {
        tick(&mut app, at);
    }
    assert_eq!(guesses(&app) > 300, !counted);
    press(&mut app, KeyCode::Tab, at);
    (0..6).for_each(|_| act(&mut app, "page_up", at));
    while off_step(&app) {
        act(&mut app, "up", at);
    }
    (app, at)
}

fn cursor_text(app: &App) -> String {
    query::agent(app).transcript_row(query::agent(app).transcript_cursor().0)
}

// PANES-56 (review W45-3): `o` opens the step under the cursor and the cursor stays on its line,
// also when the transcript got the keys while most counts were guesses: the rows freeze again
// from the sums of the thread, which have other counts than the frozen ones.
#[test]
fn the_cursor_stays_on_the_step_that_o_opens_while_the_counts_arrive() {
    for counted in [true, false] {
        let (mut app, at) = on_a_run(counted);
        let before = cursor_text(&app);
        assert!(
            before.contains("read · search · shell"),
            "the line of a run: {before}"
        );
        press(&mut app, KeyCode::Char('o'), at);
        assert_eq!(cursor_text(&app), before, "all counted at tab: {counted}");
        assert!(
            screen(&app, at).0.iter().any(|row| row.contains("part_")),
            "the steps of the run show"
        );
    }
}

// PANES-54 (review W45-3): `bottom` shows the rows that waited and moves the cursor to the last
// row with text; the selection keeps its start, also when the transcript got the keys while most
// counts were guesses.
#[test]
fn bottom_keeps_the_start_of_the_selection_while_the_counts_arrive() {
    let (mut app, at) = long_app(600);
    let key = info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(guesses(&app) > 300);
    act(&mut app, "page_up", at);
    act(&mut app, "select", at);
    (0..2).for_each(|_| act(&mut app, "up", at));
    let anchor = |app: &App| {
        let agent = query::agent(app);
        agent
            .transcript_selection()
            .map(|(a, b)| agent.transcript_row(a.0.max(b.0)))
    };
    let (start, selected) = (anchor(&app), selection::transcript_text(&mut app));
    // The text of the row of the start of the selection from its char: the text from the start to
    // the new end begins with it.
    let from_start = {
        let agent = query::agent(&app);
        agent.transcript_selection().map(|(a, b)| {
            let (row, col) = a.max(b);
            let text: String = agent.transcript_row(row).chars().skip(col).collect();
            text.trim_end().to_string()
        })
    };
    (0..40).for_each(|_| tick(&mut app, at));
    step::update(
        &mut app,
        Msg::agent(crate_agent::Event::Text {
            key,
            text: "\n\nOne more paragraph.".into(),
        }),
        at,
    );
    let msg = core_agent::Msg::view_bottom();
    step::run(&mut app, |a, c| events::agent_msg(a, c, msg));
    tick(&mut app, at);
    let agent = query::agent(&app);
    let now = agent
        .transcript_selection()
        .map(|(a, _)| agent.transcript_row(a.0));
    assert_eq!(now, start, "the row of the start of the selection");
    let text = selection::transcript_text(&mut app);
    assert!(
        from_start.is_some_and(|from| !from.is_empty() && text.starts_with(&from))
            && !selected.is_empty()
            && text.contains("One more paragraph."),
        "from the start to the new end: {text}"
    );
}

// PANES-58 (review W45-5): a view away from the end keeps its rows when the theme changes, also in
// a thread with items that went before its first one: a place means the same item in the new sums.
#[test]
fn a_scrolled_view_keeps_its_rows_through_a_new_theme() {
    for fronts in [0, 3] {
        let (mut app, at) = long_app(300);
        let key = info::key(&app);
        press(&mut app, KeyCode::Char('x'), at);
        for i in 0..fronts {
            step::update(
                &mut app,
                Msg::agent(crate_agent::Event::Session {
                    key: key.clone(),
                    id: format!("earlier-{i}"),
                    resumed: true,
                }),
                at,
            );
            tick(&mut app, at);
        }
        (0..10).for_each(|_| press(&mut app, KeyCode::PageUp, at));
        let kept = screen(&app, at).0;
        let other = (query::look(&app).view().theme + 1) % 2;
        step::run(&mut app, |app, cmds| {
            modes::look_msg(app, cmds, look::Msg::show(other));
        });
        tick(&mut app, at);
        assert_eq!(screen(&app, at).0, kept, "{fronts} items in front");
    }
}

/// The items that a cycle of the thread of the chat at the width `w` lays and counts, with no
/// window.
fn budget_work(app: &mut App, w: usize) -> usize {
    let key = info::key(app);
    work(app, |app| {
        drop(support::transcript(
            agent_in(app),
            TranscriptMsg::Fit { key, width: w },
            times::now(),
        ))
    })
}

// BUDGET-1, MODEL-7 (reviews W45-7 and W52X-1): a cycle lays the last item and counts its budget:
// the first cycle of a long thread, a cycle after a batch of new items, and a cycle after a
// streamed chunk, so a stream does not stop the counts.
#[test]
fn a_cycle_counts_its_budget_also_after_many_new_items_and_a_stream() {
    let (mut app, at) = long_app(400);
    let key = info::key(&app);
    assert!(
        (2..=CYCLE).contains(&budget_work(&mut app, 90)),
        "the first cycle lays the last item and counts its budget"
    );
    assert!(
        budget_work(&mut app, 90) > 3,
        "the next cycle counts its budget"
    );
    let items = (0..65).map(|i| Item::Agent(agent_text(i)));
    support::items(agent_in(&mut app), &key, items, at);
    assert!(
        (2..=CYCLE).contains(&budget_work(&mut app, 90)),
        "a cycle with 65 new items counts a part of them"
    );
    support::transcript(
        agent_in(&mut app),
        TranscriptMsg::Text {
            key,
            text: " more".into(),
        },
        at,
    );
    assert!(
        budget_work(&mut app, 90) > 3,
        "a cycle after a streamed chunk counts its budget"
    );
}

// BUDGET-1, MODEL-7 (review W45-7): a cycle walks a bounded number of items to find the next
// guess: with 1,000 counted items after one guess, the first cycles count nothing and a later one
// counts it.
#[test]
fn the_walk_to_the_next_guess_is_bounded_for_each_cycle() {
    let (mut app, at) = chat_app();
    let key = info::key(&app);
    let items = (0..1000).map(|i| Item::Info(format!("line {i}")));
    support::items(agent_in(&mut app), &key, items, at);
    budget(&mut app, 0);
    let (fit, settle) = (
        TranscriptMsg::Fit {
            key: key.clone(),
            width: 90,
        },
        TranscriptMsg::Settle {
            key: key.clone(),
            rows: 2..usize::MAX,
        },
    );
    support::transcript(agent_in(&mut app), fit.clone(), at);
    support::transcript(agent_in(&mut app), settle, at);
    let guesses = |app: &App| {
        (0..1000)
            .filter(|&i| !query::agent(app).threads()[&key].laid().sure(i))
            .count()
    };
    assert_eq!(guesses(&app), 1, "the first item is the guess");
    budget(&mut app, COUNT_BYTES);
    support::transcript(agent_in(&mut app), fit.clone(), at);
    assert_eq!(
        guesses(&app),
        1,
        "one cycle walks a part of the counted items"
    );
    let cycles = (1..20).find(|_| {
        support::transcript(agent_in(&mut app), fit.clone(), at);
        guesses(&app) == 0
    });
    assert!(
        cycles.is_some_and(|n| n >= 2),
        "the guess is counted after some cycles: {cycles:?}"
    );
}

// BUDGET-1, CLAUDE-6 (review W45-7): the counts go on to the first item after an item went before
// it: no guess stays between the counted items and the items in front.
#[test]
fn the_counts_arrive_after_an_item_went_in_front() {
    let (mut app, at) = long_app(200);
    let key = info::key(&app);
    let fit = TranscriptMsg::Fit {
        key: key.clone(),
        width: 90,
    };
    support::transcript(agent_in(&mut app), fit.clone(), at);
    let guesses = |app: &App| {
        (0..query::agent(app).threads()[&key].items.len())
            .filter(|&i| !query::agent(app).threads()[&key].laid().sure(i))
            .count()
    };
    assert!(guesses(&app) > 150);
    for i in 0..3 {
        support::transcript(
            agent_in(&mut app),
            TranscriptMsg::Session {
                key: key.clone(),
                id: format!("earlier-{i}"),
                resumed: true,
            },
            at,
        );
        support::transcript(agent_in(&mut app), fit.clone(), at);
    }
    let cycles = (0..400).find(|_| {
        support::transcript(agent_in(&mut app), fit.clone(), at);
        guesses(&app) == 0
    });
    assert!(
        cycles.is_some(),
        "all counts arrived; {} guesses left",
        guesses(&app)
    );
}

// VIEW-1, MSG-4 (review W45-7 and the review of the fix of R2B-2): a draw settles no row that the
// model holds, also when its window holds a guess: the rows of the last fit, and frozen rows. Here
// a message of the view moved the window with no fit after it.
#[test]
fn a_draw_settles_no_rows_that_the_model_holds() {
    for frozen in [false, true] {
        let (mut app, at) = long_app(600);
        budget(&mut app, 0);
        press(&mut app, KeyCode::Char('x'), at);
        if frozen {
            press(&mut app, KeyCode::Tab, at);
        }
        let far = if frozen {
            core_agent::Msg::view_key("top", 20, at.instant)
        } else {
            core_agent::Msg::view_scroll(true, 5000)
        };
        step::run(&mut app, |a, c| events::agent_msg(a, c, far));
        let sums = |app: &App| {
            let rows = support::chat_view(query::agent(app)).rows(query::agent(app).threads());
            (
                rows.len(),
                (0..rows.len())
                    .step_by(97)
                    .map(|r| rows.row_of(rows.place_of(r)))
                    .collect::<Vec<_>>(),
            )
        };
        let before = sums(&app);
        screen(&app, at);
        assert_eq!(sums(&app), before, "frozen rows: {frozen}");
        tick(&mut app, at);
        assert_ne!(sums(&app).0, before.0, "the fit settles the window");
    }
}

// PANES-51, PANES-53, VIEW-4 (the review of the fix of R2B-2): a stream shows while the transcript
// has the keys: as rows that wait below the frozen rows while the chat has the focus, and as rows
// of the thread when the focus is on another pane (the events skip the fit; the frame lays the
// window).
#[test]
fn a_stream_shows_while_the_transcript_has_the_keys() {
    let (mut app, at) = long_app(60);
    let key = info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    let stream = |app: &mut App, text: &str| {
        step::update(
            app,
            Msg::agent(crate_agent::Event::Text {
                key: key.clone(),
                text: text.into(),
            }),
            at,
        )
    };
    stream(&mut app, "\n\nFirst new paragraph.");
    frame(&mut app, at);
    let new = drawn(&app, at).2;
    assert!(
        new >= 2
            && !screen(&app, at)
                .0
                .iter()
                .any(|row| row.contains("First new")),
        "the rows wait below the frozen rows: {new}"
    );
    app_tests::focus_in(&mut app, Focus::Note);
    tick(&mut app, at);
    let at = follow_out(&mut app, at);
    assert!(
        query::agent(&app).transcript_on()
            && screen(&app, at)
                .0
                .iter()
                .any(|row| row.contains("First new")),
        "with the focus away the thread shows"
    );
    stream(&mut app, "\n\nSecond new paragraph.");
    frame(&mut app, at);
    let at = follow_out(&mut app, at);
    assert!(
        screen(&app, at)
            .0
            .iter()
            .any(|row| row.contains("Second new")),
        "and a stream shows with the draw after it: {:#?}",
        screen(&app, at).0
    );
}

// PANES-51, VIEW-4 (review W45-8): with the keys in the transcript, the focus goes to the note, as
// when a result of the search opens there, and comes back, as with a click on a chip of the input:
// the counts of the rows arrive meanwhile, also with a stream and its draws, and the cursor and
// the selection are on their text when the chat has the focus again.
#[test]
fn the_cursor_keeps_its_text_while_the_focus_is_away() {
    let (mut app, at) = long_app(600);
    let key = info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(guesses(&app) > 300);
    (0..8).for_each(|_| act(&mut app, "page_up", at));
    act(&mut app, "select", at);
    (0..3).for_each(|_| act(&mut app, "up", at));
    let (cursor, selected) = (cursor_text(&app), selection::transcript_text(&mut app));
    app_tests::focus_in(&mut app, Focus::Note);
    for cycle in 0..60 {
        tick(&mut app, at);
        assert_eq!(
            cursor_text(&app),
            cursor,
            "cycle {cycle} with the focus away"
        );
        if cycle % 10 == 5 {
            step::update(
                &mut app,
                Msg::agent(crate_agent::Event::Text {
                    key: key.clone(),
                    text: " more".into(),
                }),
                at,
            );
            frame(&mut app, at);
            screen(&app, at);
        }
    }
    assert!(
        query::agent(&app).transcript_on() && guesses(&app) < 300,
        "counts arrived meanwhile: {} guesses",
        guesses(&app)
    );
    app_tests::focus_in(&mut app, Focus::Claude);
    tick(&mut app, at);
    assert_eq!(
        (cursor_text(&app), selection::transcript_text(&mut app)),
        (cursor, selected)
    );
}

// PANES-51, CLAUDE-6, VIEW-4: with the keys in the transcript and the focus on another pane, the
// rows are not frozen: events that move the rows under the cursor, a resumed session that goes
// before the first item and a fold of a step above it, leave the cursor and the selection on
// their text.
#[test]
fn the_cursor_keeps_its_text_through_events_that_move_its_rows() {
    let (mut app, at) = long_app(60);
    let key = info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    (0..3).for_each(|_| act(&mut app, "page_up", at));
    act(&mut app, "select", at);
    (0..2).for_each(|_| act(&mut app, "up", at));
    let (cursor, selected) = (cursor_text(&app), selection::transcript_text(&mut app));
    app_tests::focus_in(&mut app, Focus::Note);
    tick(&mut app, at);
    let step = TranscriptMsg::Step {
        key: key.clone(),
        item: 1,
        step: None,
    };
    let events = [
        support::to_thread(TranscriptMsg::Session {
            key: key.clone(),
            id: "earlier".into(),
            resumed: true,
        }),
        support::to_thread(step),
    ];
    for (n, event) in events.into_iter().enumerate() {
        step::run(&mut app, |a, c| events::agent_msg(a, c, event));
        tick(&mut app, at);
        assert_eq!(
            (cursor_text(&app), selection::transcript_text(&mut app)),
            (cursor.clone(), selected.clone()),
            "after event {n}"
        );
    }
}

// MODEL-7, PANES-51, BUDGET-1 (review W53X-1): the frozen rows keep the limit of memory of their
// thread: each fit of the view is a cycle of the copy, so 150 pages up with the keys in the
// transcript hold at most the limit and the rows of the last cycles, not each page that they read.
#[test]
fn the_frozen_rows_keep_the_limit_of_memory() {
    let (mut app, at) = long_app(2000);
    let key = info::key(&app);
    let spare = 400;
    support::transcript(
        agent_in(&mut app),
        TranscriptMsg::Spare { key, rows: spare },
        at,
    );
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    let h = body(&app).1;
    let mut most = 0;
    for _ in 0..150 {
        act(&mut app, "page_up", at);
        most = most.max(
            support::chat_view(query::agent(&app))
                .rows(query::agent(&app).threads())
                .held(),
        );
    }
    assert!(
        rows_len(&app) > 0 && query::agent(&app).transcript_cursor().0 < rows_len(&app) - 2500,
        "the cursor read 3,000 rows"
    );
    assert!(
        most <= spare + 8 * h,
        "the frozen rows held {most} rows, the limit is {spare} and a window {h}"
    );
}

// MODEL-7, BUDGET-1 (review W53X-6): two threads that the chat shows in turn, each read upward far
// beyond the limit, hold together at most the limit and the rows of the last cycles: a thread that
// does not show keeps no rows.
#[test]
fn the_threads_shown_in_turn_keep_one_limit_of_memory() {
    let (mut app, at) = long_app(300);
    let keys = [0, 1].map(session_key);
    let items = (0..300).map(|i| super::probe::item(i, at.instant));
    support::items(agent_in(&mut app), &keys[1], items, at);
    let spare = 1000;
    keys.iter().for_each(|key| {
        drop(support::transcript(
            agent_in(&mut app),
            TranscriptMsg::Spare {
                key: key.clone(),
                rows: spare,
            },
            at,
        ))
    });
    let h = body(&app).1;
    let held = |app: &App| {
        keys.iter()
            .filter_map(|k| query::agent(app).threads().get(k))
            .map(|t| t.laid().held())
            .sum::<usize>()
    };
    let (mut most, mut each) = (0, [0; 2]);
    for round in 0..4 {
        state_in(&mut app).session = round % 2;
        tick(&mut app, at);
        for _ in 0..30 {
            let scroll = core_agent::Msg::view_scroll(true, 100);
            step::run(&mut app, |a, c| events::agent_msg(a, c, scroll));
            tick(&mut app, at);
            most = most.max(held(&app));
            each[round % 2] =
                each[round % 2].max(query::agent(&app).threads()[&keys[round % 2]].laid().held());
        }
    }
    assert!(
        each.iter().all(|&n| n > spare / 2),
        "each thread came to its limit: {each:?}"
    );
    assert!(
        most <= spare + 8 * h,
        "the threads held {most} rows, the limit is {spare} and a window {h}"
    );
}

// PANES-66 (review M-4, P-4): the fits while the chat pane shows no transcript tell the view, so
// the output that comes meanwhile does not scroll in when the pane shows the transcript again: the
// first draw shows the end of the whole render.
#[test]
fn a_pane_that_shows_the_transcript_again_shows_the_end() {
    let (mut app, at) = long_app(60);
    let key = info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    let view =
        |app: &mut App, msg: core_agent::Msg| step::run(app, |a, c| events::agent_msg(a, c, msg));
    view(&mut app, core_agent::Msg::view_hide());
    tick(&mut app, at);
    for i in 0..6 {
        step::update(
            &mut app,
            Msg::agent(crate_agent::Event::Text {
                key: key.clone(),
                text: format!("\n\nnew paragraph {i} {}", "word ".repeat(80)),
            }),
            at,
        );
    }
    tick(&mut app, at);
    view(&mut app, core_agent::Msg::view_show());
    tick(&mut app, at);
    let (shown, _) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(
        shown,
        want[want.len() - shown.len()..],
        "the end of the whole render"
    );
    assert!(
        wake::timers(&app)
            .iter()
            .all(|(name, due)| *name != "follow" || due.is_none()),
        "no scroll"
    );
}
