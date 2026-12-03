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
fn reference(app: &App, t: &Theme, w: usize, now: At) -> Rows {
    let key = crate::core::app::info::key(app);
    let dim = Style::new().fg(t.dim);
    let th = app.agent.threads.get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some()).expect("a thread");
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
                let (lines, rows) = super::steps::tool_lines(app.agent.view.details(), uses, took.unwrap_or_else(|| now.since(*started)), dim, w);
                out.steps.extend(rows.into_iter().map(|(r, u)| (r + base, i, u)));
                out.lines.extend(lines);
            }
            Item::Blocked(s) => out.lines.extend(markdown::wrap(vec![Span::styled(format!("blocked a shell command: {s}"), dim)], w, "", "")),
            Item::Info(s) => out.lines.push(Line::styled(s.clone(), dim.add_modifier(Modifier::ITALIC))),
            Item::Error(s) => out.lines.extend(markdown::wrap(vec![Span::styled(s.clone(), Style::new().fg(t.del))], w, "", "")),
            Item::Question(a) => out.lines.extend(super::questions::lines(a, t, w)),
        }
        out.lines.push(Line::raw(""));
    }
    out.lines.extend(after_items(app, th, t, w, now));
    out
}

fn assert_same(got: &crate::core::app::Shown, want: &Rows, what: &str) {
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
    panel_lines(&app, &t, 100, at);
    let (_, items, bytes) = work(|| panel_lines(&app, &t, 100, at));
    assert_eq!(items, 0, "nothing changed");
    assert!(bytes < 1024, "a draw with no change hashes no message: {bytes} bytes");
    crate::core::transcript::update(&mut app.agent.threads, Msg::Text { key: k.clone(), text: " more words".into(), now: at.instant });
    let (rows, items, bytes) = work(|| panel_lines(&app, &t, 100, at));
    assert_eq!(items, 1, "only the message of the chunk");
    assert!(bytes < agent_text(200).len() + 1024, "no other item is hashed: {bytes} bytes");
    assert_same(&rows, &reference(&app, &t, 100, at), "after a chunk");
}

// INTER-2, BUDGET-1: a change of the fold of a step renders only its run of tools.
#[test]
fn a_fold_of_a_step_renders_only_its_item() {
    let (mut app, at) = long_app(40);
    let (t, k) = (theme(), key(&app));
    panel_lines(&app, &t, 90, at);
    crate::core::transcript::update(&mut app.agent.threads, Msg::Step { key: k, item: 5, step: Some(1) });
    let (rows, items, _) = work(|| panel_lines(&app, &t, 90, at));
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
    crate::core::transcript::update(&mut app.agent.threads, Msg::Tool { key: k, tool, now: at.instant });
    panel_lines(&app, &t, 90, at);
    let later = At { instant: at.instant + std::time::Duration::from_millis(2600), ..at };
    let (rows, items, _) = work(|| panel_lines(&app, &t, 90, later));
    assert_eq!(items, 1, "only the run that runs");
    assert_same(&rows, &reference(&app, &t, 90, later), "later");
    let (_, items, _) = work(|| panel_lines(&app, &t, 90, later));
    assert_eq!(items, 0, "the same second");
}

// VIEW-6: two apps of one thread of the process keep the rows of their own threads, also with the
// same key and width.
#[test]
fn two_apps_keep_their_own_rows() {
    let (a, at) = long_app(12);
    let (mut b, _) = chat_app();
    let k = key(&b);
    crate::core::transcript::update(&mut b.agent.threads, Msg::Text { key: k, text: "other text".into(), now: at.instant });
    let t = theme();
    for _ in 0..2 {
        assert_same(&panel_lines(&a, &t, 80, at), &reference(&a, &t, 80, at), "the first app");
        assert_same(&panel_lines(&b, &t, 80, at), &reference(&b, &t, 80, at), "the second app");
    }
    let (_, items, _) = work(|| panel_lines(&a, &t, 80, at));
    assert_eq!(items, 0, "the rows of the first app stayed");
}

// VIEW-6, HISTORY-2: a new thread in the place of a key shows its own rows, also when its items
// have the stamps and the number of the items of the thread before it.
#[test]
fn a_new_thread_of_a_key_shows_its_own_rows() {
    let (mut app, at) = chat_app();
    let (t, k) = (theme(), key(&app));
    let text = |text: &str| Msg::Text { key: k.clone(), text: text.into(), now: at.instant };
    crate::core::transcript::update(&mut app.agent.threads, text("the first thread"));
    panel_lines(&app, &t, 80, at);
    crate::core::transcript::update(&mut app.agent.threads, Msg::Fresh { key: k.clone(), keep_queue: false });
    crate::core::transcript::update(&mut app.agent.threads, text("the new thread"));
    let rows = panel_lines(&app, &t, 80, at);
    assert_same(&rows, &reference(&app, &t, 80, at), "the new thread");
    assert!(rows.texts().iter().any(|l| l.contains("the new thread")));
}

// VIEW-6: the cache keeps the rows of the thread that it draws, and of the others only a limit of
// rows, the ones used longest ago out first.
#[test]
fn the_cache_keeps_other_threads_within_a_limit() {
    let (app, at) = long_app(30);
    let t = theme();
    super::thread_rows::set_spare_rows(300);
    for w in (60..=140).step_by(20) {
        panel_lines(&app, &t, w, at);
        let (all, spare) = super::thread_rows::kept_rows();
        assert!(spare <= 300, "{spare} spare rows at width {w}");
        assert!(all > spare, "the rows of the thread of the draw stay");
    }
    let (_, items, _) = work(|| panel_lines(&app, &t, 140, at));
    assert_eq!(items, 0, "the thread of the last draw stayed whole");
    let (_, items, _) = work(|| panel_lines(&app, &t, 60, at));
    assert_eq!(items, 30, "the first width went");
}

/// An event of the agent or of the user in the generated transcripts.
#[derive(Clone, Debug)]
enum Op {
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

fn op() -> impl Strategy<Value = Op> {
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
fn message(op: &Op, key: &str, now: At, len: usize) -> Option<Msg> {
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
            let len = app.agent.threads.get(&k).map_or(0, |t| t.items.len());
            if let Some(msg) = message(op, &k, now, len) {
                crate::core::transcript::update(&mut app.agent.threads, msg);
            }
            match *op {
                Op::Later => now = At { instant: now.instant + std::time::Duration::from_millis(1700), ..now },
                Op::Check(w, t) => shown = (w, t),
                _ => {}
            }
            if app.agent.threads.get(&k).is_none_or(|th| th.items.is_empty() && th.busy.is_none()) {
                continue;
            }
            let (w, t) = (shown.0, &themes[shown.1]);
            assert_same(&panel_lines(&app, t, w, now), &reference(&app, t, w, now), &format!("{ops:?}"));
        }
    }
}

// VIEW-4, VIEW-6, BUDGET-1: a draw of a long thread renders only the messages of the screen and of
// its margin, and copies only the rows of the screen; the first draw too.
#[test]
fn a_draw_renders_only_the_items_of_its_window() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let th = app.agent.threads.entry(&k);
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
