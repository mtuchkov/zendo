//! The look of today, written out: the inks of a fixed markdown text and of one item of each kind
//! of the transcript, with no theme (MODEL-7). A step that must change no screen keeps this text;
//! the property tests of the layout compare it with itself and do not see a wrong hue.
use super::{Blocks, Hue, Ink, Item, Row, after, agent_laid, item_inked, markdown};
use crate::core::agent::transcript::Thread;
use crate::core::shared::agent::{Question, ToolInfo, ToolState};
use crate::core::shared::{Ask, Outgoing, ToolUse};
use crate::text::decor;
use crate::text::decor::Decor;
use crate::text::highlight::Kind;
use crate::text::ink::Place;
use std::sync::Mutex;
use std::time::Instant;

/// A message of the agent, as the view shows it after the answer of the highlight of its code: for
/// a test.
pub(crate) fn agent_inked(s: &str, w: usize) -> (Vec<Row>, Blocks) {
    let (rows, blocks, code) = agent_laid(s, w);
    let decor = Mutex::new(Decor::default());
    code.asks(0, 0..rows.len()).iter().for_each(|ask| {
        let _ = decor::fill(&decor, ask);
    });
    let decor = decor.into_inner().unwrap_or_default();
    let lit = code.lit(&decor, 0, 0..rows.len());
    (
        rows.iter()
            .enumerate()
            .map(|(k, row)| code.paint(&lit, k, row).unwrap_or_else(|| row.clone()))
            .collect(),
        blocks,
    )
}

/// An ink as words: the slot of the text, the slot of its background, its flags.
fn ink(i: Ink) -> String {
    let mut out = format!("{:?}", i.fg);
    if i.bg != Hue::None {
        out.push_str(&format!(" on {:?}", i.bg));
    }
    let flags = [
        (i.bold, " bold"),
        (i.italic, " italic"),
        (i.underline, " underline"),
        (i.crossed, " crossed"),
    ];
    flags.iter().filter(|f| f.0).for_each(|f| out.push_str(f.1));
    out.extend(i.chip.map(|k| format!(" chip {k}")));
    out
}

/// The look of a row: its text with `{clock}` at the place of the time, its fill, and the runs of
/// chars of one ink and one kind, if it has chars.
fn look(row: &Row) -> String {
    let chars: Vec<char> = row.text.chars().collect();
    let of = |at: usize| {
        (
            row.inks
                .iter()
                .find(|r| r.0 <= at && at < r.1)
                .map_or(Ink::default(), |r| r.2),
            row.kinds
                .iter()
                .find(|r| r.0 <= at && at < r.1)
                .map_or(Kind::Plain, |r| r.2),
        )
    };
    let mut runs: Vec<(usize, usize, (Ink, Kind))> = Vec::new();
    for at in 0..chars.len() {
        match runs.last_mut() {
            Some(run) if run.2 == of(at) => run.1 = at + 1,
            _ => runs.push((at, at + 1, of(at))),
        }
    }
    let mut text = row.text.clone();
    let name = |place: &Place| match place {
        Place::Spin(_) => "{spin}".to_string(),
        Place::Secs(_) => "{secs}".to_string(),
        Place::Quiet(_) => "{quiet}".to_string(),
        Place::QuietShort(_) => "{quiet short}".to_string(),
        Place::Key(action) => format!("{{key {action}}}"),
    };
    let marks = row
        .clock
        .map(|at| (at, "{clock}".to_string()))
        .into_iter()
        .chain(row.places.iter().map(|(at, place)| (*at, name(place))));
    for (at, mark) in marks.collect::<Vec<_>>().into_iter().rev() {
        text.insert_str(chars[..at].iter().map(|c| c.len_utf8()).sum(), &mark);
    }
    let fill = if row.fill == Ink::default() {
        String::new()
    } else {
        format!(" fill {}", ink(row.fill))
    };
    let kind = |k: Kind| {
        if k == Kind::Plain {
            String::new()
        } else {
            format!(" {k:?}")
        }
    };
    let runs: Vec<String> = runs
        .iter()
        .map(|(a, b, (i, k))| format!("{a}..{b} {}{}", ink(*i), kind(*k)))
        .collect();
    let runs = if runs.is_empty() {
        String::new()
    } else {
        format!("    {}\n", runs.join("; "))
    };
    format!("|{text}|{fill}\n{runs}")
}

pub(crate) fn looks(rows: &[Row]) -> String {
    rows.iter().map(look).collect()
}

/// The look against the text of the test, with the first line that differs.
pub(crate) fn assert_look(got: &str, want: &str) {
    let first = got
        .lines()
        .zip(want.lines())
        .position(|(g, w)| g != w)
        .map(|i| (i + 1, got.lines().nth(i), want.lines().nth(i)));
    assert!(
        got == want,
        "the look changed at {first:?}; the look now:\n{got}"
    );
}

const MARKDOWN: &str = "# One\n## Two\n### Three\n#### Four\n- an item with `code`\n  - [ ] a task\n> a quote with **bold**\n\n| a | b |\n| - | - |\n| 1 | `2` |\n| 3 | 4 |\n\n```rust\nlet x = 1; // one\n```\nSo *it* and **bold** and a [[link]] and #tag WHEN it SHALL.\n";

const MARKDOWN_LOOK: &str = r#"|One|
    0..3 Fg bold
|Two|
    0..3 Acc bold
|Three|
    0..5 Acc bold
|Four|
    0..4 Acc bold
|• an item with  code |
    0..2 Dim; 2..15 Fg; 15..21 Fg on Panel
|  ☐ a task|
    0..4 Dim; 4..10 Fg
|│ a quote with bold|
    0..2 Line; 2..15 Dim; 15..19 Dim bold
||
|┌───┬─────┐|
    0..11 Dim
|│ a │ b   │|
    0..1 Dim; 1..2 None; 2..3 Fg bold; 3..4 None; 4..5 Dim; 5..6 None; 6..7 Fg bold; 7..10 None; 10..11 Dim
|├───┼─────┤|
    0..11 Dim
|│ 1 │ 2   │|
    0..1 Dim; 1..2 None; 2..3 Fg; 3..4 None; 4..5 Dim; 5..6 None; 6..7 Fg on Panel; 7..10 None; 10..11 Dim
|│ 3 │ 4   │|
    0..1 Dim on Stripe; 1..2 None on Stripe; 2..3 Fg on Stripe; 3..4 None on Stripe; 4..5 Dim on Stripe; 5..6 None on Stripe; 6..7 Fg on Stripe; 7..10 None on Stripe; 10..11 Dim on Stripe
|└───┴─────┘|
    0..11 Dim
||
| rust                                   | fill None on Panel
    0..5 Dim; 5..40 None
|  let x = 1; // one                     | fill None on Panel
    0..2 Fg on Panel; 2..5 Fg on Panel Keyword; 5..8 Fg on Panel; 8..9 Fg on Panel Keyword; 9..10 Fg on Panel; 10..11 Fg on Panel Constant; 11..13 Fg on Panel; 13..19 Fg on Panel Comment; 19..40 None
|                                        | fill None on Panel
    0..40 None
|So it and bold and a link and #tag WHEN |
    0..3 Fg; 3..5 Fg italic; 5..10 Fg; 10..14 Fg bold; 14..21 Fg; 21..25 Acc2 underline; 25..30 Fg; 30..34 Acc2; 34..35 Fg; 35..39 Dim; 39..40 Fg
|it SHALL.|
    0..3 Fg; 3..8 Dim; 8..9 Fg
"#;

// MODEL-7 (review W51X-1): a heading of each level, a list, a task, a quote, a table, a fence,
// inline code, bold, italic, a link, a tag and the words of EARS keep their inks.
#[test]
fn the_look_of_markdown_is_written_out() {
    let rows = markdown::inked(&markdown::plain(MARKDOWN), 40, false).lines;
    assert_look(&looks(&rows), MARKDOWN_LOOK);
}

fn tool(kind: &str, state: ToolState, open: bool, info: ToolInfo) -> ToolUse {
    ToolUse {
        id: kind.into(),
        title: format!("{kind} a thing"),
        kind: kind.into(),
        state,
        info,
        open,
        ..Default::default()
    }
}

fn items() -> Vec<(&'static str, Item)> {
    let now = Instant::now();
    let shell = ToolInfo {
        input: Some("ls".into()),
        output: vec!["a".into(), "b".into()],
        ..Default::default()
    };
    let failed = ToolInfo {
        error: Some("no such file".into()),
        ..Default::default()
    };
    let uses = vec![
        tool("read", ToolState::Done, false, ToolInfo::default()),
        tool("execute", ToolState::Done, true, shell),
        tool("think", ToolState::Running, true, ToolInfo::default()),
        tool("edit", ToolState::Failed, false, failed),
    ];
    let question = |many| Question {
        field: "f".into(),
        text: "Which one?".into(),
        choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
        many,
        other: None,
    };
    let mut asked = Ask::new(1, vec![question(false), question(true)]);
    asked.cursor = 1;
    let mut answered = Ask::new(2, vec![question(false)]);
    (answered.done, answered.picks[0].values) = (true, vec!["b".into()]);
    vec![
        (
            "user",
            Item::User("see ⟦src/a.rs⟧⟦↩ from the chat⟧ now".into()),
        ),
        (
            "agent",
            Item::Agent("Run `ls`:\n```sh\nls -la\n```\n## Done".into()),
        ),
        (
            "tools",
            Item::Tools {
                uses,
                started: now,
                took: None,
            },
        ),
        ("question", Item::Question(Box::new(asked))),
        ("answer", Item::Question(Box::new(answered))),
        ("error", Item::Error("it failed".into())),
        ("info", Item::Info("stopped".into())),
        ("blocked", Item::Blocked("rm -rf x".into())),
    ]
}

const ITEMS_LOOK: &str = r#"user: blocks [] steps [] chips [(0, 7, 1, "src/a.rs"), (0, 8, 9, "src/a.rs"), (0, 17, 1, "↩ from the chat"), (0, 18, 16, "↩ from the chat")]
| › see  src/a.rs  ↩ from the chat  now  | fill None on Sel
    0..3 Acc on Sel bold; 3..7 Fg on Sel; 7..17 Bg on Acc2 chip 0; 17..34 Bg on Add chip 1; 34..38 Fg on Sel; 38..40 None on Sel
agent: blocks [(1, 3, "ls -la")] steps [] chips []
|Run  ls :|
    0..4 Fg; 4..8 Fg on Bg; 8..9 Fg
| sh                                   ▶| fill None on Bg
    0..3 Dim; 3..38 None; 38..39 Add bold
|  ls -la                                | fill None on Bg
    0..8 Fg on Bg; 8..40 None
|                                        | fill None on Bg
    0..40 None
|Done|
    0..4 Acc bold
tools: blocks [] steps [(0, None), (1, Some(1)), (5, Some(2)), (7, Some(3))] chips []
|read · shell · think · edit · {clock}| fill Dim
    0..30 None
|  ▾ execute a thing|
    0..4 None; 4..19 Dim
|    │ $ ls|
    0..6 None; 6..10 Dim
|    │ a|
    0..6 None; 6..7 Dim
|    │ b|
    0..6 None; 6..7 Dim
|  ▾ think a thing|
    0..4 None; 4..17 Dim
|    │ (no output yet)|
    0..6 None; 6..21 Dim
|  ✗ edit a thing: no such file|
    0..4 None; 4..30 Dim
question: blocks [] steps [] chips []
|? Which one?|
    0..2 None; 2..12 Acc bold
|    ○ A|
    0..4 None; 4..7 Dim
|  › ● B|
    0..4 None; 4..7 Fg
|  ↑ ↓ pick, enter sends; or type your own answer| fill Dim italic
    0..48 None
|? Which one?|
    0..2 None; 2..12 Acc bold
answer: blocks [] steps [] chips []
|? Which one?|
    0..2 None; 2..12 Acc bold
|  → B|
    0..2 None; 2..5 Dim
error: blocks [] steps [] chips []
|it failed|
    0..9 Del
info: blocks [] steps [] chips []
|stopped| fill Dim italic
    0..7 None
blocked: blocks [] steps [] chips []
|blocked a shell command: rm -rf x|
    0..33 Dim
"#;

// MODEL-7, CLAUDE-24, ACT-4, ACT-6 (review W51X-1): a message of the user with chips, a message of
// the agent, a run of tools with a closed, an open, a running and a failed step, a question with
// its choices, an answered question, an error, an info and a blocked command keep their inks, the
// place of the time of the run, and the places of their chips, blocks and steps.
#[test]
fn the_look_of_the_items_is_written_out() {
    let mut got = String::new();
    for (name, it) in items() {
        let laid = item_inked(&it, 40);
        got.push_str(&format!(
            "{name}: blocks {:?} steps {:?} chips {:?}\n{}",
            laid.blocks,
            laid.steps,
            laid.chips,
            looks(&laid.rows)
        ));
    }
    assert_look(&got, ITEMS_LOOK);
}

/// The rows after the items of a turn of each kind, at the width 40.
fn after_rows() -> Vec<(&'static str, Vec<Row>)> {
    use crate::core::shared::session::State;
    let now = Instant::now();
    let queued = |question: &str| Outgoing {
        question: question.into(),
        text: String::new(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
    };
    let queue = Thread {
        queue: vec![
            queued("a short one"),
            queued("see ⟦src/a.rs⟧ and a question that wraps"),
        ],
        ..Thread::default()
    };
    let mut rows = turn_rows(now);
    rows.extend([
        ("queue", after::queue(&queue, 40)),
        (
            "works",
            vec![
                after::session("claude", State::Works, Some(now), Some("handoff")),
                after::session("claude", State::Works, None, None),
            ],
        ),
        (
            "waits",
            vec![after::session(
                "claude",
                State::Waits,
                Some(now),
                Some("handoff"),
            )],
        ),
        (
            "idle",
            vec![after::session("claude", State::Idle, Some(now), None)],
        ),
        (
            "said",
            after::said(
                &[
                    "Ask about this note.".into(),
                    String::new(),
                    "Shell commands are blocked, and this line wraps.".into(),
                ],
                40,
            ),
        ),
        ("down", after::down("the agent ended", 40)),
        (
            "starting",
            vec![
                after::starting("claude-code-acp", Some(now)),
                after::starting("claude-code-acp", None),
            ],
        ),
    ]);
    rows
}

/// The rows after the items of a turn that runs: it thinks, it reads, it asks.
fn turn_rows(now: Instant) -> Vec<(&'static str, Vec<Row>)> {
    let turn = |items: Vec<Item>, news| {
        let mut th = Thread {
            busy: Some(now),
            news,
            ..Thread::default()
        };
        items.into_iter().for_each(|it| th.push(it, now));
        after::status(&th, 80, now).into_iter().collect::<Vec<_>>()
    };
    let read = ToolUse {
        kind: "read".into(),
        state: ToolState::Running,
        info: ToolInfo {
            place: Some("docs/a.md".into()),
            ..Default::default()
        },
        ..Default::default()
    };
    let question = Question {
        field: "f".into(),
        text: "Which one?".into(),
        choices: vec![("a".into(), "A".into())],
        many: false,
        other: None,
    };
    vec![
        ("thinking", turn(Vec::new(), None)),
        (
            "reading",
            turn(
                vec![Item::Tools {
                    uses: vec![read],
                    started: now,
                    took: None,
                }],
                Some(now),
            ),
        ),
        (
            "asking",
            turn(
                vec![Item::Question(Box::new(Ask::new(1, vec![question])))],
                None,
            ),
        ),
    ]
}

const AFTER_LOOK: &str = r#"thinking:
|{spin} thinking · {secs} s{quiet}| fill Dim
    0..14 None
reading:
|{spin} reading docs/a.md · {secs} s{quiet}| fill Dim
    0..23 None
asking:
|{spin} waits for your answer · {secs} s{quiet}| fill Dim
    0..27 None
queue:
|queued › a short one|
    0..20 Dim
|queued › see [src/a.rs] and a question |
    0..39 Dim
|         that wraps|
    0..9 None; 9..19 Dim
works:
|claude works {spin} · {key handoff} shows it|
    0..25 Dim
|claude works ·  |
    0..16 Dim
waits:
|claude waits for you · {key handoff} shows it|
    0..20 Acc; 20..32 Dim
idle:
|claude is idle|
    0..14 Dim
said:
|Ask about this note.|
    0..20 Dim
||
|Shell commands are blocked, and this |
    0..37 Dim
|line wraps.|
    0..11 Dim
down:
|the agent ended. Run `zendo doctor` in a |
    0..41 Del
|terminal to see why, then ask again. |
    0..37 Del
|Log: .zendo/agent.log|
    0..21 Del
starting:
|starting claude-code-acp {spin}| fill Dim
    0..25 None
|starting claude-code-acp ·· | fill Dim
    0..28 None
"#;

// MODEL-7, VIEW-8, KEYMAP-11, ACT-1, ACT-2, CLAUDE-66, SESSIONS-20: the rows after the items keep
// their inks, and a place for the spinner, the seconds, the minutes with no news and the name of a
// key: no time and no key is in a row of the model.
#[test]
fn the_look_of_the_rows_after_the_items_is_written_out() {
    let got: String = after_rows()
        .into_iter()
        .map(|(name, rows)| format!("{name}:\n{}", looks(&rows)))
        .collect();
    assert_look(&got, AFTER_LOOK);
}
