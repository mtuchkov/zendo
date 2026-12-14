//! The laid rows of a thread in its model are what the view draws (MODEL-7, VIEW-1, BUDGET-1):
//! `update` lays the rows of each item with no theme, and in the colors of a theme they are a
//! full render of each item at the width of the pane, row by row, with the places of the shell
//! blocks, the steps and the chips, and the same count of rows. The draw changes nothing.
use super::probe::{chat_app, long_app};
use super::tests::{Op, assert_same, message, op, reference, reference_from};
use super::{App, Focus, Item, Rect, Theme, thread_after};
use crate::core::app::{At, Rows, Shown, Thread};
use crate::core::transcript::{Msg, update};
use proptest::prelude::{ProptestConfig, proptest};
use std::ops::Range;

/// The rows `rows` of the items of `th` from its model, in the colors of `t`, with the places
/// that start in them, in rows of the thread.
fn model_window(th: &Thread, rows: Range<usize>, t: &Theme, now: At) -> Rows {
    let shown = Shown::new(th.laid(), &th.items, &[], Some(now));
    let decor = super::tests::decor_of(&shown);
    shown.lit(&decor).window(rows, |row| row.line(t))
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
    let (n, items) = (th.laid().rows(), want.lines.len() - thread_after(app, crate::core::editor::Pass::Front, t, w, now).len());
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
        (0..20).for_each(|i| app.agent.threads_mut().entry_in_test(&k).push(Item::Agent(format!("A short answer {i}.")), at.instant));
        crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
        let ((w, h), t) = (body(&app), *crate::core::app::info::theme(&app));
        let th = &app.agent.threads()[&k];
        let laid = th.laid();
        assert_eq!((laid.width(), laid.len()), (w, items));
        let n = laid.rows();
        let window = laid.items_in(n.saturating_sub(h)..n);
        assert!(window.len() > 10 && window.clone().all(|i| laid.rows_of(i).is_some()), "the items of the screen are laid");
        // Each item renders alone: the render of the items of the window is the end of the whole.
        let want = reference_from(&app, &t, w, at, window.start);
        let end = want.lines.len() - thread_after(&app, crate::core::editor::Pass::Front, &t, w, at).len();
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

// MSG-8, MODEL-7, VIEW-4, BUDGET-1 (review W52X-9): an event of the agent that leaves the layout
// as it was skips the fit and lays nothing; the message of the frame before the draw is the cycle
// of the thread that shows: after a streamed chunk, a tool call and its result, with no tick and no
// key, the items of the window are laid, and their rows are the rows of a full render of each item
// at the width of the pane.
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
        let items = whole.lines.len() - thread_after(&app, crate::core::editor::Pass::Front, &t, w, at).len();
        assert_eq!(model_window(th, n_rows - h..n_rows, &t, at).lines, whole.lines[items - h..items], "the rows of the window after event {n}");
    }
}

/// What a draw could change of the model of the chat: the laid rows of the thread, the cursor,
/// the selection, and the rows of the view and of a screen around it that the cursor reads.
fn chat_state(app: &App) -> String {
    const H: usize = 48;
    let k = crate::core::app::info::key(app);
    let (view, th) = (app.agent.view(), &app.agent.threads()[&k]);
    let rows = view.rows(app.agent.threads()).drawn();
    let start = view.start_rows(&rows, H, view.transcript().on());
    let texts: Vec<Option<String>> = crate::core::transcript::laid::around(start, H).map(|r| rows.text(r)).collect();
    format!("{:?} {:?} {:?} {texts:?} {} {}", th.laid(), view.transcript().cursor(), view.transcript().selection(), view.transcript().on(), rows.len())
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

/// The text of the screen of `term`.
fn screen_text(term: &ratatui::Terminal<ratatui::backend::TestBackend>) -> String {
    let buf = term.backend().buffer();
    (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n").collect()
}

// VIEW-4, VIEW-7, MODEL-7 (review W53X-2): a draw lays no item: an item that the model has not laid
// yet shows the rows of its count empty, and the model stays as it was; after the message of the
// frame the draw shows its rows.
#[test]
fn a_draw_lays_no_item() {
    let (mut app, at) = long_app(300);
    let k = crate::core::app::info::key(&app);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(crate::agent::Event::Error { key: Some(k.clone()), text: "Oops".into() }), at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let before = chat_state(&app);
    super::probe::draw(&mut term, &app, at);
    assert!(!screen_text(&term).contains("Oops"), "the item with no rows shows empty");
    assert_eq!(chat_state(&app), before, "the draw lays nothing");
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    super::probe::draw(&mut term, &app, at);
    assert!(screen_text(&term).contains("Oops"), "the frame laid it");
}

/// The cells of `rect` on the screen of `term`, as text.
fn cells(term: &ratatui::Terminal<ratatui::backend::TestBackend>, rect: Rect) -> String {
    let buf = term.backend().buffer();
    (rect.y..rect.y + rect.height).flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y))).map(|p| buf[p].symbol()).collect()
}

/// An event of the agent for the app, with the frame after it, as the loop sends them (MSG-8).
fn event_and_frame(app: &mut App, event: crate::agent::Event, at: At) {
    crate::core::app::step::update(app, crate::core::app::Msg::Agent(event), at);
    crate::core::app::step::update(app, crate::core::app::Msg::Frame, at);
}

// ACT-1, VIEW-2, MODEL-7 (review W53X-7): the screen shows the time of a step that runs at the time
// of the draw: the model holds the place of the clock, and the draw fills it.
#[test]
fn the_screen_shows_the_clock_of_a_running_step_at_the_draw() {
    let (mut app, at) = long_app(30);
    let k = crate::core::app::info::key(&app);
    let tool = crate::agent::Event::Tool { key: k, id: "x".into(), title: "Run".into(), kind: "execute".into(), state: crate::agent::ToolState::Running, info: Default::default() };
    event_and_frame(&mut app, tool, at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    for secs in [0, 4] {
        super::probe::draw(&mut term, &app, At { instant: at.instant + std::time::Duration::from_secs(secs), ..at });
        assert!(screen_text(&term).contains(&format!("shell · {secs} s")), "the clock at {secs} s:\n{}", screen_text(&term));
    }
}

// CLAUDE-63, MOUSE-2 (review W53X-7): with the view of a long thread below its first row, the place
// of each chip of a question for the mouse is the place where the screen shows the chip.
#[test]
fn the_chips_of_a_question_are_where_the_screen_shows_them() {
    let (mut app, at) = long_app(30);
    let k = crate::core::app::info::key(&app);
    event_and_frame(&mut app, crate::agent::Event::Replay { key: k, user: true, text: "see ⟦src/main.rs⟧ there".into() }, at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let mut hits = Vec::new();
    term.draw(|f| hits = crate::core::app::fit::draw(&app, f, at, crate::text::decor::Decor::none())).expect("a draw");
    let mut chips: Vec<Rect> = hits.iter().filter(|(_, t)| matches!(t, crate::core::app::Target::MessageChip(_))).map(|(r, _)| *r).collect();
    chips.sort_by_key(|r| (r.y, r.x));
    let shown: String = chips.iter().map(|r| cells(&term, *r)).collect();
    assert!(shown.contains("src/main.rs"), "the places of the chip {chips:?} show {shown:?}:\n{}", screen_text(&term));
}

// HANDOFF-1, MSG-8, MODEL-7 (review W53X-7): the session view that waits shows the end of the
// thread: the frame after events lays the items of its rows, not only the last one.
#[test]
fn the_session_view_that_waits_shows_the_rows_of_its_items() {
    let (mut app, at) = chat_app();
    let k = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry_in_test(&k);
    (0..40).for_each(|i| th.push(Item::User(format!("message {i}")), at.instant));
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let start = crate::core::hold::Msg::Start { n: app.state.session, at: at.instant };
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, crate::core::agent::Msg::Hold(start)));
    assert!(crate::core::ui::layout(&app, crate::core::editor::Pass::Front).base == crate::core::ui::Base::Hold, "the session view waits");
    // Events that leave the layout as it was skip the fit: the frame lays their items.
    (0..3).for_each(|i| event_and_frame(&mut app, crate::agent::Event::Error { key: Some(k.clone()), text: format!("late {i}") }, at));
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    super::probe::draw(&mut term, &app, at);
    let screen = screen_text(&term);
    assert!(["message 39", "message 36", "late 0", "late 1", "late 2"].iter().all(|m| screen.contains(m)), "the last items:\n{screen}");
}

// HANDOFF-1, MSG-8 (review W54X-1): in the session view that waits, the frame after an event of the
// agent that skips the fit lays the rows after the items again: the row of the status of the turn
// names the step that runs.
#[test]
fn the_session_view_that_waits_shows_the_status_of_the_turn() {
    let (mut app, at) = chat_app();
    let k = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry_in_test(&k);
    (0..5).for_each(|i| th.push(Item::User(format!("message {i}")), at.instant));
    th.busy = Some(at.instant);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let start = crate::core::hold::Msg::Start { n: app.state.session, at: at.instant };
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, crate::core::agent::Msg::Hold(start)));
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    super::probe::draw(&mut term, &app, at);
    assert!(screen_text(&term).contains(" thinking · "), "the turn runs:\n{}", screen_text(&term));
    // A step that starts leaves the layout as it was: it skips the fit.
    let tool = crate::agent::Event::Tool { key: k.clone(), id: "x".into(), title: "make".into(), kind: "execute".into(), state: crate::agent::ToolState::Running, info: Default::default() };
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(tool), at);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    assert!(crate::core::ui::layout(&app, crate::core::editor::Pass::Front).base == crate::core::ui::Base::Hold, "the session view waits");
    super::probe::draw(&mut term, &app, at);
    let screen = screen_text(&term);
    assert!(screen.contains(" running make · ") && !screen.contains(" thinking · "), "the step runs:\n{screen}");
}

// PANES-58, VIEW-4 (review W53X-7): a view away from the end keeps its text when an item comes
// before the first one (a resumed session): the draw after the frame counts the rows that came
// above it since the last fit.
#[test]
fn a_view_away_from_the_end_keeps_its_text_when_an_item_comes_before_the_first() {
    let (mut app, at) = long_app(300);
    let k = crate::core::app::info::key(&app);
    let scroll = crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up: true, n: 300 });
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, scroll));
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    super::probe::draw(&mut term, &app, at);
    let before = screen_text(&term);
    event_and_frame(&mut app, crate::agent::Event::Session { key: k, id: "s".into(), resumed: true }, at);
    super::probe::draw(&mut term, &app, at);
    assert_eq!(screen_text(&term), before, "the screen");
}

// VIEW-1, VIEW-8, MODEL-7, KEYMAP-11: with a turn that runs, a step that runs, a queue and a Claude
// Code session that works, draws at later times change nothing in the model: the rows after the
// items, the laid rows and the rows that the cursor reads stay, and their count with them. The
// screen shows the spinner, the seconds and the minutes with no news of the time of each draw, and
// the key of the keymap.
#[test]
fn a_draw_changes_nothing_with_a_running_turn() {
    let (mut app, at) = chat_app();
    // A chat pane that is wide enough for the whole row of the status.
    app.state.widths.insert(crate::core::app::mouse::pane_key(Focus::Claude).expect("a key").into(), 90);
    let k = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry_in_test(&k);
    th.push(Item::User("why?".into()), at.instant);
    let read = crate::core::app::ToolUse { kind: "read".into(), state: crate::agent::ToolState::Running, info: crate::agent::ToolInfo { place: Some("docs/a.md".into()), ..Default::default() }, ..Default::default() };
    th.push(Item::Tools { uses: vec![read], started: at.instant, took: None }, at.instant);
    th.busy = Some(at.instant);
    th.queue.push(crate::core::app::Outgoing { question: "next".into(), text: "next".into(), attach: Vec::new(), reads: Vec::new(), sent: None, command: false, n: 2, fresh: false });
    let fact = crate::session::Fact { state: crate::session::State::Works, pid: Some(1), busy: false, pending: None, result: None };
    let news = crate::session::News { facts: vec![Some(fact)], ..Default::default() };
    app.agent.update(crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::News(Box::new(news))), at.instant);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let state = |app: &App| {
        let view = app.agent.view();
        format!("{:?} {:?} {:?}", view.after(), app.agent.threads()[&k].laid(), view.rows(app.agent.threads()).texts())
    };
    let before = state(&app);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let mut screens = Vec::new();
    for secs in [0, 1, 125, 3600] {
        super::probe::draw(&mut term, &app, At { instant: at.instant + std::time::Duration::from_millis(secs * 1000 + 300), ..at });
        assert_eq!(state(&app), before, "the draw at {secs} s");
        screens.push(screen_text(&term));
    }
    assert!(screens[0].contains("··  reading docs/a.md · 0 s") && !screens[0].contains("no news"), "{}", screens[0]);
    assert!(screens[1].contains("·   reading docs/a.md · 1 s"), "{}", screens[1]);
    assert!(screens[2].contains("··  reading docs/a.md · 125 s · no news for 2 min"), "{}", screens[2]);
    assert!(screens[3].contains("3600 s · no news for 60 min"), "{}", screens[3]);
    let key = app.keys.key(crate::keys::Pane::Chat, "handoff").expect("a key that shows the session");
    // The spinner of the session turns since zendo started.
    let session = |s: &String| s.lines().any(|l| l.contains("the command line works ") && l.contains(&format!(" · {key} shows it")));
    assert!(screens.iter().all(|s| s.contains("queued › next") && session(s)), "{}", screens[0]);
    let rows = |s: &String| s.lines().filter(|l| l.trim_end() != "").count();
    assert!(screens.iter().all(|s| rows(s) == rows(&screens[0])), "the same count of rows at each time");
}

// KEYMAP-11, MODEL-7: a copy of the row of the Claude Code session has the name of the key that
// shows it, as the screen has it, and the cursor reads the same text as the draw.
#[test]
fn a_copy_of_the_agent_line_has_the_name_of_its_key() {
    let (mut app, at) = chat_app();
    let k = crate::core::app::info::key(&app);
    app.agent.threads_mut().entry_in_test(&k).push(Item::User("why?".into()), at.instant);
    let fact = crate::session::Fact { state: crate::session::State::Idle, pid: Some(1), busy: false, pending: None, result: None };
    let news = crate::session::News { facts: vec![Some(fact)], ..Default::default() };
    app.agent.update(crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::News(Box::new(news))), at.instant);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let view = |app: &mut App, msg| drop(app.agent.update(crate::core::agent::Msg::View(msg), at.instant));
    view(&mut app, crate::core::app::ViewMsg::Focus(true));
    let texts = app.agent.view().rows(app.agent.threads()).texts();
    let row = texts.iter().position(|t| t.contains("is idle")).expect("the row of the session");
    view(&mut app, crate::core::app::ViewMsg::Place { row, col: 0 });
    let key = app.keys.key(crate::keys::Pane::Chat, "handoff").expect("a key that shows the session");
    let line = format!("the command line is idle · {key} shows it");
    assert!(crate::core::app::selection::transcript_text(&mut app).contains(&line), "the copy");
    let tr = app.agent.view().transcript();
    assert_eq!(tr.row_text(row, &app.agent.view().rows(app.agent.threads())), line, "the row that the cursor reads");
}

/// The cache of the view after the parses of the asks of a frame of `app` at `at`, as the runtime
/// makes them (DOC-3, ASYNC-4).
fn answered(app: &mut App, at: At) -> crate::text::decor::Decor {
    let decor = std::sync::Mutex::new(crate::text::decor::Decor::default());
    for cmd in crate::core::app::step::update(app, crate::core::app::Msg::Frame, at) {
        if let crate::core::app::Cmd::Highlight(h) = cmd
            && let crate::text::decor::Highlight::Frame(asks) = *h
        {
            asks.iter().for_each(|ask| {
                let _ = crate::text::decor::fill(&decor, ask);
            });
        }
    }
    decor.into_inner().unwrap_or_default()
}

// HANDOFF-1, DOC-3, VIEW-7 (B4C-11): the session view that waits colors the code at the end of the
// thread, also after the chat pane scrolled up: the frame asks for the rows that the view draws.
#[test]
fn the_session_view_that_waits_colors_its_code() {
    let (mut app, at) = long_app(300);
    let k = crate::core::app::info::key(&app);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    app.agent.update(crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up: true, n: 400 }), at.instant);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    let code: String = (0..20).map(|i| format!("// the waiting comment {i}\n")).collect();
    app.agent.threads_mut().entry_in_test(&k).push(Item::Agent(format!("Code:\n\n```rust\n{code}```")), at.instant);
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Tick, at);
    let start = crate::core::hold::Msg::Start { n: app.state.session, at: at.instant };
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, crate::core::agent::Msg::Hold(start)));
    assert!(crate::core::ui::layout(&app, crate::core::editor::Pass::Front).base == crate::core::ui::Base::Hold, "the session view waits");
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Frame, at);
    let decor = answered(&mut app, at);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    term.draw(|f| drop(crate::core::ui::draw(f, &app, at, crate::core::editor::Pass::Screen, &decor))).expect("a draw");
    assert!(screen_text(&term).contains("the waiting comment 19"), "the view shows the code:\n{}", screen_text(&term));
    let italic = term.backend().buffer().content().iter().filter(|c| c.modifier.contains(ratatui::style::Modifier::ITALIC)).count();
    assert!(italic > 100, "the comments have their color: {italic} cells");
}
