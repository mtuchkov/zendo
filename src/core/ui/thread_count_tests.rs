//! The counts of the rows of a long chat thread arrive in parts (BUDGET-1, VIEW-4, VIEW-6, plan
//! W4.5): no draw counts or renders the whole thread, the screen stays on its text while the counts
//! arrive, and the rows are those of a render of each item once they are counted.
use super::probe::{agent_text, chat_app, draw, long_app, user_text};
use super::tests::{press, reference};
use super::*;
use crate::core::app::{At, Msg, ViewMsg};
use ratatui::crossterm::event::KeyCode;

fn term() -> ratatui::Terminal<ratatui::backend::TestBackend> {
    ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal")
}

/// The width and the rows of the transcript in the chat pane.
fn body(app: &App) -> (usize, usize) {
    let area = crate::core::ui::layout(app, crate::core::editor::Pass::Front).pane(Focus::Claude).expect("the chat pane");
    let body = crate::core::ui::chat_places(app, area).rows.expect("the rows of the chat").body;
    (usize::from(body.width), usize::from(body.height))
}

/// The rows of the transcript that a draw shows now, as text, and the first of them.
fn screen(app: &App, at: At) -> (Vec<String>, usize) {
    let (w, h) = body(app);
    let plan = transcript_plan(app, crate::core::editor::Pass::Front, crate::core::app::info::theme(app), w, h, at);
    (plan.rows.window(plan.start..plan.start + h).lines.iter().map(|l| l.to_string()).collect(), plan.start)
}

/// The rows of a render of each item of the thread, then the rows after them, as text.
fn whole(app: &App, at: At) -> Vec<String> {
    let (t, w) = (crate::core::app::info::theme(app), body(app).0);
    // The rows that the chat pane adds after the rows of the thread: the state of the agent.
    let (live, thread) = (transcript_live(app, crate::core::editor::Pass::Front, t, w, at), panel_lines(app, crate::core::editor::Pass::Front, t, w, at));
    let added = live.window(thread.len()..live.len()).lines;
    reference(app, t, w, at).lines.iter().chain(&added).map(|l| l.to_string()).collect()
}

/// The items whose count of rows is a guess in the rows that the last fit gave the transcript.
fn guesses(app: &App) -> usize {
    app.agent.view().transcript().rows().guesses()
}

/// A cycle with no input: a timer message with its fit.
fn tick(app: &mut App, at: At) {
    crate::core::app::step::update(app, Msg::Tick, at);
}

/// An action of the transcript, with its fit.
fn act(app: &mut App, act: &'static str, at: At) {
    let msg = crate::core::agent::Msg::View(ViewMsg::Key { act, page: 20, now: at.instant });
    crate::core::app::step::run(app, |a, c| crate::core::app::events::agent_msg(a, c, msg));
    tick(app, at);
}

/// The items that the view rendered and counted during `f`.
fn work(f: impl FnOnce()) -> usize {
    use crate::core::app::shown::{items_counted, items_made};
    let before = items_made() + items_counted();
    f();
    items_made() + items_counted() - before
}

/// The items that a cycle renders or counts at most, whatever the length of the thread: the items
/// of the window and of its margin, and of the budget of the fit and of the draw.
const CYCLE: usize = 90;

// BUDGET-1, VIEW-4, VIEW-6: the first draw of a long thread, the first visit of a width, a width
// that comes back and the key after each render and count a bounded number of items, the same for
// a thread of 600 items and of 3,000.
#[test]
fn the_first_draw_and_a_new_width_cost_a_bounded_part_of_the_thread() {
    for n in [600, 3000] {
        let (mut app, at) = long_app(n);
        let (mut wide, mut other) = (term(), ratatui::Terminal::new(ratatui::backend::TestBackend::new(220, 48)).expect("a terminal"));
        let mut cycle = |app: &mut App, what: &str, msg: Msg, wide_now: bool| {
            let items = work(|| {
                crate::core::app::step::update(app, msg, at);
                draw(if wide_now { &mut other } else { &mut wide }, app, at);
            });
            assert!((1..=CYCLE).contains(&items), "{what} of {n} items renders and counts {items} items");
        };
        let key = || Msg::Key(ratatui::crossterm::event::KeyEvent::new(KeyCode::Char('x'), ratatui::crossterm::event::KeyModifiers::NONE));
        cycle(&mut app, "the first draw", key(), false);
        cycle(&mut app, "a new width", Msg::Resize { width: 220, height: 48 }, true);
        cycle(&mut app, "the key after it", key(), true);
        cycle(&mut app, "the width that comes back", Msg::Resize { width: 160, height: 48 }, false);
        cycle(&mut app, "the key after it", key(), false);
        assert!(guesses(&app) > n / 2, "most counts are guesses still: {}", guesses(&app));
    }
}

// BUDGET-1 (plan W4.5): the open of a chat with a replay: each draw during the replay of 1,500
// messages renders and counts a bounded number of items, and the chunks of one message join one
// item.
#[test]
fn a_draw_during_a_replay_costs_a_bounded_part() {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let mut term = term();
    let replay = |app: &mut App, user: bool, text: String| crate::core::app::step::update(app, Msg::Agent(crate::agent::Event::Replay { key: key.clone(), user, text }), at);
    for batch in 0..6 {
        let items = work(|| {
            for i in (0..250).map(|i| batch * 250 + i) {
                replay(&mut app, i % 2 == 0, if i % 2 == 0 { user_text(i) } else { agent_text(i) });
                if i % 2 == 1 {
                    replay(&mut app, false, " and a second chunk".into());
                }
            }
            draw(&mut term, &app, at);
        });
        assert!((1..=CYCLE).contains(&items), "the draw after batch {batch} renders and counts {items} items");
    }
    assert_eq!(app.agent.threads().get(&key).map_or(0, |t| t.items.len()), 1500, "the chunks of a message join its item");
}

// VIEW-4, VIEW-6: once the counts of all items arrived, the rows are the rows of a render of each
// item, with no row padded or cut, and the screen is the end of them.
#[test]
fn the_rows_are_those_of_the_whole_render_once_they_are_counted() {
    let (mut app, at) = long_app(300);
    let mut cycles = 0;
    press(&mut app, KeyCode::Char('x'), at);
    assert!(guesses(&app) > 150, "a part of the counts at first: {} guesses", guesses(&app));
    while guesses(&app) > 0 {
        tick(&mut app, at);
        cycles += 1;
        assert!(cycles < 400, "the counts arrive: {} guesses left", guesses(&app));
    }
    let (want, rows) = (whole(&app, at), app.agent.view().transcript().rows().clone());
    let got: Vec<String> = rows.window(0..rows.len()).lines.iter().map(|l| l.to_string()).collect();
    assert_eq!(got.len(), want.len(), "the count of the rows");
    assert_eq!(got, want, "the rows of all items");
    let (shown, start) = screen(&app, at);
    assert_eq!(shown, want[start..], "the screen is the end of the rows");
}

// PANES-58, VIEW-4, BUDGET-1: a view at the end of the thread stays at the end while the counts of
// the items above it arrive: each cycle shows the same rows, the end of the whole render.
#[test]
fn the_end_stays_while_the_counts_arrive() {
    let (mut app, at) = long_app(300);
    press(&mut app, KeyCode::Char('x'), at);
    let (first, _) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(first, want[want.len() - first.len()..], "the first screen is the end of the whole render");
    let mut moved = 0;
    while guesses(&app) > 0 {
        let before = screen(&app, at).1;
        tick(&mut app, at);
        let (shown, start) = screen(&app, at);
        assert_eq!(shown, first, "the screen stays while {} counts are guesses", guesses(&app));
        moved += usize::from(start != before);
    }
    assert!(moved > 5, "the counts moved the number of the first row: {moved} times");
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
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    let mut shown = screen(&app, at).0;
    for page in 0..12 {
        press(&mut app, KeyCode::PageUp, at);
        let next = screen(&app, at).0;
        assert!(scrolled(&shown, &next).is_some(), "page up {page} shows the rows above:\n{shown:#?}\n{next:#?}");
        shown = next;
        tick(&mut app, at);
        assert_eq!(screen(&app, at).0, shown, "a cycle after page up {page} keeps the screen");
    }
    super::thread_rows::set_count_bytes(super::thread_rows::COUNT_BYTES);
    let mut moved = 0;
    while guesses(&app) > 0 {
        let before = screen(&app, at).1;
        tick(&mut app, at);
        let (now, start) = screen(&app, at);
        assert_eq!(now, shown, "the screen stays while {} counts are guesses", guesses(&app));
        moved += usize::from(start != before);
    }
    assert!(moved > 5, "the counts above the view moved the number of its first row: {moved} times");
    let (now, start) = screen(&app, at);
    assert_eq!(now, whole(&app, at)[start..start + now.len()], "the screen is a part of the whole render");
}

// PANES-51, PANES-54, VIEW-4: the cursor of the transcript, a selection and the frozen rows keep
// their text while the counts arrive, also after a jump to the first row, where no item is counted;
// the rows from the first row to the cursor are then those of the whole render.
#[test]
fn the_cursor_and_a_selection_keep_their_text_while_the_counts_arrive() {
    let (mut app, at) = long_app(600);
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(app.agent.view().transcript().on() && app.agent.view().transcript().cursor().0 > 1000, "the transcript has the keys, the cursor at its end");
    let text = |app: &App| app.agent.view().transcript().row_text(app.agent.view().transcript().cursor().0);
    act(&mut app, "select", at);
    // Each page up reaches items whose counts are guesses: the fit after it gives them their
    // counts, which moves the rows of the cursor and of the selection.
    for page in 0..10 {
        let tr = app.agent.view().transcript();
        let (above, before) = (tr.row_text(tr.cursor().0 - 20), crate::core::app::selection::transcript_text(&mut app));
        act(&mut app, "page_up", at);
        assert_eq!(text(&app), above, "page up {page} goes to the row 20 rows above");
        let selected = crate::core::app::selection::transcript_text(&mut app);
        let (old, new): (Vec<&str>, Vec<&str>) = (before.lines().skip(1).collect(), selected.lines().collect());
        assert!(new.len() > old.len() + 1 && new.ends_with(&old), "page up {page} adds rows above to the selection:\n{before}\n\n{selected}");
    }
    let (cursor, selected, shown) = (text(&app), crate::core::app::selection::transcript_text(&mut app), screen(&app, at).0);
    assert!(selected.lines().count() >= 150 && !cursor.is_empty(), "a selection of rows with text: {selected:?}");
    super::thread_rows::set_count_bytes(super::thread_rows::COUNT_BYTES);
    for cycle in 0..30 {
        tick(&mut app, at);
        assert_eq!((text(&app), crate::core::app::selection::transcript_text(&mut app), screen(&app, at).0), (cursor.clone(), selected.clone(), shown.clone()), "cycle {cycle}");
    }
    // The rows that the thread gets wait below the frozen rows (PANES-53): the frozen rows have
    // sums of their own.
    let (key, rows) = (crate::core::app::info::key(&app), app.agent.view().transcript().rows().len());
    crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Text { key, text: "\n\nOne more paragraph.\n\nAnd another.".into() }), at);
    let (w, h) = body(&app);
    let new = transcript_plan(&app, crate::core::editor::Pass::Front, crate::core::app::info::theme(&app), w, h, at).new;
    tick(&mut app, at);
    assert_eq!((app.agent.view().transcript().rows().len(), text(&app), screen(&app, at).0), (rows, cursor, shown), "the frozen rows stay");
    assert!((4..=5).contains(&new), "the new rows wait below: {new}");
}

// PANES-51, VIEW-4: a jump of the cursor to the first row of a thread, where no item is counted,
// shows the first rows of the whole render, and each page down from there the rows of its place:
// the rows above the cursor have their counts when it gets there.
#[test]
fn a_jump_to_the_first_row_shows_the_rows_of_the_whole_render() {
    let (mut app, at) = long_app(300);
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    let text = |app: &App| app.agent.view().transcript().row_text(app.agent.view().transcript().cursor().0);
    assert!(app.agent.view().transcript().cursor().0 > 1000, "the cursor at the end");
    act(&mut app, "top", at);
    let want = whole(&app, at);
    assert_eq!((app.agent.view().transcript().cursor().0, text(&app)), (0, want[0].clone()), "the first row of the thread");
    for page in 0..6 {
        act(&mut app, "page_down", at);
        let row = app.agent.view().transcript().cursor().0;
        assert_eq!((row, text(&app)), ((page + 1) * 20, want[row].clone()), "the row of the cursor after page down {page}");
        let (shown, start) = screen(&app, at);
        assert_eq!(shown, want[start..start + shown.len()], "the screen after page down {page}");
    }
    assert!(guesses(&app) > 100, "the counts of the items between are guesses still: {}", guesses(&app));
    // CLAUDE-29: a selection from there to the end has the text of the whole render: the rows
    // between get their counts before the text is read.
    act(&mut app, "select", at);
    act(&mut app, "bottom", at);
    let last = want.iter().rposition(|row| !row.trim().is_empty()).expect("a row with text");
    let rows = want[120..=last].iter().map(|row| row.trim_end().trim_start_matches(" › "));
    let text: Vec<&str> = rows.collect();
    let selected = crate::core::app::selection::transcript_text(&mut app);
    assert_eq!(selected.lines().count(), text.len(), "the rows of the selection");
    assert_eq!(selected.lines().collect::<Vec<_>>()[..text.len() - 1], text[..text.len() - 1], "the text of the selection");
}

// VIEW-4, BUDGET-1: a draw after events of the agent that skipped the fit gives the items of its
// window the counts of their render: the screen is the end of the whole render, also when no
// budget counted the new items.
#[test]
fn a_draw_after_events_of_the_agent_shows_the_end_of_the_whole_render() {
    let (mut app, at) = long_app(60);
    let key = crate::core::app::info::key(&app);
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    // Short messages: the window holds several items, and the count of each is a guess.
    for i in 0..12 {
        let (user, text) = if i % 2 == 0 { (true, user_text(i)) } else { (false, format!("Answer {i}.")) };
        crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Replay { key: key.clone(), user, text }), at);
    }
    assert!(app.agent.view().transcript().rows().is_empty(), "the events skipped the fit, which gives the transcript its rows");
    let (shown, _) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(shown, want[want.len() - shown.len()..], "the end of the whole render");
}

// PANES-58, VIEW-4: a view at the end stays at the end when the items of its own window get their
// counts: the first fit of a thread of short messages, whose counts are all guesses, shows the end
// of the whole render.
#[test]
fn a_view_at_the_end_stays_there_when_its_own_items_get_their_counts() {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry(&key);
    (0..80).for_each(|i| th.push(if i % 2 == 0 { Item::User(user_text(i)) } else { Item::Agent(format!("Answer {i}.")) }, at.instant));
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    let (shown, start) = screen(&app, at);
    let want = whole(&app, at);
    assert_eq!(shown, want[want.len() - body(&app).1..], "the end of the whole render");
    tick(&mut app, at);
    assert_eq!(screen(&app, at).1, start, "and the next cycle stays there");
}

// VIEW-1, MSG-4, BUDGET-1 (review R2B-2): a draw with no message changes no sum of the rows that
// the model of the transcript holds, while most counts are guesses: it counts no item, the length
// and the rows of the places stay, also over many frames; the next fit counts on.
#[test]
fn a_draw_with_no_message_leaves_the_sums_of_the_model() {
    let (mut app, at) = long_app(600);
    let mut term = term();
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::PageUp, at);
    let sums = |app: &App| {
        let rows = app.agent.view().transcript().rows();
        let places: Vec<usize> = (0..rows.len()).step_by(97).map(|r| rows.row_of(rows.place_of(r))).collect();
        (rows.len(), rows.guesses(), places, crate::core::app::shown::items_counted())
    };
    let before = sums(&app);
    assert!(before.1 > 400 && app.agent.view().shares_rows(), "most counts are guesses: {}", before.1);
    let (first, start) = screen(&app, at);
    for frame in 0..5 {
        draw(&mut term, &app, At { instant: at.instant + std::time::Duration::from_millis(300 * frame), ..at });
        assert_eq!(sums(&app), before, "frame {frame}");
    }
    assert_eq!(screen(&app, at), (first, start), "and the frames show the same rows");
    // The tail of the thread for the session view settles sums of its own.
    let tail = panel_tail(&app, crate::core::editor::Pass::Front, crate::core::app::info::theme(&app), body(&app).0, at, 3000);
    let after = sums(&app);
    assert_eq!((tail.len(), after.0, &after.2), (3000, before.0, &before.2), "the tail leaves the sums too: it renders items, and the model keeps the rows that it gave them");
    tick(&mut app, at);
    assert!(sums(&app).3 > before.3, "the next fit counts on");
}

/// A thread of `n` replayed messages: each question of the user carries 12 KB of context before
/// it and shows one row; each answer is one row.
fn context_app(n: usize) -> (App, At) {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let context = "The note is not saved yet. Its text:\n".to_string() + &"A line of the note that went with the question as its context.\n".repeat(190);
    for i in 0..n {
        let (user, text) = if i % 2 == 0 { (true, format!("{context}Question: what about part {i}?")) } else { (false, format!("Answer {i}.")) };
        crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Replay { key: key.clone(), user, text }), at);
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
    assert_eq!(screen(&app, at).0, end(&app, at), "the first draw, after events that skipped the fit");
    press(&mut app, KeyCode::Char('x'), at);
    assert_eq!(screen(&app, at).0, end(&app, at), "after a key");
    // The guess of the rows of a replayed question is of its question, not of its context.
    let (guessed, rows) = (app.agent.view().transcript().rows().len(), whole(&app, at).len());
    assert!(guessed < 4 * rows, "{guessed} rows by the guesses, {rows} in the whole render");
    crate::core::app::step::update(&mut app, Msg::Resize { width: 220, height: 48 }, at);
    assert_eq!(screen(&app, at).0, end(&app, at), "after a new width");
    crate::core::app::step::update(&mut app, Msg::Resize { width: 200, height: 48 }, at);
    press(&mut app, KeyCode::Tab, at);
    assert_eq!(screen(&app, at).0, end(&app, at), "with the keys in the transcript after a new width");
}

// VIEW-4 (review W45-4, W45-7): a fit settles the items of its window until none moves, also when
// each round reaches only a few items: guesses of 40 rows for items of one row.
#[test]
fn a_fit_settles_its_window_in_as_many_rounds_as_it_needs() {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry(&key);
    // A link with a long address: 40 rows by its bytes, one row in its render.
    (0..90).for_each(|i| th.push(Item::Agent(format!("[word {i}](https://example.org/{})", "a".repeat(1200))), at.instant));
    super::thread_rows::set_count_bytes(0);
    press(&mut app, KeyCode::Char('x'), at);
    let (shown, _) = screen(&app, at);
    assert_eq!(shown, end(&app, at), "the end of the whole render after one fit");
    assert!(shown.iter().filter(|row| row.starts_with("word")).count() >= 15, "the messages of the screen: {shown:?}");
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
    while app.agent.view().transcript().step_at(app.agent.view().transcript().cursor().0).is_none() {
        act(&mut app, "up", at);
    }
    (app, at)
}

fn cursor_text(app: &App) -> String {
    app.agent.view().transcript().row_text(app.agent.view().transcript().cursor().0)
}

// PANES-56 (review W45-3): `o` opens the step under the cursor and the cursor stays on its line,
// also when the transcript got the keys while most counts were guesses: the rows freeze again
// from the sums of the thread, which have other counts than the frozen ones.
#[test]
fn the_cursor_stays_on_the_step_that_o_opens_while_the_counts_arrive() {
    for counted in [true, false] {
        let (mut app, at) = on_a_run(counted);
        let before = cursor_text(&app);
        assert!(before.contains("read · search · shell"), "the line of a run: {before}");
        press(&mut app, KeyCode::Char('o'), at);
        assert_eq!(cursor_text(&app), before, "all counted at tab: {counted}");
        assert!(screen(&app, at).0.iter().any(|row| row.contains("part_")), "the steps of the run show");
    }
}

// PANES-54 (review W45-3): `bottom` shows the rows that waited and moves the cursor to the last
// row with text; the selection keeps its start, also when the transcript got the keys while most
// counts were guesses.
#[test]
fn bottom_keeps_the_start_of_the_selection_while_the_counts_arrive() {
    let (mut app, at) = long_app(600);
    let key = crate::core::app::info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(guesses(&app) > 300);
    act(&mut app, "page_up", at);
    act(&mut app, "select", at);
    (0..2).for_each(|_| act(&mut app, "up", at));
    let anchor = |app: &App| {
        let tr = app.agent.view().transcript();
        tr.selection().map(|(a, b)| tr.row_text(a.0.max(b.0)))
    };
    let (start, selected) = (anchor(&app), crate::core::app::selection::transcript_text(&mut app));
    (0..40).for_each(|_| tick(&mut app, at));
    crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Text { key, text: "\n\nOne more paragraph.".into() }), at);
    let msg = crate::core::agent::Msg::View(ViewMsg::Refreeze(crate::core::app::Refreeze::End));
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, msg));
    tick(&mut app, at);
    let tr = app.agent.view().transcript();
    let now = tr.selection().map(|(a, _)| tr.row_text(a.0));
    assert_eq!(now, start, "the row of the start of the selection");
    let text = crate::core::app::selection::transcript_text(&mut app);
    assert!(text.starts_with(selected.lines().last().unwrap_or("?")) && text.contains("One more paragraph."), "from the start to the new end: {text}");
}

// PANES-58 (review W45-5): a view away from the end keeps its rows when the theme changes, also in
// a thread with items that went before its first one: a place means the same item in the new sums.
#[test]
fn a_scrolled_view_keeps_its_rows_through_a_new_theme() {
    for fronts in [0, 3] {
        let (mut app, at) = long_app(300);
        let key = crate::core::app::info::key(&app);
        press(&mut app, KeyCode::Char('x'), at);
        for i in 0..fronts {
            crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Session { key: key.clone(), id: format!("earlier-{i}"), resumed: true }), at);
            tick(&mut app, at);
        }
        (0..10).for_each(|_| press(&mut app, KeyCode::PageUp, at));
        let kept = screen(&app, at).0;
        let other = (app.picker.index() + 1) % 2;
        app.picker.update(crate::core::picker::Msg::Show(other));
        tick(&mut app, at);
        assert_eq!(screen(&app, at).0, kept, "{fronts} items in front");
    }
}

/// The items that the cache counted or rendered for the budget of one read of the rows of the
/// thread at the width `w`, which no window asks for.
fn budget_work(app: &App, w: usize, at: At) -> usize {
    work(|| drop(panel_lines(app, crate::core::editor::Pass::Front, crate::core::app::info::theme(app), w, at)))
}

// BUDGET-1 (review W45-7): a read of the rows that got many new items counts no item besides: the
// first read of a long thread, and a batch of a replay. A read after a streamed chunk counts its
// budget, so a stream does not stop the counts.
#[test]
fn a_read_with_many_new_items_counts_none_and_a_stream_counts_on() {
    let (mut app, at) = long_app(400);
    let key = crate::core::app::info::key(&app);
    assert_eq!(budget_work(&app, 90, at), 1, "the first read renders the last item only");
    assert!(budget_work(&app, 90, at) > 3, "the next read counts its budget");
    let th = app.agent.threads_mut().entry(&key);
    (0..65).for_each(|i| th.push(Item::Agent(agent_text(i)), at.instant));
    assert_eq!(budget_work(&app, 90, at), 1, "a read with 65 new items renders the last one only");
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Text { key, text: " more".into(), now: at.instant });
    assert!(budget_work(&app, 90, at) > 3, "a read after a streamed chunk counts its budget");
}

// BUDGET-1 (review W45-7): a read walks a bounded number of items to find the next guess: with
// 1,000 counted items after one guess, the first reads count nothing and a later one counts it.
#[test]
fn the_walk_to_the_next_guess_is_bounded_for_each_read() {
    let (mut app, at) = chat_app();
    let key = crate::core::app::info::key(&app);
    let th = app.agent.threads_mut().entry(&key);
    (0..1000).for_each(|i| th.push(Item::Info(format!("line {i}")), at.instant));
    let t = *crate::core::app::info::theme(&app);
    super::thread_rows::set_count_bytes(0);
    let rows = panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    while rows.settle(2..rows.len()) {}
    assert_eq!(rows.guesses(), 1, "the first item is the guess");
    super::thread_rows::set_count_bytes(super::thread_rows::COUNT_BYTES);
    assert_eq!(panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at).guesses(), 1, "one read walks a part of the counted items");
    let reads = (1..20).find(|_| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at).guesses() == 0);
    assert!(reads.is_some_and(|n| n >= 2), "the guess is counted after some reads: {reads:?}");
}

// BUDGET-1, CLAUDE-6 (review W45-7): the counts go on to the first item after an item went before
// it: no guess stays between the counted items and the items in front.
#[test]
fn the_counts_arrive_after_an_item_went_in_front() {
    let (mut app, at) = long_app(200);
    let key = crate::core::app::info::key(&app);
    let t = *crate::core::app::info::theme(&app);
    assert!(panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at).guesses() > 150);
    for i in 0..3 {
        crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Session { key: key.clone(), id: format!("earlier-{i}"), resumed: true });
        panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    }
    let reads = (0..400).find(|_| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at).guesses() == 0);
    assert!(reads.is_some(), "all counts arrived; {} guesses left", panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at).guesses());
}

// VIEW-1, MSG-4 (review W45-7 and the review of the fix of R2B-2): a draw settles no row that the
// model holds, also when its window holds a guess: the rows of the last fit, and frozen rows. Here
// a message of the view moved the window with no fit after it.
#[test]
fn a_draw_settles_no_rows_that_the_model_holds() {
    for frozen in [false, true] {
        let (mut app, at) = long_app(600);
        super::thread_rows::set_count_bytes(0);
        press(&mut app, KeyCode::Char('x'), at);
        if frozen {
            press(&mut app, KeyCode::Tab, at);
        }
        let far = if frozen { ViewMsg::Key { act: "top", page: 20, now: at.instant } } else { ViewMsg::Scroll { up: true, n: 5000 } };
        crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, crate::core::agent::Msg::View(far)));
        let rows = app.agent.view().transcript().rows().clone();
        let sums = |rows: &crate::core::app::Shown| (rows.len(), (0..rows.len()).step_by(97).map(|r| rows.row_of(rows.place_of(r))).collect::<Vec<_>>());
        let before = sums(&rows);
        screen(&app, at);
        assert_eq!(sums(&rows), before, "frozen rows: {frozen}");
        tick(&mut app, at);
        assert_ne!(sums(app.agent.view().transcript().rows()).0, before.0, "the fit settles the window");
    }
}

// PANES-51, PANES-53, VIEW-4 (the review of the fix of R2B-2): a stream shows while the transcript
// has the keys: as rows that wait below the frozen rows while the chat has the focus, and as rows
// of the thread when the focus is on another pane, with draws only (the events skip the fit).
#[test]
fn a_stream_shows_while_the_transcript_has_the_keys() {
    let (mut app, at) = long_app(60);
    let key = crate::core::app::info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    let stream = |app: &mut App, text: &str| crate::core::app::step::update(app, Msg::Agent(crate::agent::Event::Text { key: key.clone(), text: text.into() }), at);
    let (w, h) = body(&app);
    stream(&mut app, "\n\nFirst new paragraph.");
    let plan = transcript_plan(&app, crate::core::editor::Pass::Front, crate::core::app::info::theme(&app), w, h, at);
    assert!(plan.new >= 2 && !screen(&app, at).0.iter().any(|row| row.contains("First new")), "the rows wait below the frozen rows: {}", plan.new);
    app.focus = Focus::Note;
    tick(&mut app, at);
    assert!(app.agent.view().transcript().on() && screen(&app, at).0.iter().any(|row| row.contains("First new")), "with the focus away the thread shows");
    stream(&mut app, "\n\nSecond new paragraph.");
    assert!(screen(&app, at).0.iter().any(|row| row.contains("Second new")), "and a stream shows with the draw after it: {:#?}", screen(&app, at).0);
}

// PANES-51, VIEW-4 (review W45-8): with the keys in the transcript, the focus goes to the note, as
// when a result of the search opens there, and comes back, as with a click on a chip of the input:
// the counts of the rows arrive meanwhile, also with a stream and its draws, and the cursor and
// the selection are on their text when the chat has the focus again.
#[test]
fn the_cursor_keeps_its_text_while_the_focus_is_away() {
    let (mut app, at) = long_app(600);
    let key = crate::core::app::info::key(&app);
    press(&mut app, KeyCode::Char('x'), at);
    press(&mut app, KeyCode::Tab, at);
    assert!(guesses(&app) > 300);
    (0..8).for_each(|_| act(&mut app, "page_up", at));
    act(&mut app, "select", at);
    (0..3).for_each(|_| act(&mut app, "up", at));
    let (cursor, selected) = (cursor_text(&app), crate::core::app::selection::transcript_text(&mut app));
    app.focus = Focus::Note;
    for cycle in 0..60 {
        tick(&mut app, at);
        assert_eq!(cursor_text(&app), cursor, "cycle {cycle} with the focus away");
        if cycle % 10 == 5 {
            crate::core::app::step::update(&mut app, Msg::Agent(crate::agent::Event::Text { key: key.clone(), text: " more".into() }), at);
            screen(&app, at);
        }
    }
    assert!(app.agent.view().transcript().on() && guesses(&app) < 300, "counts arrived meanwhile: {} guesses", guesses(&app));
    app.focus = Focus::Claude;
    tick(&mut app, at);
    assert_eq!((cursor_text(&app), crate::core::app::selection::transcript_text(&mut app)), (cursor, selected));
}
