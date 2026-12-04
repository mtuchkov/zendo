//! The rows of a chat thread from the rows of its items in the cache of the view (VIEW-4, VIEW-6,
//! BUDGET-1): the same rows as a render of each item on each walk, and the work of a change only in
//! its item.
use super::probe::{agent_text, chat_app, long_app};
use super::*;
use crate::core::app::{At, Rows, ToolUse};
use crate::core::transcript::{Choice, Msg};
use proptest::prelude::*;

/// The rows of a thread as each walk made them before the cache of the items: each item rendered,
/// with the places in it moved to its first row.
pub(super) fn reference(app: &App, t: &Theme, w: usize, now: At) -> Rows {
    let key = crate::core::app::info::key(app);
    let dim = Style::new().fg(t.dim);
    let th = app.agent.threads().get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some()).expect("a thread");
    let mut out = Rows::default();
    for (i, it) in th.items.iter().enumerate() {
        let base = out.lines.len();
        match it {
            Item::User(s) => {
                let (lines, chips) = user_lines_chips(question_of(s), t, w);
                out.chips.extend(chips.into_iter().map(|(r, x, w, c)| (r + base, x, w, c)));
                out.lines.extend(lines);
            }
            Item::Agent(s) => {
                let (lines, blocks) = agent_blocks(s, t, w);
                out.blocks.extend(blocks.into_iter().map(|(a, z, c)| (a + base, z + base, c)));
                out.lines.extend(lines);
            }
            Item::Tools { uses, started, took } => {
                let (rows, steps) = super::steps::tool_rows(uses, w);
                let time = super::steps::shown_time(took.unwrap_or_else(|| now.since(*started)));
                out.steps.extend(steps.into_iter().map(|(r, u)| (r + base, i, u)));
                out.lines.extend(rows.into_iter().map(|row| row.with_clock(&time).line(t)));
            }
            Item::Blocked(s) => out.lines.extend(markdown::wrap(vec![Span::styled(format!("blocked a shell command: {s}"), dim)], w, "", "")),
            Item::Info(s) => out.lines.push(Line::styled(s.clone(), dim.add_modifier(Modifier::ITALIC))),
            Item::Error(s) => out.lines.extend(markdown::wrap(vec![Span::styled(s.clone(), Style::new().fg(t.del))], w, "", "")),
            Item::Question(a) => out.lines.extend(crate::core::ui::ink::lines(&super::questions::rows(a, w), t)),
        }
        out.lines.push(Line::raw(""));
    }
    out.lines.extend(after_items(app, th, t, w, now));
    out
}

fn assert_same(got: &crate::core::app::Shown, want: &Rows, what: &str) {
    // The counts of all items, which a draw gets in parts.
    while got.settle(0..got.len()) {}
    let got = got.window(0..got.len());
    assert_eq!(got.lines, want.lines, "the lines, {what}");
    assert_eq!(got.blocks, want.blocks, "the blocks, {what}");
    assert_eq!(got.steps, want.steps, "the steps, {what}");
    assert_eq!(got.chips, want.chips, "the chips, {what}");
}

fn theme() -> Theme {
    crate::core::ui::theme::THEMES[0]
}

fn key(app: &App) -> String {
    crate::core::app::info::key(app)
}

/// The work of `f`: the items that the view rendered, and the bytes that the cache hashed.
fn work<R>(f: impl FnOnce() -> R) -> (R, usize, usize) {
    let (items, bytes) = (items_made(), crate::core::ui::bytes_hashed());
    let r = f();
    (r, items_made() - items, crate::core::ui::bytes_hashed() - bytes)
}

// BUDGET-1, VIEW-6: a streamed chunk renders only the message that it changes, and the draw hashes
// no text of another item; a draw with no change renders nothing and hashes no message.
#[test]
fn a_streamed_chunk_renders_only_its_item() {
    let (mut app, at) = long_app(200);
    let (t, k) = (theme(), key(&app));
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at);
    let (_, items, bytes) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at));
    assert_eq!(items, 0, "nothing changed");
    assert!(bytes < 1024, "a draw with no change hashes no message: {bytes} bytes");
    let visited = super::thread_rows::slots_visited();
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at);
    assert_eq!(super::thread_rows::slots_visited() - visited, 0, "a draw with no change visits no item");
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Text { key: k.clone(), text: " more words".into(), now: at.instant });
    let visited = super::thread_rows::slots_visited();
    let (rows, items, bytes) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at));
    assert_eq!(super::thread_rows::slots_visited() - visited, 1, "a chunk visits only its item");
    assert_eq!(items, 1, "only the message of the chunk");
    assert!(bytes < agent_text(200).len() + 1024, "no other item is hashed: {bytes} bytes");
    assert_same(&rows, &reference(&app, &t, 100, at), "after a chunk");
}

// INTER-2, BUDGET-1: a change of the fold of a step renders only its run of tools.
#[test]
fn a_fold_of_a_step_renders_only_its_item() {
    let (mut app, at) = long_app(40);
    let (t, k) = (theme(), key(&app));
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Step { key: k, item: 5, step: Some(1) });
    let (rows, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at));
    assert_eq!(items, 1, "only the run of tools");
    assert!(rows.texts().iter().any(|l| l.contains("▾")), "the step is open");
    assert_same(&rows, &reference(&app, &t, 90, at), "after the fold");
}

// ACT-1, BUDGET-1: the time of a run of tools that runs renders again when its shown seconds change,
// and only that item.
#[test]
fn a_running_step_renders_again_when_its_time_changes() {
    let (mut app, at) = long_app(20);
    let (t, k) = (theme(), key(&app));
    let tool = ToolUse { id: "x".into(), title: "Read a.md".into(), kind: "read".into(), state: crate::agent::ToolState::Running, ..Default::default() };
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Tool { key: k, tool, now: at.instant });
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    let later = At { instant: at.instant + std::time::Duration::from_millis(2600), ..at };
    let (rows, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, later));
    assert_eq!(items, 1, "only the run that runs");
    assert_same(&rows, &reference(&app, &t, 90, later), "later");
    let (_, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, later));
    assert_eq!(items, 0, "the same second");
}

// VIEW-6: two apps of one thread of the process keep the rows of their own threads, also with the
// same key and width.
#[test]
fn two_apps_keep_their_own_rows() {
    let (a, at) = long_app(12);
    let (mut b, _) = chat_app();
    let k = key(&b);
    crate::core::transcript::update(b.agent.threads_mut(), Msg::Text { key: k, text: "other text".into(), now: at.instant });
    let t = theme();
    for _ in 0..2 {
        assert_same(&panel_lines(&a, crate::core::editor::Pass::Front, &t, 80, at), &reference(&a, &t, 80, at), "the first app");
        assert_same(&panel_lines(&b, crate::core::editor::Pass::Front, &t, 80, at), &reference(&b, &t, 80, at), "the second app");
    }
    let (_, items, _) = work(|| panel_lines(&a, crate::core::editor::Pass::Front, &t, 80, at));
    assert_eq!(items, 0, "the rows of the first app stayed");
}

// VIEW-6, HISTORY-2: a new thread in the place of a key shows its own rows, also when its items
// have the stamps and the number of the items of the thread before it.
#[test]
fn a_new_thread_of_a_key_shows_its_own_rows() {
    let (mut app, at) = chat_app();
    let (t, k) = (theme(), key(&app));
    let text = |text: &str| Msg::Text { key: k.clone(), text: text.into(), now: at.instant };
    crate::core::transcript::update(app.agent.threads_mut(), text("the first thread"));
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 80, at);
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Fresh { key: k.clone(), keep_queue: false });
    crate::core::transcript::update(app.agent.threads_mut(), text("the new thread"));
    let rows = panel_lines(&app, crate::core::editor::Pass::Front, &t, 80, at);
    assert_same(&rows, &reference(&app, &t, 80, at), "the new thread");
    assert!(rows.texts().iter().any(|l| l.contains("the new thread")));
}

// VIEW-6: the cache keeps the items of the thread that it draws, and of the other threads and
// widths only a limit of items, the ones used longest ago out first.
#[test]
fn the_cache_keeps_other_threads_within_a_limit() {
    let (app, at) = long_app(30);
    let t = theme();
    super::thread_rows::set_spare_items(70);
    for w in (60..=140).step_by(20) {
        panel_lines(&app, crate::core::editor::Pass::Front, &t, w, at);
        let (all, spare) = super::thread_rows::kept_items();
        assert!(spare <= 70, "{spare} spare items at width {w}");
        assert!(all > spare, "the items of the thread of the draw stay");
    }
    let (_, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 140, at));
    assert_eq!(items, 0, "the thread of the last draw stayed whole");
    let (_, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 60, at));
    assert_eq!(items, 30, "the first width went");
}

/// Draws at the width `w` until the rows of all items of the thread are counted: each draw counts
/// a budget of them.
fn count_all(app: &App, w: usize, at: At) {
    while panel_lines(app, crate::core::editor::Pass::Front, &theme(), w, at).guesses() > 0 {}
}

/// Keys with their fit until the rows of all items of the thread of the chat are counted.
fn count_all_by_keys(app: &mut App, at: At) {
    press(app, ratatui::crossterm::event::KeyCode::Char('x'), at);
    while app.agent.view().transcript().rows().guesses() > 0 {
        press(app, ratatui::crossterm::event::KeyCode::Char('x'), at);
    }
}

/// The rows of the end of the thread at the width `w`, as a draw of 48 rows takes them.
fn draw_end(app: &App, w: usize, at: At) -> Rows {
    let rows = panel_lines(app, crate::core::editor::Pass::Front, &theme(), w, at);
    rows.window(rows.len().saturating_sub(48)..rows.len())
}

// VIEW-6, BUDGET-1 (plan W4.1, in the style of DOC-26): the rows of the items stay within a limit of
// memory beyond the rows of the draw, also the rows of the thread of the draw; an item whose rows
// went keeps their count, so a width that comes back renders only the items of its window, and its
// rows are still the rows of a render of each item.
#[test]
fn a_width_that_comes_back_renders_only_its_window() {
    use crate::core::app::shown_held::{rows_held, set_spare_rows};
    let (app, at) = long_app(400);
    set_spare_rows(300);
    count_all(&app, 100, at);
    for w in [100, 80, 80, 80, 80] {
        draw_end(&app, w, at);
    }
    let (held, used) = rows_held();
    assert!(held <= used + 300, "{held} rows held, {used} of them of the last draws");
    // The bound does not come from the clock of the limit: the rows of the last items, which the
    // draws read, and the limit.
    assert!(held <= 300 + 150, "{held} rows held after draws of 48 rows");
    let (made, styled) = (items_made(), crate::core::app::shown::items_made());
    draw_end(&app, 100, at);
    assert_eq!(items_made() - made, 0, "the counts of the rows of the width stayed");
    assert!(crate::core::app::shown::items_made() - styled <= 4, "the items of the window: {}", crate::core::app::shown::items_made() - styled);
    let t = theme();
    assert_same(&panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at), &reference(&app, &t, 100, at), "after the rows went");
}

// BUDGET-1, VIEW-4: the items that the last fit and the last draw read keep their rows, also an
// item with more rows than the limit: no cycle of a key and a draw renders it again.
#[test]
fn an_item_over_the_limit_keeps_its_rows_in_the_window() {
    let (mut app, at) = long_app(20);
    let k = key(&app);
    crate::core::app::shown_held::set_spare_rows(300);
    let big = format!("Here:\n\n```rust\n{}```\n\nDone.", (0..700).map(|i| format!("let v{i} = f({i});\n")).collect::<String>());
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Item { key: k.clone(), item: Item::Agent(big), now: at.instant });
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Item { key: k.clone(), item: Item::Info("last".into()), now: at.instant });
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    count_all_by_keys(&mut app, at);
    super::probe::draw(&mut term, &app, at);
    for cycle in 0..6 {
        let styled = crate::core::app::shown::items_made();
        press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'), at);
        super::probe::draw(&mut term, &app, at);
        assert_eq!(crate::core::app::shown::items_made() - styled, 0, "cycle {cycle} renders no item");
    }
    let (held, _) = crate::core::app::shown_held::rows_held();
    assert!((700..700 + 300 + 100).contains(&held), "the item of the window and the limit: {held} rows");
}

// PANES-51, TERM-1, BUDGET-1: while the transcript has the keys, an event of the agent leaves it its
// rows: the cursor, the selection and the shell block under the cursor stay for the draw after it.
#[test]
fn an_event_of_the_agent_leaves_the_rows_of_a_transcript_with_the_keys() {
    use ratatui::crossterm::event::KeyCode;
    let (mut app, at) = long_app(12);
    let k = key(&app);
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Item { key: k.clone(), item: Item::Agent("Run:\n\n```sh\nls -la\n```\n\nDone.".into()), now: at.instant });
    press(&mut app, KeyCode::Tab, at);
    assert!(app.agent.view().transcript().on(), "the transcript has the keys");
    let row = app.agent.view().transcript().rows().texts().iter().rposition(|l| l.contains("ls -la")).expect("a shell block");
    let place = crate::core::agent::Msg::View(crate::core::app::ViewMsg::Place { row, col: 4 });
    crate::core::app::step::run(&mut app, |a, c| crate::core::app::events::agent_msg(a, c, place));
    press(&mut app, KeyCode::Char('v'), at);
    let before = (app.agent.view().transcript().rows().len(), app.agent.view().transcript().cursor(), app.agent.view().transcript().selection());
    assert!(app.agent.view().transcript().block().is_some_and(|c| c.contains("ls -la")), "the cursor is in the block");
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(crate::agent::Event::Text { key: k, text: " more".into() }), at);
    let tr = app.agent.view().transcript();
    assert_eq!((tr.rows().len(), tr.cursor(), tr.selection()), before, "the rows, the cursor and the selection stay");
    assert!(tr.block().is_some_and(|c| c.contains("ls -la")), "the block under the cursor stays");
    assert_eq!(tr.row_text(row), tr.rows().text(row).unwrap_or_default());
    assert!(tr.row_text(row).contains("ls -la"), "the row of the cursor has its text");
}

// HANDOFF-1: the tail of the rows, which the session view shows while the chat answers, is the end
// of the rows of the thread, with the status line after the items.
#[test]
fn the_tail_is_the_end_of_the_rows() {
    let (mut app, at) = long_app(40);
    let k = key(&app);
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Send { key: k.clone(), out: crate::core::app::Outgoing { question: "q".into(), text: String::new(), attach: Vec::new(), sent: None, command: false, n: 1, fresh: false }, known: None, now: at.instant });
    let t = theme();
    count_all(&app, 70, at);
    let rows = panel_lines(&app, crate::core::editor::Pass::Front, &t, 70, at);
    let all = rows.window(0..rows.len()).lines;
    for n in [0, 1, 2, 3, 5, 13, 48, 200, all.len(), all.len() + 9] {
        assert_eq!(panel_tail(&app, crate::core::editor::Pass::Front, &t, 70, at, n), all[all.len().saturating_sub(n)..].to_vec(), "the last {n} rows");
    }
    // At a width whose counts are guesses, the tail gives its items the counts of their render.
    super::thread_rows::set_count_bytes(0);
    let all = reference(&app, &t, 50, at).lines;
    assert_eq!(panel_tail(&app, crate::core::editor::Pass::Front, &t, 50, at, 300), all[all.len() - 300..].to_vec(), "the last 300 rows at a new width");
}

// VIEW-6: a cache that saw the thread before more changes than the log keeps still renders an
// early item that changed.
#[test]
fn a_stamp_older_than_the_log_renders_an_early_change() {
    let (mut app, at) = long_app(40);
    let (t, k) = (theme(), key(&app));
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Step { key: k.clone(), item: 1, step: Some(1) });
    for i in 0..crate::core::shared::items::CHANGES + 76 {
        crate::core::transcript::update(app.agent.threads_mut(), Msg::Item { key: k.clone(), item: Item::Info(format!("note {i}")), now: at.instant });
    }
    assert_same(&panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at), &reference(&app, &t, 90, at), "a change older than the log");
}

// VIEW-6, BUDGET-1: a message of the agent that starts with front matter has the rows of its render:
// a long line of the front matter wraps by its pieces in the count too.
#[test]
fn a_message_with_front_matter_has_the_rows_of_its_render() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let text = "---\n¯\\_(ツ)_/¯ 2026-11-18 - longerwordthatwraps ¯\\_(ツ)_/¯ 2026-11-18 quoted `code` note: longerwordthatwraps a.b.c ¯\\_(ツ)_/¯ 'single' longerwordthatwraps status: (a)\n---\nText after.";
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Item { key: k.clone(), item: Item::Agent(text.into()), now: at.instant });
    crate::core::transcript::update(app.agent.threads_mut(), crate::core::transcript::Msg::Item { key: k.clone(), item: Item::Info("the last item".into()), now: at.instant });
    let t = *crate::core::app::info::theme(&app);
    assert_same(&panel_lines(&app, crate::core::editor::Pass::Front, &t, 84, at), &reference(&app, &t, 84, at), "a message with front matter");
}

// BUDGET-1: a streamed chunk renders its message once, when it changes: the draw finds it made.
#[test]
fn a_streamed_chunk_renders_its_message_once() {
    let (mut app, at) = long_app(50);
    let k = key(&app);
    count_all(&app, 100, at);
    draw_end(&app, 100, at);
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Text { key: k, text: " more words".into(), now: at.instant });
    let styled = crate::core::app::shown::items_made();
    let rows = panel_lines(&app, crate::core::editor::Pass::Front, &theme(), 100, at);
    assert_eq!(crate::core::app::shown::items_made() - styled, 1, "the message renders at its change");
    rows.window(rows.len().saturating_sub(48)..rows.len());
    assert_eq!(crate::core::app::shown::items_made() - styled, 1, "and not again for the draw");
}

pub(super) fn press(app: &mut App, code: ratatui::crossterm::event::KeyCode, at: At) {
    let key = ratatui::crossterm::event::KeyEvent::new(code, ratatui::crossterm::event::KeyModifiers::NONE);
    crate::core::app::step::update(app, crate::core::app::Msg::Key(key), at);
}

// BUDGET-1: an event of the agent changes the list of the rows of the items in place while no view
// freezes it: the draw after it copies no list of all items.
#[test]
fn an_event_of_the_agent_copies_no_list_of_items() {
    let (mut app, at) = long_app(300);
    let k = key(&app);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'), at);
    super::probe::draw(&mut term, &app, at);
    let copied = crate::core::app::shown_held::items_frozen();
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Agent(crate::agent::Event::Text { key: k, text: " more".into() }), at);
    super::probe::draw(&mut term, &app, at);
    assert_eq!(crate::core::app::shown_held::items_frozen() - copied, 0, "no copy of the list of the items");
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('y'), at);
    assert!(!app.agent.view().transcript().rows().is_empty(), "the fit of the next key gives the rows back");
}

// VIEW-4, BUDGET-1: `update` renders the items of the screen and of its margin before the draw: the
// draw renders no item, also after a page up.
#[test]
fn update_renders_the_window_before_the_draw() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let th = app.agent.threads_mut().entry(&k);
    (0..300).for_each(|i| th.push(Item::Agent(agent_text(i)), at.instant));
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    for code in [ratatui::crossterm::event::KeyCode::Char('x'), ratatui::crossterm::event::KeyCode::PageUp, ratatui::crossterm::event::KeyCode::PageUp] {
        press(&mut app, code, at);
        let styled = crate::core::app::shown::items_made();
        super::probe::draw(&mut term, &app, at);
        assert_eq!(crate::core::app::shown::items_made() - styled, 0, "the draw after {code:?} renders no item");
    }
}

/// An event of the agent or of the user in the generated transcripts.
#[derive(Clone, Debug)]
pub(super) enum Op {
    Text(usize),
    User(usize),
    Send(usize),
    Tool(u8, bool),
    Note(u8),
    Question,
    Choose,
    Replay(bool, usize),
    Resumed,
    Step(usize, Option<usize>),
    TurnEnd,
    Later,
    Check(usize, usize),
}

const TEXTS: [&str; 7] = [
    "Hello **world**, this is a line that is long enough to wrap at a narrow width of the pane.",
    "\n- one\n- two with `code`\n",
    "\n```sh\nls -la\n```\n",
    "\n| a | b |\n| - | - |\n| 1 | 2 |\n",
    " more",
    "why ⟦src/a.rs⟧ and ⟦↩ a chip from the chat⟧ here",
    "Context\nQuestion: what is it?",
];

pub(super) fn op() -> impl Strategy<Value = Op> {
    let text = 0..TEXTS.len();
    prop_oneof![
        4 => text.clone().prop_map(Op::Text),
        1 => text.clone().prop_map(Op::User),
        1 => text.clone().prop_map(Op::Send),
        3 => (0u8..6, any::<bool>()).prop_map(|(id, done)| Op::Tool(id, done)),
        1 => (0u8..3).prop_map(Op::Note),
        1 => Just(Op::Question),
        1 => Just(Op::Choose),
        1 => (any::<bool>(), text).prop_map(|(user, k)| Op::Replay(user, k)),
        1 => Just(Op::Resumed),
        1 => (0usize..40, proptest::option::of(0usize..3)).prop_map(|(i, s)| Op::Step(i, s)),
        1 => Just(Op::TurnEnd),
        1 => Just(Op::Later),
        3 => (20usize..120, 0usize..2).prop_map(|(w, t)| Op::Check(w, t)),
    ]
}

/// The message of the transcript of `op` in the thread `key`.
pub(super) fn message(op: &Op, key: &str, now: At, len: usize) -> Option<Msg> {
    let key = key.to_string();
    let text = |k: usize| TEXTS[k].to_string();
    let out = |k: usize| crate::core::app::Outgoing { question: text(k), text: text(k), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false };
    let state = |done: bool| if done { crate::agent::ToolState::Done } else { crate::agent::ToolState::Running };
    let ask = || crate::core::app::Ask::new(1, vec![crate::agent::Question { field: "f".into(), text: "Which?".into(), choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())], many: false, other: None }]);
    let note = |n: u8| [Item::Blocked("rm -rf /".into()), Item::Info("stopped".into()), Item::Error("the agent failed".into())][n as usize].clone();
    Some(match *op {
        Op::Text(k) => Msg::Text { key, text: text(k), now: now.instant },
        Op::User(k) => Msg::User { key, text: text(k), now: now.instant },
        Op::Send(k) => Msg::Send { key, out: out(k), known: None, now: now.instant },
        Op::Tool(id, done) => Msg::Tool { key, tool: ToolUse { id: format!("t{id}"), title: format!("Read f{id}.md"), kind: "read".into(), state: state(done), ..Default::default() }, now: now.instant },
        Op::Note(n) => Msg::Item { key, item: note(n), now: now.instant },
        Op::Question => Msg::Item { key, item: Item::Question(Box::new(ask())), now: now.instant },
        Op::Choose => Msg::Choose { key, choice: Choice::Down },
        Op::Replay(user, k) => Msg::Replay { key, user, text: text(k) },
        Op::Resumed => Msg::Session { key, id: "s".into(), resumed: true },
        Op::Step(i, step) => Msg::Step { key, item: i % len.max(1), step },
        Op::TurnEnd => Msg::TurnEnd { key, stop: "end_turn".into(), held: false, now },
        Op::Later | Op::Check(..) => return None,
    })
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries others.
    #![proptest_config(ProptestConfig {
        cases: 48,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // VIEW-6, BUDGET-1: for any events of the agent and of the user, the rows from the rows of the
    // items in the cache are, after each event, the rows of a render of each item: the lines, the
    // shell blocks, the steps and the chips, at each width and theme.
    #[test]
    fn the_rows_of_the_items_are_the_rows_of_a_walk(ops in proptest::collection::vec(op(), 1..40)) {
        let (mut app, mut now) = chat_app();
        let k = key(&app);
        let (themes, mut shown) = (crate::core::ui::theme::THEMES, (70, 0));
        for op in &ops {
            let len = app.agent.threads().get(&k).map_or(0, |t| t.items.len());
            if let Some(msg) = message(op, &k, now, len) {
                crate::core::transcript::update(app.agent.threads_mut(), msg);
            }
            match *op {
                Op::Later => now = At { instant: now.instant + std::time::Duration::from_millis(1700), ..now },
                Op::Check(w, t) => shown = (w, t),
                _ => {}
            }
            if app.agent.threads().get(&k).is_none_or(|th| th.items.is_empty() && th.busy.is_none()) {
                continue;
            }
            let (w, t) = (shown.0, &themes[shown.1]);
            assert_same(&panel_lines(&app, crate::core::editor::Pass::Front, t, w, now), &reference(&app, t, w, now), &format!("{ops:?}"));
        }
    }
}

// VIEW-4, VIEW-6, BUDGET-1: a draw of a long thread renders only the messages of the screen and of
// its margin, and copies only the rows of the screen; the first draw too.
#[test]
fn a_draw_renders_only_the_items_of_its_window() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let th = app.agent.threads_mut().entry(&k);
    (0..1000).for_each(|i| th.push(Item::Agent(agent_text(i)), at.instant));
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 48)).expect("a terminal");
    let (made, copied) = (crate::core::app::shown::items_made(), crate::core::app::shown::rows_copied());
    super::probe::draw(&mut term, &app, at);
    let (made, copied) = (crate::core::app::shown::items_made() - made, crate::core::app::shown::rows_copied() - copied);
    assert!(made <= 6, "the messages of three screens at most: {made}");
    assert!(copied <= 48, "the rows of the screen: {copied}");
    let screen: String = term.backend().buffer().content().iter().map(|c| c.symbol()).collect();
    assert!(screen.contains("offset; // step 11"), "the end of the last message shows");
}

// BUDGET-1, VIEW-6, CLAUDE-6, ACT-1: in a long thread, a tool call, its result, the end of the turn,
// a resumed session that goes before the first item, and a replay before the question that waits
// each visit and render only their items in the cache of the view; the rows are the rows of a walk.
#[test]
fn an_event_of_the_agent_visits_only_its_items() {
    let (mut app, at) = long_app(300);
    let (t, k) = (theme(), key(&app));
    let tool = |state| ToolUse { id: "x".into(), title: "Run tests".into(), kind: "execute".into(), state, ..Default::default() };
    let out = crate::core::app::Outgoing { question: "next".into(), text: "next".into(), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false };
    let events = [
        ("a tool call", Msg::Tool { key: k.clone(), tool: tool(crate::agent::ToolState::Running), now: at.instant }),
        ("its result", Msg::Tool { key: k.clone(), tool: tool(crate::agent::ToolState::Done), now: at.instant }),
        ("the end of the turn", Msg::TurnEnd { key: k.clone(), stop: "end_turn".into(), held: false, now: at }),
        ("a resumed session", Msg::Session { key: k.clone(), id: "s".into(), resumed: true }),
        ("a question of the user", Msg::Send { key: k.clone(), out, known: None, now: at.instant }),
        ("a replay before it", Msg::Replay { key: k.clone(), user: false, text: "earlier".into() }),
    ];
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at);
    for (what, msg) in events {
        crate::core::transcript::update(app.agent.threads_mut(), msg);
        let (visited, walked) = (super::thread_rows::slots_visited(), crate::core::shared::items::items_walked());
        let (rows, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at));
        let (visited, walked) = (super::thread_rows::slots_visited() - visited, crate::core::shared::items::items_walked() - walked);
        assert!(visited <= 2 && walked <= 2 && items <= 2, "{what}: {visited} slots visited, {walked} items walked, {items} items rendered");
        assert_same(&rows, &reference(&app, &t, 100, at), what);
    }
}

// ACT-1, CLAUDE-6, BUDGET-1: the time of a run of tools that runs still renders again when its
// seconds change after a resumed session went before the first item, and only that item.
#[test]
fn a_running_step_keeps_its_time_after_a_resumed_session() {
    let (mut app, at) = long_app(20);
    let (t, k) = (theme(), key(&app));
    let tool = ToolUse { id: "x".into(), title: "Read a.md".into(), kind: "read".into(), state: crate::agent::ToolState::Running, ..Default::default() };
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Tool { key: k.clone(), tool, now: at.instant });
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Session { key: k, id: "s".into(), resumed: true });
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, at);
    let later = At { instant: at.instant + std::time::Duration::from_millis(2600), ..at };
    let (rows, items, _) = work(|| panel_lines(&app, crate::core::editor::Pass::Front, &t, 90, later));
    assert_eq!(items, 1, "only the run that runs");
    assert_same(&rows, &reference(&app, &t, 90, later), "later");
}

// BUDGET-1, ACT-1: the status line of a turn that runs names its last step that has not ended, and a
// draw of a long turn with no change walks no item of it.
#[test]
fn the_status_line_of_a_long_turn_walks_no_items() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let out = crate::core::app::Outgoing { question: "next".into(), text: "next".into(), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false };
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Send { key: k.clone(), out, known: None, now: at.instant });
    let tool = ToolUse { id: "x".into(), title: "Read a.md".into(), kind: "read".into(), state: crate::agent::ToolState::Running, ..Default::default() };
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Tool { key: k, tool, now: at.instant });
    let k = key(&app);
    let th = app.agent.threads_mut().entry(&k);
    (0..2000).for_each(|i| th.push(if i % 2 == 0 { super::probe::tools(i, at.instant) } else { Item::Agent(format!("a{i}")) }, at.instant));
    let t = theme();
    panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at);
    let walked = crate::core::shared::items::items_walked();
    let rows = panel_lines(&app, crate::core::editor::Pass::Front, &t, 100, at);
    assert!(crate::core::shared::items::items_walked() - walked <= 2, "a draw with no change walked {} items", crate::core::shared::items::items_walked() - walked);
    assert!(rows.texts().iter().any(|l| l.contains("reading Read a.md")), "the step that runs: {:?}", rows.texts().last());
}

// ACT-1: in a run with two steps that run, the status line names the last one; when it ends, the
// one before it.
#[test]
fn the_status_line_names_the_last_step_that_runs() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let out = crate::core::app::Outgoing { question: "next".into(), text: "next".into(), attach: Vec::new(), sent: None, command: false, n: 0, fresh: false };
    crate::core::transcript::update(app.agent.threads_mut(), Msg::Send { key: k.clone(), out, known: None, now: at.instant });
    let tool = |id: &str, title: &str, state| Msg::Tool { key: k.clone(), tool: ToolUse { id: id.into(), title: title.into(), kind: "read".into(), state, ..Default::default() }, now: at.instant };
    crate::core::transcript::update(app.agent.threads_mut(), tool("1", "Read a.md", crate::agent::ToolState::Running));
    crate::core::transcript::update(app.agent.threads_mut(), tool("2", "Read b.md", crate::agent::ToolState::Running));
    let status = |app: &App| panel_lines(app, crate::core::editor::Pass::Front, &theme(), 100, at).texts().into_iter().rfind(|l| l.contains("reading")).unwrap_or_default();
    assert!(status(&app).contains("reading Read b.md"), "the last step that runs: {}", status(&app));
    crate::core::transcript::update(app.agent.threads_mut(), tool("2", "", crate::agent::ToolState::Done));
    assert!(status(&app).contains("reading Read a.md"), "the step before it: {}", status(&app));
}

// VIEW-1, ACT-1 (the review of the fix of R2B-2): while the model holds the sums of the rows, a
// draw shows the new time of a step that runs only in the rows that the step has: a render with
// another count of rows waits for the next read of `update`, and the sums stay.
#[test]
fn a_quiet_draw_shows_the_time_of_a_step_only_in_its_rows() {
    use crate::core::app::{ItemRows, Part};
    let now = crate::runtime::clock::now();
    let later = At { instant: now.instant + std::time::Duration::from_secs(5), ..now };
    let mut items = crate::core::shared::Items::new(77);
    items.push(Item::Agent("before".into()));
    items.push(Item::Tools { uses: vec![ToolUse { id: "t".into(), title: "Run".into(), kind: "execute".into(), ..Default::default() }], started: now.instant, took: None });
    items.push(Item::Agent("after".into()));
    let t = theme();
    let rows = std::rc::Rc::new(std::cell::Cell::new(2usize));
    let read = |at: At, quiet: bool| {
        let of = super::thread_rows::Of { app: 4_500_001, thread: "clock", width: 60, theme: &t, now: at, quiet };
        let n = rows.clone();
        let make = move |it: &std::rc::Rc<Item>, _: bool| {
            let (n, text) = (n.get(), format!("{} at {:?}", if matches!(**it, Item::Tools { .. }) { "run" } else { "text" }, at.since(now.instant).as_secs()));
            Part::made(move || ItemRows { lines: vec![Line::raw(text.clone()); n], ..Default::default() })
        };
        super::thread_rows::with_rows(&of, &items, make, |r| r.shown(Vec::new()))
    };
    let shown = read(now, false);
    assert_eq!((shown.len(), shown.text(3).as_deref()), (9, Some("run at 0")));
    let quiet = read(later, true);
    assert_eq!((quiet.len(), quiet.text(3).as_deref()), (9, Some("run at 5")), "the same rows show the time of now");
    rows.set(3);
    let later = At { instant: later.instant + std::time::Duration::from_secs(5), ..later };
    let quiet = read(later, true);
    assert_eq!((quiet.len(), quiet.text(3).as_deref()), (9, Some("run at 5")), "a render of another count waits: the sums stay");
    let loud = read(later, false);
    assert_eq!((loud.len(), loud.text(3).as_deref()), (10, Some("run at 10")), "the next read of `update` shows it");
}
