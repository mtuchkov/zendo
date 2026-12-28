//! The rows of a chat thread from the laid rows of its model (MODEL-7, VIEW-4, VIEW-6): the same
//! rows as a render of each item, the time of a run at the read, the rows that the cursor and the
//! session view read.
use super::probe::{agent_text, chat_app, long_app};
use super::{
    App, Item, Line, Theme, agent_blocks, panel_tail, question_of, thread_after, user_lines_chips,
};
use crate::core::agent::conversation::transcript::Choice;
use crate::core::agent::conversation::transcript::Msg;
use crate::core::agent::conversation::transcript::Shown;
use crate::core::agent::conversation::transcript::lay::questions;
use crate::core::agent::conversation::transcript::lay::steps::{shown_time, tool_rows};
use crate::core::agent::support;
use crate::core::app::new::tests::agent_in;
use crate::core::app::query;
use crate::core::app::{At, Outgoing, ToolUse, after, events, info, step};
use crate::core::shared::agent as crate_agent;
use crate::core::shared::agent::{Block, ToolState};
use crate::core::shared::ink::Rows;
use crate::core::shared::items::CHANGES;
use crate::core::shared::read_place;
use crate::core::shared::{ink, theme as ui_theme};
use crate::core::{agent as core_agent, app};
use crate::keys;
use crate::keys::{KeyEvent, KeyModifiers};
use crate::text::decor::Decor;
use crate::text::{decor, markdown};
use proptest::option;
use proptest::prelude::{Just, Strategy, any, prop_oneof};
use ratatui::style::Modifier;
use ratatui::style::Style;
use ratatui::text::Span;
use std::sync::Mutex;
use std::time::Duration;
use zendo_test_support::testing::screen::test_terminal;

/// The rows of a thread as a full render of each item makes them: each item rendered,
/// with the places in it moved to its first row.
pub(super) fn reference(app: &App, t: &Theme, w: usize, now: At) -> Rows {
    reference_from(app, t, w, now, 0)
}

/// The same from the item `from` on: each item renders alone, so these rows are the end of the
/// whole render, with the places in rows from the first row of the item `from`.
pub(super) fn reference_from(app: &App, t: &Theme, w: usize, now: At, from: usize) -> Rows {
    let key = info::key(app);
    let dim = Style::new().fg(t.dim);
    let th = query::agent(app)
        .threads()
        .get(&key)
        .filter(|th| !th.items.is_empty() || th.busy.is_some())
        .expect("a thread");
    let mut out = Rows::default();
    for (i, it) in th.items.iter().enumerate().skip(from) {
        let base = out.lines.len();
        match it {
            Item::User(s) => {
                let (lines, chips) = user_lines_chips(question_of(s), t, w);
                out.chips
                    .extend(chips.into_iter().map(|(r, x, w, c)| (r + base, x, w, c)));
                out.lines.extend(lines);
            }
            Item::Agent(s) => {
                let (lines, blocks) = agent_blocks(s, t, w);
                out.blocks
                    .extend(blocks.into_iter().map(|(a, z, c)| (a + base, z + base, c)));
                out.lines.extend(lines);
            }
            Item::Tools {
                uses,
                started,
                took,
            } => {
                let (rows, steps) = tool_rows(uses, w);
                let time = shown_time(took.unwrap_or_else(|| now.since(*started)));
                out.steps
                    .extend(steps.into_iter().map(|(r, u)| (r + base, i, u)));
                out.lines
                    .extend(rows.into_iter().map(|row| row.with_clock(&time).line(t)));
            }
            Item::Blocked(why, s) => out.lines.extend(markdown::wrap(
                vec![Span::styled(blocked_text(*why, s), dim)],
                w,
                "",
                "",
            )),
            Item::Info(s) => out
                .lines
                .push(Line::styled(s.clone(), dim.add_modifier(Modifier::ITALIC))),
            Item::Error(s) => out.lines.extend(markdown::wrap(
                vec![Span::styled(s.clone(), Style::new().fg(t.del))],
                w,
                "",
                "",
            )),
            Item::Question(a) => out.lines.extend(ink::lines(&questions::rows(a, w), t)),
        }
        out.lines.push(Line::raw(""));
    }
    out.lines
        .extend(thread_after(app, read_place::Pass::Front, t, w, now));
    out
}

/// The rows of the items of the thread `key` of `app` in its model at the width `w`, all of them
/// laid, in the colors of `t`, with the time of a run at `now`, and the rows after them.
pub(super) fn model_rows(app: &mut App, t: &Theme, w: usize, now: At) -> Rows {
    let k = key(app);
    support::transcript(
        agent_in(app),
        Msg::Fit {
            key: k.clone(),
            width: w,
        },
        now,
    );
    while query::agent(app)
        .threads()
        .get(&k)
        .is_some_and(|th| th.laid().counts_left())
    {
        support::transcript(
            agent_in(app),
            Msg::Fit {
                key: k.clone(),
                width: w,
            },
            now,
        );
    }
    support::transcript(
        agent_in(app),
        Msg::Settle {
            key: k.clone(),
            rows: 0..usize::MAX,
        },
        now,
    );
    let facts = after::facts(app, read_place::Pass::Front);
    agent_in(app).update(core_agent::Msg::lay_tail(k.clone(), w, facts), now);
    let rows = query::agent(app).chat_tail(&k, now);
    let decor = decor_of(&rows);
    let rows = rows.lit(&decor);
    rows.window(0..rows.len(), |row| row.line(t))
}

/// The cache of the view with the highlight of the code of each message of `rows`, as the runtime
/// fills it from the asks of the frames (DOC-3, ASYNC-4).
pub(super) fn decor_of(rows: &Shown) -> Decor {
    let decor = Mutex::new(Decor::default());
    rows.asks(0..rows.len()).iter().for_each(|ask| {
        let _ = decor::fill(&decor, ask);
    });
    decor.into_inner().unwrap_or_default()
}

pub(super) fn assert_same(got: &Rows, want: &Rows, what: &str) {
    assert_eq!(got.lines, want.lines, "the lines, {what}");
    assert_eq!(got.blocks, want.blocks, "the blocks, {what}");
    assert_eq!(got.steps, want.steps, "the steps, {what}");
    assert_eq!(got.chips, want.chips, "the chips, {what}");
}

fn theme() -> Theme {
    ui_theme::THEMES[0]
}

fn key(app: &App) -> String {
    info::key(app)
}

// ACT-1, MODEL-7, VIEW-1: the time of a run of tools that runs shows at each read in the place of
// its clock, the time of now, also after a resumed session went before the first item; the model
// lays nothing for it and holds no time.
#[test]
fn a_running_step_shows_the_time_of_now() {
    let (mut app, at) = long_app(30);
    let (t, k) = (theme(), key(&app));
    let tool = ToolUse {
        id: "x".into(),
        title: "Run".into(),
        kind: "execute".into(),
        state: ToolState::Running,
        ..Default::default()
    };
    support::transcript(
        agent_in(&mut app),
        Msg::Tool {
            key: k.clone(),
            tool,
        },
        at,
    );
    model_rows(&mut app, &t, 90, at);
    let th = &query::agent(&app).threads()[&k];
    let (run, work) = (th.items.len() - 1, th.laid().work());
    let text = |secs: u64| {
        Shown::new(
            th.laid(),
            &th.items,
            &[],
            Some(At {
                instant: at.instant + Duration::from_secs(secs),
                ..at
            }),
        )
        .text(th.laid().first(run))
    };
    assert_eq!(
        (text(0).as_deref(), text(4).as_deref()),
        (Some("shell · 0 s"), Some("shell · 4 s"))
    );
    assert_eq!(th.laid().work(), work, "a read lays nothing");
    support::transcript(
        agent_in(&mut app),
        Msg::Session {
            key: k.clone(),
            id: "s".into(),
            resumed: true,
        },
        at,
    );
    let later = At {
        instant: at.instant + Duration::from_secs(9),
        ..at
    };
    assert_same(
        &model_rows(&mut app, &t, 90, later),
        &reference(&app, &t, 90, later),
        "after a resumed session",
    );
}

// VIEW-6: two apps of one thread of the process keep the rows of their own threads, also with the
// same key and width.
#[test]
fn two_apps_keep_their_own_rows() {
    let (mut a, at) = long_app(12);
    let (mut b, _) = chat_app();
    let k = key(&b);
    support::transcript(
        agent_in(&mut b),
        Msg::Text {
            key: k,
            text: "other text".into(),
        },
        at,
    );
    let t = theme();
    for _ in 0..2 {
        assert_same(
            &model_rows(&mut a, &t, 80, at),
            &reference(&a, &t, 80, at),
            "the first app",
        );
        assert_same(
            &model_rows(&mut b, &t, 80, at),
            &reference(&b, &t, 80, at),
            "the second app",
        );
    }
}

// VIEW-6, HISTORY-2: a new thread in the place of a key shows its own rows, also when its items
// have the stamps and the number of the items of the thread before it.
#[test]
fn a_new_thread_of_a_key_shows_its_own_rows() {
    let (mut app, at) = chat_app();
    let (t, k) = (theme(), key(&app));
    let text = |text: &str| Msg::Text {
        key: k.clone(),
        text: text.into(),
    };
    support::transcript(agent_in(&mut app), text("the first thread"), at);
    model_rows(&mut app, &t, 80, at);
    support::transcript(
        agent_in(&mut app),
        Msg::Fresh {
            key: k.clone(),
            keep_queue: false,
        },
        at,
    );
    support::transcript(agent_in(&mut app), text("the new thread"), at);
    let rows = model_rows(&mut app, &t, 80, at);
    assert_same(&rows, &reference(&app, &t, 80, at), "the new thread");
    assert!(
        rows.lines
            .iter()
            .any(|l| l.to_string().contains("the new thread"))
    );
}

// PANES-51, TERM-1, BUDGET-1: while the transcript has the keys, an event of the agent leaves it its
// rows: the cursor, the selection and the shell block under the cursor stay for the draw after it.
#[test]
fn an_event_of_the_agent_leaves_the_rows_of_a_transcript_with_the_keys() {
    use crate::keys::KeyCode;
    let (mut app, at) = long_app(12);
    let k = key(&app);
    support::transcript(
        agent_in(&mut app),
        Msg::Item {
            key: k.clone(),
            item: Item::Agent("Run:\n\n```sh\nls -la\n```\n\nDone.".into()),
        },
        at,
    );
    press(&mut app, KeyCode::Tab, at);
    assert!(
        query::agent(&app).transcript_on(),
        "the transcript has the keys"
    );
    let row = support::chat_view(query::agent(&app))
        .rows(query::agent(&app).threads())
        .texts()
        .iter()
        .rposition(|l| l.contains("ls -la"))
        .expect("a shell block");
    let place = core_agent::Msg::view_place(row, 4);
    step::run(&mut app, |a, c| events::agent_msg(a, c, place));
    press(&mut app, KeyCode::Char('v'), at);
    let state = |app: &App| {
        let agent = query::agent(app);
        (
            agent.transcript_rows(),
            agent.transcript_cursor(),
            agent.transcript_selection(),
            agent.transcript_block(),
            agent.transcript_row(row),
        )
    };
    let before = state(&app);
    assert!(
        before.3.as_ref().is_some_and(|c| c.contains("ls -la")),
        "the cursor is in the block"
    );
    step::update(
        &mut app,
        app::Msg::agent(crate_agent::Event::Text {
            key: k,
            text: " more".into(),
        }),
        at,
    );
    assert_eq!(
        state(&app),
        before,
        "the rows, the cursor, the selection and the block under the cursor stay"
    );
    assert!(
        before.4.contains("ls -la"),
        "the row of the cursor has its text"
    );
}

// HANDOFF-1, MODEL-7: the tail of the rows, which the session view shows while the chat answers,
// is the end of the rows of the thread, with the status line after the items, from the rows that
// the model laid at the width of the view.
#[test]
fn the_tail_is_the_end_of_the_rows() {
    let (mut app, at) = long_app(40);
    let k = key(&app);
    support::transcript(
        agent_in(&mut app),
        Msg::Send {
            key: k.clone(),
            out: Outgoing {
                question: "q".into(),
                text: String::new(),
                attach: Vec::new(),
                reads: Vec::new(),
                sent: None,
                command: false,
                n: 1,
                fresh: false,
            },
            known: None,
        },
        at,
    );
    let t = theme();
    let all = model_rows(&mut app, &t, 70, at).lines;
    assert_eq!(all, reference(&app, &t, 70, at).lines);
    let facts = after::facts(&app, read_place::Pass::Front);
    agent_in(&mut app).update(core_agent::Msg::lay_tail(k.clone(), 70, facts), at);
    let th = &query::agent(&app).threads()[&k];
    let decor = decor_of(&Shown::new(th.laid(), &th.items, &[], None));
    for n in [0, 1, 2, 3, 5, 13, 48, 200, all.len(), all.len() + 9] {
        assert_eq!(
            panel_tail(&app, &t, (at, &decor), n),
            all[all.len().saturating_sub(n)..].to_vec(),
            "the last {n} rows"
        );
    }
}

// VIEW-6: the rows of a thread whose model saw it before more changes than the log keeps show an
// early item that changed.
#[test]
fn a_stamp_older_than_the_log_shows_an_early_change() {
    let (mut app, at) = long_app(40);
    let (t, k) = (theme(), key(&app));
    model_rows(&mut app, &t, 90, at);
    support::transcript(
        agent_in(&mut app),
        Msg::Step {
            key: k.clone(),
            item: 1,
            step: Some(1),
        },
        at,
    );
    for i in 0..CHANGES + 76 {
        support::transcript(
            agent_in(&mut app),
            Msg::Item {
                key: k.clone(),
                item: Item::Info(format!("note {i}")),
            },
            at,
        );
    }
    assert_same(
        &model_rows(&mut app, &t, 90, at),
        &reference(&app, &t, 90, at),
        "a change older than the log",
    );
}

// VIEW-6, BUDGET-1: a message of the agent that starts with front matter has the rows of its
// layout: a long line of the front matter wraps by its pieces in the count too.
#[test]
fn a_message_with_front_matter_has_the_rows_of_its_layout() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let text = "---\n¯\\_(ツ)_/¯ 2026-11-18 - longerwordthatwraps ¯\\_(ツ)_/¯ 2026-11-18 quoted `code` note: longerwordthatwraps a.b.c ¯\\_(ツ)_/¯ 'single' longerwordthatwraps status: (a)\n---\nText after.";
    support::transcript(
        agent_in(&mut app),
        Msg::Item {
            key: k.clone(),
            item: Item::Agent(text.into()),
        },
        at,
    );
    support::transcript(
        agent_in(&mut app),
        Msg::Item {
            key: k.clone(),
            item: Item::Info("the last item".into()),
        },
        at,
    );
    let t = *info::theme(&app);
    assert_same(
        &model_rows(&mut app, &t, 84, at),
        &reference(&app, &t, 84, at),
        "a message with front matter",
    );
    assert_eq!(
        query::agent(&app).threads()[&k].laid().work().miscounted,
        0,
        "its count is the count of its layout"
    );
}

// VIEW-4, MODEL-7, BUDGET-1: `update` lays the items of the screen and of its margin before the
// draw, also after a page up; the draw lays nothing.
#[test]
fn update_lays_the_window_before_the_draw() {
    let (mut app, at) = chat_app();
    let k = key(&app);
    let items = (0..300).map(|i| Item::Agent(agent_text(i)));
    support::items(agent_in(&mut app), &k, items, at);
    let mut term = test_terminal(160, 48);
    for code in [
        keys::KeyCode::Char('x'),
        keys::KeyCode::PageUp,
        keys::KeyCode::PageUp,
    ] {
        press(&mut app, code, at);
        let laid = query::agent(&app).threads()[&k].laid();
        let (h, rows) = (
            48,
            support::chat_view(query::agent(&app)).rows(query::agent(&app).threads()),
        );
        let start = support::chat_view(query::agent(&app)).start_rows(&rows, h, false);
        assert!(
            laid.items_in(start..start + h)
                .all(|i| laid.rows_of(i).is_some() && laid.sure(i)),
            "the items of the screen are laid after {code:?}"
        );
        let work = laid.work();
        super::probe::draw(&mut term, &app, at);
        assert_eq!(
            query::agent(&app).threads()[&k].laid().work(),
            work,
            "the draw after {code:?} lays nothing"
        );
    }
}

pub(super) fn press(app: &mut App, code: keys::KeyCode, at: At) {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    step::update(app, app::Msg::Key(key), at);
}

// ACT-1: the status line of a turn that runs names its last step that has not ended,
// also after the 2,000 items of a long turn.
#[test]
fn the_status_line_of_a_long_turn_names_its_running_step() {
    let (mut app, at) = chat_app();
    let k = key(&app);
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
    support::transcript(
        agent_in(&mut app),
        Msg::Send {
            key: k.clone(),
            out,
            known: None,
        },
        at,
    );
    let tool = ToolUse {
        id: "x".into(),
        title: "Read a.md".into(),
        kind: "read".into(),
        state: ToolState::Running,
        ..Default::default()
    };
    support::transcript(agent_in(&mut app), Msg::Tool { key: k, tool }, at);
    let k = key(&app);
    let items = (0..2000).map(|i| {
        if i % 2 == 0 {
            super::probe::tools(i, at.instant)
        } else {
            Item::Agent(format!("a{i}"))
        }
    });
    support::items(agent_in(&mut app), &k, items, at);
    let t = theme();
    let rows = thread_after(&app, read_place::Pass::Front, &t, 100, at);
    assert!(
        rows.iter()
            .any(|l| l.to_string().contains("reading Read a.md")),
        "the step that runs: {:?}",
        rows.last()
    );
}

// ACT-1: in a run with two steps that run, the status line names the last one; when it ends, the
// one before it.
#[test]
fn the_status_line_names_the_last_step_that_runs() {
    let (mut app, at) = chat_app();
    let k = key(&app);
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
    support::transcript(
        agent_in(&mut app),
        Msg::Send {
            key: k.clone(),
            out,
            known: None,
        },
        at,
    );
    let tool = |id: &str, title: &str, state| Msg::Tool {
        key: k.clone(),
        tool: ToolUse {
            id: id.into(),
            title: title.into(),
            kind: "read".into(),
            state,
            ..Default::default()
        },
    };
    support::transcript(
        agent_in(&mut app),
        tool("1", "Read a.md", ToolState::Running),
        at,
    );
    support::transcript(
        agent_in(&mut app),
        tool("2", "Read b.md", ToolState::Running),
        at,
    );
    let status = |app: &App| {
        thread_after(app, read_place::Pass::Front, &theme(), 100, at)
            .iter()
            .map(|l| l.to_string())
            .rfind(|l| l.contains("reading"))
            .unwrap_or_default()
    };
    assert!(
        status(&app).contains("reading Read b.md"),
        "the last step that runs: {}",
        status(&app)
    );
    support::transcript(agent_in(&mut app), tool("2", "", ToolState::Done), at);
    assert!(
        status(&app).contains("reading Read a.md"),
        "the step before it: {}",
        status(&app)
    );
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
        1 => (0u8..4).prop_map(Op::Note),
        1 => Just(Op::Question),
        1 => Just(Op::Choose),
        1 => (any::<bool>(), text).prop_map(|(user, k)| Op::Replay(user, k)),
        1 => Just(Op::Resumed),
        1 => (0usize..40, option::of(0usize..3)).prop_map(|(i, s)| Op::Step(i, s)),
        1 => Just(Op::TurnEnd),
        1 => Just(Op::Later),
        3 => (20usize..120, 0usize..2).prop_map(|(w, t)| Op::Check(w, t)),
    ]
}

/// The message of the transcript of `op` in the thread `key`.
pub(super) fn message(op: &Op, key: &str, len: usize) -> Option<Msg> {
    let key = key.to_string();
    let text = |k: usize| TEXTS[k].to_string();
    Some(match *op {
        Op::Text(k) => Msg::Text { key, text: text(k) },
        Op::User(k) => Msg::User { key, text: text(k) },
        Op::Send(k) => Msg::Send {
            key,
            out: outgoing(k),
            known: None,
        },
        Op::Tool(id, done) => Msg::Tool {
            key,
            tool: read_tool(id, done),
        },
        Op::Note(n) => Msg::Item { key, item: note(n) },
        Op::Question => Msg::Item {
            key,
            item: Item::Question(Box::new(ask())),
        },
        Op::Choose => Msg::Choose {
            key,
            choice: Choice::Down,
        },
        Op::Replay(user, k) => Msg::Replay {
            key,
            user,
            text: text(k),
        },
        Op::Resumed => Msg::Session {
            key,
            id: "s".into(),
            resumed: true,
        },
        Op::Step(i, step) => Msg::Step {
            key,
            item: i % len.max(1),
            step,
        },
        Op::TurnEnd => Msg::TurnEnd {
            key,
            stop: "end_turn".into(),
            held: false,
        },
        Op::Later | Op::Check(..) => return None,
    })
}

/// The question `TEXTS[k]`, sent.
fn outgoing(k: usize) -> Outgoing {
    let text = TEXTS[k].to_string();
    Outgoing {
        question: text.clone(),
        text,
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    }
}

/// The read of the file `f<id>.md`, done or running.
fn read_tool(id: u8, done: bool) -> ToolUse {
    let state = if done {
        ToolState::Done
    } else {
        ToolState::Running
    };
    ToolUse {
        id: format!("t{id}"),
        title: format!("Read f{id}.md"),
        kind: "read".into(),
        state,
        ..Default::default()
    }
}

/// A question of the agent with two choices.
fn ask() -> app::Ask {
    app::Ask::new(
        1,
        vec![crate_agent::Question {
            field: "f".into(),
            text: "Which?".into(),
            choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
            many: false,
            other: None,
        }],
    )
}

/// The line of a request that zendo answered no at once (ASIDE-26).
fn blocked_text(why: Block, s: &str) -> String {
    match why {
        Block::Shell => format!("blocked a shell command: {s}"),
        Block::ReadOnly => format!("a side chat only reads: refused {s}"),
    }
}

/// The note `n` of the thread: a blocked command, a refused request of a side chat, a stop, or a
/// failure.
fn note(n: u8) -> Item {
    [
        Item::Blocked(Block::Shell, "rm -rf /".into()),
        Item::Blocked(Block::ReadOnly, "Approve Plan".into()),
        Item::Info("stopped".into()),
        Item::Error("the agent failed".into()),
    ][n as usize]
        .clone()
}
