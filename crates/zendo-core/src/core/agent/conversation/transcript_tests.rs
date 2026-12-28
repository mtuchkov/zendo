//! The transcript without an app (COMP-4).
use super::{At, Choice, Instant, Item, Msg, Out, Outgoing, Threads, ToolState, ToolUse, update};
use crate::core::shared::agent::{self, Way, name_prompt};
use crate::core::times;
use crate::core::{app, shared};
use std::rc::Rc;
use std::time::Duration;
use zendo_test_support::testing;

fn tool(id: &str, title: &str, state: ToolState) -> ToolUse {
    ToolUse {
        id: id.into(),
        title: title.into(),
        kind: "read".into(),
        state,
        ..Default::default()
    }
}

fn outgoing(text: &str) -> Outgoing {
    Outgoing {
        question: text.into(),
        text: text.into(),
        attach: vec![],
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
    }
}

// COMP-4, ACT-2: the answer of the agent streams into one message; a tool call joins a run of
// tools, an update only moves it forward, and its end asks the parent to reload.
#[test]
fn the_answer_and_the_tool_calls_go_into_the_thread() {
    let (mut th, at) = (Threads::default(), times::now());
    let key = || "k".to_string();
    update(
        &mut th,
        Msg::User {
            key: key(),
            text: "why".into(),
        },
        at,
    );
    update(&mut th, Msg::Thought { key: key() }, at);
    assert!(th.get("k").unwrap().thinking);
    update(
        &mut th,
        Msg::Text {
            key: key(),
            text: "  Be".into(),
        },
        at,
    );
    update(
        &mut th,
        Msg::Text {
            key: key(),
            text: "cause".into(),
        },
        at,
    );
    assert!(
        matches!(&th.get("k").unwrap().items.to_vec()[..], [Item::User(_), Item::Agent(s)] if s == "Because")
    );
    tool_calls_go_into_the_thread(&mut th, at);
}

/// The tool calls of the thread `k`: a call is one item, and a call that ends asks for a reload.
fn tool_calls_go_into_the_thread(th: &mut Threads, at: At) {
    let key = || "k".to_string();
    assert!(
        update(
            th,
            Msg::Tool {
                key: key(),
                tool: tool("1", "Read a.rs", ToolState::Pending)
            },
            at
        )
        .is_empty()
    );
    let done = update(
        th,
        Msg::Tool {
            key: key(),
            tool: tool("1", "", ToolState::Done),
        },
        at,
    );
    assert!(matches!(done[..], [Out::Reload]));
    update(
        th,
        Msg::Tool {
            key: key(),
            tool: tool("1", "", ToolState::Pending),
        },
        at,
    );
    assert!(
        matches!(&th.get("k").unwrap().items[2], Item::Tools { uses, .. } if uses[0].title == "Read a.rs" && uses[0].state == ToolState::Done)
    );
    assert!(
        update(
            th,
            Msg::Tool {
                key: key(),
                tool: tool("2", "", ToolState::Done)
            },
            at
        )
        .len()
            == 1,
        "an unknown call without a title shows nothing"
    );
    assert_eq!(th.get("k").unwrap().items.len(), 3);
}

// COMP-4, CLAUDE-5, CLAUDE-40, CLAUDE-34, NOTE-27: a session with a question is kept; the end of a
// turn tells the number of its question and times the tools; a stopped turn puts its queue back
// into the input; a held turn ends its hold.
#[test]
fn the_end_of_a_turn_gives_the_next_message() {
    let (mut th, at) = (Threads::default(), times::now());
    let end = At {
        instant: at.instant + Duration::from_secs(2),
        ..at
    };
    assert!(
        update(
            &mut th,
            Msg::Session {
                key: "k".into(),
                id: "s1".into(),
                resumed: true
            },
            at
        )
        .is_empty(),
        "no question yet"
    );
    th.entry("k").busy = Some(at.instant);
    assert!(
        matches!(&update(&mut th, Msg::Session { key: "k".into(), id: "s1".into(), resumed: false }, at)[..], [Out::KeepSession(k)] if k == "k")
    );
    update(
        &mut th,
        Msg::Tool {
            key: "k".into(),
            tool: tool("1", "Read", ToolState::Pending),
        },
        at,
    );
    th.entry("k").queue.push(outgoing("next"));
    let out = update(
        &mut th,
        Msg::TurnEnd {
            key: "k".into(),
            stop: "cancelled".into(),
            held: false,
        },
        end,
    );
    // A stop puts the queue back into the input, and nothing goes by itself (CLAUDE-34).
    assert!(
        matches!(&out[..], [Out::Answered { key, n: None }, Out::Withdrawn { .. }, Out::Queued { parts, .. }, Out::Ended { next: None, follows: false, .. }] if key == "k" && parts == &["next"]),
        "no question ran: the turn has no number: {out:?}"
    );
    let t = th.get("k").unwrap();
    assert!(t.busy.is_none() && t.queue.is_empty());
    assert!(
        matches!(&t.items.to_vec()[..], [Item::Info(r), Item::Tools { took: Some(d), .. }, Item::Info(s)] if r.starts_with("resumed") && *d == Duration::from_secs(2) && s == "stopped"),
        "{:?}",
        t.items
    );
    let held = update(
        &mut th,
        Msg::TurnEnd {
            key: "k".into(),
            stop: "end_turn".into(),
            held: true,
        },
        end,
    );
    assert!(matches!(&held[..], [Out::Answered { .. }, Out::Held(k)] if k == "k"));
}

// COMP-4, CLAUDE-5, CLAUDE-66, RESP-1, NOTE-27: a question tells its number when it comes, and
// waits in the queue while a turn runs; sent, it shows in the thread, its turn runs, and the session
// of the thread is kept before the prompt goes.
#[test]
fn a_question_waits_or_goes_to_the_agent() {
    let (mut th, at) = (Threads::default(), times::now());
    assert!(
        matches!(&update(&mut th, Msg::Ask { key: "k".into(), out: outgoing("one"), way: Way::Later }, at)[..], [Out::Numbered { key, n: 1 }, Out::Dispatch { out, .. }] if key == "k" && out.text == "one" && out.n == 1)
    );
    assert!(
        matches!(&update(&mut th, Msg::Send { key: "k".into(), out: outgoing("one"), known: None }, at)[..], [Out::Prompt { text, .. }] if text == "one"),
        "no session to keep yet"
    );
    let t = th.get("k").unwrap();
    assert!(
        t.busy == Some(at.instant)
            && t.turn == Some(1)
            && t.primed
            && matches!(&t.items.to_vec()[..], [Item::User(q)] if q == "one")
    );
    let two = update(
        &mut th,
        Msg::Ask {
            key: "k".into(),
            out: Outgoing {
                n: 0,
                ..outgoing("two")
            },
            way: Way::Later,
        },
        at,
    );
    assert!(
        matches!(&two[..], [Out::Numbered { n: 1, .. }]),
        "the turn runs: only the number that the question got: {two:?}"
    );
    assert_eq!(th.get("k").unwrap().queue.len(), 1);
    th.entry("k").session = Some("s1".into());
    let sent = update(
        &mut th,
        Msg::Send {
            key: "k".into(),
            out: outgoing("two"),
            known: None,
        },
        at,
    );
    assert!(matches!(
        &sent[..],
        [Out::KeepSession(_), Out::Prompt { .. }]
    ));
}

// COMP-4, CLIMSG-1, CLIMSG-4, CLIMSG-9, SESSIONS-4: a question that the chat sent to Claude Code
// shows once; its tool calls between two texts are one item; its answer ends the turn.
#[test]
fn the_messages_of_claude_code_go_into_the_thread() {
    use crate::core::shared::session::Message;
    let (mut th, at) = (Threads::default(), times::now());
    let cli = |m: Message| Msg::Cli {
        key: "k".into(),
        message: m,
    };
    update(
        &mut th,
        Msg::ToCli {
            key: "k".into(),
            sent: "fix it".into(),
            shown: "fix it".into(),
            info: Some("sent to the tool; it queues the message while it works".into()),
        },
        at,
    );
    update(&mut th, cli(Message::Prompt("fix it".into())), at);
    update(&mut th, cli(Message::Prompt("typed there".into())), at);
    for id in ["1", "2"] {
        update(
            &mut th,
            cli(Message::Tool {
                id: id.into(),
                title: "Read".into(),
                kind: "read".into(),
            }),
            at,
        );
    }
    assert!(
        matches!(&update(&mut th, cli(Message::Answer("done".into())), at)[..], [Out::CliAnswered(k)] if k == "k")
    );
    let items = &th.get("k").unwrap().items;
    assert!(
        matches!(&items.to_vec()[..], [Item::User(_), Item::Info(_), Item::User(t), Item::Tools { uses, .. }, Item::Agent(a)] if t == "typed there" && uses.len() == 2 && a == "done"),
        "{items:?}"
    );
}

// COMP-4, HISTORY-2, HISTORY-10, HANDOFF-6, CLAUDE-47, NOTE-27: a new thread keeps the queue when
// it is asked to; the queue goes back to the input with the numbers of its questions; a thread
// opens once; a late turn ends the thread.
#[test]
fn a_new_thread_keeps_its_queue_and_a_late_turn_ends() {
    let (mut th, at) = (Threads::default(), times::now());
    th.entry("k")
        .queue
        .extend([outgoing("one"), outgoing("two")]);
    th.entry("k").session = Some("s1".into());
    update(
        &mut th,
        Msg::Fresh {
            key: "k".into(),
            keep_queue: true,
        },
        at,
    );
    assert!(th.get("k").unwrap().session.is_none() && th.get("k").unwrap().queue.len() == 2);
    assert!(
        matches!(&update(&mut th, Msg::Next("k".into()), at)[..], [Out::Dispatch { out, .. }] if out.text == "one")
    );
    assert!(
        matches!(&update(&mut th, Msg::TakeQueue("k".into()), at)[..], [Out::Withdrawn { ns, .. }, Out::Queued { parts, .. }] if ns == &[1] && parts == &["two"]),
        "the numbers of the questions that go back (NOTE-27)"
    );
    assert!(update(&mut th, Msg::TakeQueue("k".into()), at).is_empty());
    assert!(matches!(
        &update(&mut th, Msg::Open("k".into()), at)[..],
        [Out::Open(_)]
    ));
    assert!(
        update(&mut th, Msg::Open("k".into()), at).is_empty(),
        "once"
    );
    th.entry("k").busy = Some(at.instant);
    update(&mut th, Msg::Late { key: "k".into() }, at);
    let t = th.get("k").unwrap();
    assert!(
        t.busy.is_none()
            && t.dropped
            && matches!(t.items.last(), Some(Item::Info(s)) if s == "stopped")
    );
    update(&mut th, Msg::Undrop("k".into()), at);
    update(
        &mut th,
        Msg::Fresh {
            key: "k".into(),
            keep_queue: false,
        },
        at,
    );
    assert!(th.get("k").is_none(), "the thread goes");
}

// COMP-4, CLAUDE-5, CLAUDE-40: the prompt resumes the session that the repository kept before the
// question, not one that the thread opened since.
#[test]
fn the_prompt_resumes_the_session_that_was_kept() {
    let mut th = Threads::default();
    th.entry("k").session = Some("opened".into());
    let out = update(
        &mut th,
        Msg::Send {
            key: "k".into(),
            out: outgoing("one"),
            known: None,
        },
        times::now(),
    );
    assert!(
        matches!(
            &out[..],
            [Out::KeepSession(_), Out::Prompt { known: None, .. }]
        ),
        "{out:?}"
    );
}

// COMP-4, ACT-4, ACT-5: the cursor moves over the choices; a question with many answers takes
// several; the answer goes after the last question; a cancel ends it without picks.
#[test]
fn the_question_of_the_agent_takes_the_choices_of_the_user() {
    use crate::core::shared::agent::Question;
    let q = |many| Question {
        field: "f".into(),
        text: "which".into(),
        choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
        many,
        other: None,
    };
    let mut th = Threads::default();
    th.entry("k").push(
        Item::Question(Box::new(app::Ask::new(7, vec![q(true), q(false)]))),
        testing::now(),
    );
    let choose = |th: &mut Threads, choice| {
        update(
            th,
            Msg::Choose {
                key: "k".into(),
                choice,
            },
            times::now(),
        )
    };
    choose(&mut th, Choice::Up);
    choose(&mut th, Choice::Toggle);
    choose(&mut th, Choice::Down);
    choose(&mut th, Choice::Toggle);
    assert!(
        choose(&mut th, Choice::Answer(String::new())).is_empty(),
        "one more question"
    );
    assert!(
        th.get("k").unwrap().asking().is_some(),
        "the question waits (ACT-4)"
    );
    let out = choose(&mut th, Choice::Answer("mine".into()));
    assert!(
        th.get("k").unwrap().asking().is_none(),
        "an answered question does not wait (ACT-4)"
    );
    assert!(
        matches!(&out[..], [Out::Reply { request: 7, picks: Some(p) }] if p[0].values == ["b", "a"] && p[1].own == "mine"),
        "{out:?}"
    );
    assert!(
        choose(&mut th, Choice::Cancel).is_empty(),
        "the question is done"
    );
    th.entry("k").push(
        Item::Question(Box::new(app::Ask::new(8, vec![q(false)]))),
        testing::now(),
    );
    assert!(matches!(
        &choose(&mut th, Choice::Cancel)[..],
        [Out::Reply {
            request: 8,
            picks: None
        }]
    ));
}

// COMP-4, ACT-4, ACT-5: the end of a turn closes the open question of the agent that the turn
// asked: it waits no more, and a later choice of the user gives no answer for the agent. A question
// of the board in the thread is no question of the turn, and still waits (BOARD-10).
#[test]
fn the_end_of_a_turn_closes_its_open_question() {
    use crate::core::shared::agent::Question;
    let q = Question {
        field: "f".into(),
        text: "which".into(),
        choices: vec![("a".into(), "A".into())],
        many: false,
        other: None,
    };
    let at = times::now();
    let ask = |th: &mut Threads, a: app::Ask| {
        let item = Item::Question(Box::new(a));
        update(
            th,
            Msg::Item {
                key: "k".into(),
                item,
            },
            at,
        )
    };
    let end = |th: &mut Threads| {
        let stop = "end_turn".to_string();
        let msg = Msg::TurnEnd {
            key: "k".into(),
            stop,
            held: false,
        };
        update(th, msg, at)
    };
    let choose = |th: &mut Threads, choice| {
        let msg = Msg::Choose {
            key: "k".into(),
            choice,
        };
        update(th, msg, at)
    };
    let mut th = Threads::default();
    ask(&mut th, app::Ask::in_turn(4, vec![q.clone()]));
    end(&mut th);
    assert!(
        th.get("k").unwrap().asking().is_none(),
        "the question of the turn waits no more"
    );
    let late = choose(&mut th, Choice::Answer(String::new()));
    assert!(late.is_empty(), "no answer after the turn: {late:?}");
    ask(&mut th, app::Ask::new(9, vec![q]));
    end(&mut th);
    assert!(
        th.get("k").unwrap().asking().is_some(),
        "the question of the board waits"
    );
}

// RESP-1: a question gets its number when it comes: an idle one goes with it, the ones that wait
// in the queue keep theirs when they leave it, and a question sent at once gets one too (the
// review of S12 step 5, P14-8).
#[test]
fn each_question_gets_its_own_number_when_it_comes() {
    let (mut th, at) = (Threads::default(), times::now());
    let unnumbered = |text: &str| Outgoing {
        n: 0,
        ..outgoing(text)
    };
    let dispatched = |outs: Vec<Out>| {
        outs.into_iter().find_map(|o| {
            if let Out::Dispatch { out, .. } = o {
                Some(out.n)
            } else {
                None
            }
        })
    };
    let first = dispatched(update(
        &mut th,
        Msg::Ask {
            key: "k".into(),
            out: unnumbered("one"),
            way: Way::Later,
        },
        at,
    ))
    .expect("an idle question goes");
    update(
        &mut th,
        Msg::Send {
            key: "k".into(),
            out: Outgoing {
                n: first,
                ..outgoing("one")
            },
            known: None,
        },
        at,
    );
    update(
        &mut th,
        Msg::Ask {
            key: "k".into(),
            out: unnumbered("two"),
            way: Way::Later,
        },
        at,
    );
    update(
        &mut th,
        Msg::Ask {
            key: "k".into(),
            out: unnumbered("three"),
            way: Way::Later,
        },
        at,
    );
    let queued: Vec<usize> = th.get("k").unwrap().queue.iter().map(|o| o.n).collect();
    assert_eq!(
        queued,
        [first + 1, first + 2],
        "the questions that wait have their numbers"
    );
    a_question_keeps_its_number(&mut th, first, at);
}

/// A question keeps its number when it leaves the queue, and a question sent at once gets the next.
fn a_question_keeps_its_number(th: &mut Threads, first: usize, at: At) {
    let unnumbered = |text: &str| Outgoing {
        n: 0,
        ..outgoing(text)
    };
    let dispatched = |outs: Vec<Out>| {
        outs.into_iter().find_map(|o| {
            if let Out::Dispatch { out, .. } = o {
                Some(out.n)
            } else {
                None
            }
        })
    };
    assert_eq!(
        dispatched(update(th, Msg::Next("k".into()), at)),
        Some(first + 1),
        "and keep them when they leave the queue"
    );
    update(
        th,
        Msg::Send {
            key: "j".into(),
            out: unnumbered("at once"),
            known: None,
        },
        at,
    );
    assert_eq!(
        th.get("j").unwrap().turn,
        Some(first + 3),
        "a question sent at once gets one too"
    );
    assert!(first > 0);
}

/// A thread `k` of `n` items: questions of the user, runs of commands that ended, answered
/// questions of the agent and messages of the agent.
fn long_thread(n: usize, t0: Instant) -> Threads {
    let mut th = Threads::default();
    let ask = || {
        let q = agent::Question {
            field: "f".into(),
            text: "Which?".into(),
            choices: vec![("a".into(), "A".into())],
            many: false,
            other: None,
        };
        let mut a = shared::Ask::new(1, vec![q]);
        a.done = true;
        Item::Question(Box::new(a))
    };
    let run = |i: usize| ToolUse {
        id: format!("t{i}"),
        title: format!("Run {i}"),
        kind: "execute".into(),
        state: ToolState::Done,
        started: Some(t0),
        ..Default::default()
    };
    let t = th.entry("k");
    for i in 0..n {
        let it = match i % 4 {
            0 => Item::User(format!("q{i}")),
            1 => Item::Tools {
                uses: vec![run(i)],
                started: t0,
                took: Some(Duration::from_secs(1)),
            },
            2 => ask(),
            _ => Item::Agent(format!("a{i}")),
        };
        t.push(it, t0);
    }
    th
}

/// The items that the changes of `f` moved in the thread `k` of `th`, which the list of the
/// thread counts (`Items::walked`): no walk through `iter` or `iter_from` counts.
fn walks(th: &mut Threads, f: impl FnOnce(&mut Threads)) -> usize {
    let walked = |th: &Threads| th.get("k").map_or(0, |t| t.items.walked());
    let before = walked(th);
    f(th);
    walked(th)
        .checked_sub(before)
        .expect("the list of the thread did not begin again")
}

/// The events of `walks_of_events`, each with what it is and its time: `end` for the end of the
/// turn, `at` for the others.
fn walked_events(at: At, end: At) -> Vec<(&'static str, Msg, At)> {
    let mut events = call_events(at);
    let key = || "k".to_string();
    events.extend([
        (
            "the end of a turn",
            Msg::TurnEnd {
                key: key(),
                stop: "end_turn".into(),
                held: false,
            },
            end,
        ),
        (
            "a question of the user",
            Msg::Send {
                key: key(),
                out: outgoing("next"),
                known: None,
            },
            at,
        ),
        (
            "a replay",
            Msg::Replay {
                key: key(),
                user: false,
                text: "earlier".into(),
            },
            at,
        ),
        (
            "a replay that joins",
            Msg::Replay {
                key: key(),
                user: false,
                text: " answer".into(),
            },
            at,
        ),
        (
            "a resumed session",
            Msg::Session {
                key: key(),
                id: "s".into(),
                resumed: true,
            },
            at,
        ),
    ]);
    events
}

/// The events of a turn up to its end: tool calls, a chunk, a question of the agent and its answer.
fn call_events(at: At) -> Vec<(&'static str, Msg, At)> {
    let key = || "k".to_string();
    let run = |state| ToolUse {
        kind: "execute".into(),
        ..tool("x", "Run tests", state)
    };
    let ask = agent::Question {
        field: "f".into(),
        text: "Which?".into(),
        choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())],
        many: false,
        other: None,
    };
    vec![
        (
            "a tool call",
            Msg::Tool {
                key: key(),
                tool: run(ToolState::Running),
            },
            at,
        ),
        (
            "a result of a call",
            Msg::Tool {
                key: key(),
                tool: tool("x", "", ToolState::Done),
            },
            at,
        ),
        (
            "an update of an early call",
            Msg::Tool {
                key: key(),
                tool: tool("t1", "", ToolState::Failed),
            },
            at,
        ),
        (
            "a chunk",
            Msg::Text {
                key: key(),
                text: "more".into(),
            },
            at,
        ),
        (
            "a question of the agent",
            Msg::Item {
                key: key(),
                item: Item::Question(Box::new(shared::Ask::new(2, vec![ask]))),
            },
            at,
        ),
        (
            "a choice",
            Msg::Choose {
                key: key(),
                choice: Choice::Down,
            },
            at,
        ),
        (
            "an answer",
            Msg::Choose {
                key: key(),
                choice: Choice::Answer(String::new()),
            },
            at,
        ),
    ]
}

/// The items that each event of a turn, a question and a resume moves in a thread of `n` items.
fn walks_of_events(n: usize) -> Vec<(&'static str, usize)> {
    let at = times::now();
    let end = At {
        instant: at.instant + Duration::from_secs(2),
        ..at
    };
    let mut th = long_thread(n, at.instant);
    let events = walked_events(at, end);
    events
        .into_iter()
        .map(|(what, msg, at)| {
            let walked = walks(&mut th, |th| drop(update(th, msg, at)));
            (what, walked)
        })
        .collect()
}

// ACT-1, ACT-4, CLAUDE-6: an event of the agent moves no other items of the list when it changes
// its item: a tool call, a result, a chunk, a question and its answer, the end of a turn, a replay
// and a resumed session; a thread of 4,000 items moves what a thread of 40 moves. The test counts
// only these moves (`Items::insert`): a walk through `iter` or `iter_from` in `update` does not
// show, nor do the reads of the thread through `&`. Since `WALKED` went (R1 11.1), no test guards
// against a walk of all items on each event.
#[test]
fn an_event_of_the_agent_moves_a_bounded_number_of_items() {
    let (short, long) = (walks_of_events(40), walks_of_events(4000));
    assert_eq!(short, long, "the moves do not grow with the thread");
    assert!(long.iter().all(|(_, n)| *n <= 2), "{long:?}");
}

/// A replay after a clear, with an item before it or with none, is in the conversation for the
/// name, and the name is asked while the turn runs.
fn replay_after_clear(before: bool, at: At) {
    let k = || "k".to_string();
    let mut th = Threads::default();
    if before {
        update(
            &mut th,
            Msg::Item {
                key: k(),
                item: Item::Info("x".into()),
            },
            at,
        );
    }
    update(
        &mut th,
        Msg::Started {
            key: k(),
            id: "c".into(),
            clear: true,
        },
        at,
    );
    update(
        &mut th,
        Msg::Send {
            key: k(),
            out: outgoing("question after clear"),
            known: None,
        },
        at,
    );
    update(
        &mut th,
        Msg::Replay {
            key: k(),
            user: false,
            text: "a replayed answer".into(),
        },
        at,
    );
    let items = &th.get("k").unwrap().items;
    let told = items.told(true).size_to_name();
    assert!(
        told.is_some(),
        "an item before: {before}: the name is asked while the turn runs"
    );
    let conversation = name_prompt(&[], items);
    assert!(
        conversation.contains("a replayed answer") && conversation.contains("question after clear"),
        "an item before: {before}: {conversation}"
    );
}

/// After a clear and a resumed session, the conversation for the name has the new turn only.
fn a_session_after_a_clear_has_no_old_turn(at: At) {
    let k = || "k".to_string();
    let mut th = Threads::default();
    update(
        &mut th,
        Msg::Send {
            key: k(),
            out: outgoing("q1"),
            known: None,
        },
        at,
    );
    update(
        &mut th,
        Msg::Text {
            key: k(),
            text: "old answer".into(),
        },
        at,
    );
    update(
        &mut th,
        Msg::TurnEnd {
            key: k(),
            stop: "end_turn".into(),
            held: false,
        },
        at,
    );
    update(
        &mut th,
        Msg::Started {
            key: k(),
            id: "c".into(),
            clear: true,
        },
        at,
    );
    update(
        &mut th,
        Msg::Session {
            key: k(),
            id: "s".into(),
            resumed: true,
        },
        at,
    );
    update(
        &mut th,
        Msg::Send {
            key: k(),
            out: outgoing("q2"),
            known: None,
        },
        at,
    );
    update(
        &mut th,
        Msg::Text {
            key: k(),
            text: "new answer".into(),
        },
        at,
    );
    let conversation = name_prompt(&[], &th.get("k").unwrap().items);
    assert!(
        conversation.contains("new answer") && !conversation.contains("old answer"),
        "{conversation}"
    );
}

// NAMES-1, NAMES-4: after `/clear`, the replayed messages of the new Claude session are in the
// conversation for the name, on an empty thread and on one with an item, and the name is asked while
// the turn runs; a message from before the `/clear` is not in the conversation, also after the line
// of a resumed session went in front.
#[test]
fn the_replay_after_a_clear_is_in_the_conversation_for_the_name() {
    let at = times::now();
    for before in [false, true] {
        replay_after_clear(before, at);
    }
    a_session_after_a_clear_has_no_old_turn(at);
}

// CLAUDE-6: the earlier messages of a session go before the question that waits, in their order:
// the replay, then the question.
#[test]
fn a_replay_goes_before_the_question_that_waits() {
    let (mut th, at) = (Threads::default(), times::now());
    update(
        &mut th,
        Msg::Send {
            key: "k".into(),
            out: outgoing("the question"),
            known: None,
        },
        at,
    );
    update(
        &mut th,
        Msg::Replay {
            key: "k".into(),
            user: true,
            text: "an old question".into(),
        },
        at,
    );
    update(
        &mut th,
        Msg::Replay {
            key: "k".into(),
            user: false,
            text: "an old ".into(),
        },
        at,
    );
    update(
        &mut th,
        Msg::Replay {
            key: "k".into(),
            user: false,
            text: "answer".into(),
        },
        at,
    );
    let texts: Vec<String> = th
        .get("k")
        .unwrap()
        .items
        .iter()
        .map(|it| {
            if let Item::User(s) | Item::Agent(s) = it {
                s.clone()
            } else {
                String::new()
            }
        })
        .collect();
    assert_eq!(texts, ["an old question", "an old answer", "the question"]);
}

// ACT-1: the end of a turn gives each run of tools that runs its time, also when an item came
// between two of them with no end of the first (a replay chunk).
#[test]
fn the_end_of_a_turn_times_each_open_run() {
    let (mut th, at) = (Threads::default(), times::now());
    let end = At {
        instant: at.instant + Duration::from_secs(2),
        ..at
    };
    update(
        &mut th,
        Msg::Tool {
            key: "k".into(),
            tool: tool("1", "Read a", ToolState::Pending),
        },
        at,
    );
    update(
        &mut th,
        Msg::Replay {
            key: "k".into(),
            user: false,
            text: "a replayed chunk".into(),
        },
        at,
    );
    update(
        &mut th,
        Msg::Tool {
            key: "k".into(),
            tool: tool("2", "Read b", ToolState::Pending),
        },
        at,
    );
    let items = &th.get("k").unwrap().items;
    assert_eq!(
        items.open_tools().len(),
        2,
        "two runs run: {:?}",
        items.to_vec()
    );
    update(
        &mut th,
        Msg::TurnEnd {
            key: "k".into(),
            stop: "end_turn".into(),
            held: false,
        },
        end,
    );
    let items = th.get("k").unwrap().items.to_vec();
    let timed = items
        .iter()
        .filter(|it| matches!(it, Item::Tools { took: Some(_), .. }))
        .count();
    assert_eq!(
        (timed, th.get("k").unwrap().items.open_tools().len()),
        (2, 0),
        "{items:?}"
    );
}

// COMP-4, ACT-2, HANDOFF-6: the news of a thread whose late turn the chat ended tells that it is
// late, until the end of that turn takes it back; the news of a busy thread is kept.
#[test]
fn the_news_of_a_dropped_turn_tells_that_it_is_late() {
    let (mut th, at) = (Threads::default(), times::now());
    let news = |th: &mut Threads| update(th, Msg::News { key: "k".into() }, at);
    assert!(news(&mut th).is_empty(), "no thread");
    th.entry("k").busy = Some(at.instant);
    assert!(news(&mut th).is_empty());
    assert_eq!(th.get("k").unwrap().news, Some(at.instant));
    th.entry("j").busy = Some(at.instant);
    update(&mut th, Msg::Late { key: "k".into() }, at);
    assert!(matches!(&news(&mut th)[..], [Out::Late]));
    let other = update(&mut th, Msg::News { key: "j".into() }, at);
    assert!(other.is_empty(), "only the thread of the late turn is late");
    update(&mut th, Msg::Undrop("k".into()), at);
    assert!(news(&mut th).is_empty(), "the turn ended");
}

// MSG-3, COMP-4, ACT-2 (#362): the messages of the transcript hold no time: a turn starts, gets
// news, times its tools and ends at the times of the updates.
#[test]
fn the_transcript_takes_the_time_of_the_update() {
    let (mut th, t0) = (Threads::default(), times::now().instant);
    let at = |secs| times::at(t0 + Duration::from_secs(secs));
    update(
        &mut th,
        Msg::Send {
            key: "k".into(),
            out: outgoing("one"),
            known: None,
        },
        at(0),
    );
    update(&mut th, Msg::News { key: "k".into() }, at(1));
    let t = th.get("k").unwrap();
    assert!(
        t.busy == Some(t0) && t.news == Some(t0 + Duration::from_secs(1)),
        "the turn starts at 0 s and has news at 1 s"
    );
    update(
        &mut th,
        Msg::Tool {
            key: "k".into(),
            tool: tool("1", "Read", ToolState::Pending),
        },
        at(2),
    );
    update(
        &mut th,
        Msg::Item {
            key: "k".into(),
            item: Item::Info("blocked".into()),
        },
        at(5),
    );
    update(
        &mut th,
        Msg::Tool {
            key: "k".into(),
            tool: tool("2", "Edit", ToolState::Pending),
        },
        at(6),
    );
    update(
        &mut th,
        Msg::TurnEnd {
            key: "k".into(),
            stop: "end_turn".into(),
            held: false,
        },
        at(10),
    );
    let took: Vec<_> = th
        .get("k")
        .unwrap()
        .items
        .iter()
        .filter_map(|it| {
            if let Item::Tools { took, .. } = it {
                *took
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        took,
        [Duration::from_secs(3), Duration::from_secs(4)],
        "each run of tools ends at the time of the next update"
    );
}

/// The items of a thread, each with the second of its update.
fn timed_items() -> Vec<(Msg, u64)> {
    use crate::core::shared::session::Message;
    let k = || "k".to_string();
    let cli = |message| Msg::Cli { key: k(), message };
    vec![
        (
            Msg::User {
                key: k(),
                text: "why".into(),
            },
            3,
        ),
        (
            Msg::Text {
                key: k(),
                text: "because".into(),
            },
            9,
        ),
        (cli(Message::Text("done".into())), 16),
        (cli(Message::Prompt("typed there".into())), 25),
        (cli(Message::Answer("answered".into())), 35),
        (
            Msg::ToCli {
                key: k(),
                sent: "go".into(),
                shown: "go".into(),
                info: None,
            },
            46,
        ),
        (Msg::Late { key: k() }, 58),
    ]
}

// MSG-3, COMP-4, ACT-1, HANDOFF-6, CLIMSG-1, CLIMSG-9 (#362): the question of the user, a chunk,
// the messages of Claude Code (a text, a question typed there, an answer), a question sent to it
// and the stop of a late turn end the run of tools before them at the time of their update; a tool
// call of Claude Code starts its run at that time, and a held question starts its turn at it.
#[test]
fn the_items_and_a_held_turn_take_the_time_of_the_update() {
    use crate::core::shared::session::Message;
    let (mut th, t0) = (Threads::default(), times::now().instant);
    let at = |secs| times::at(t0 + Duration::from_secs(secs));
    let k = || "k".to_string();
    let cli = |message| Msg::Cli { key: k(), message };
    let items = timed_items();
    let mut start = 0;
    for (n, (msg, secs)) in items.into_iter().enumerate() {
        update(
            &mut th,
            Msg::Tool {
                key: k(),
                tool: tool(&n.to_string(), "Read", ToolState::Pending),
            },
            at(start),
        );
        update(&mut th, msg, at(secs));
        start = secs + 1;
    }
    update(
        &mut th,
        cli(Message::Tool {
            id: "c".into(),
            title: "Read".into(),
            kind: "read".into(),
        }),
        at(60),
    );
    update(
        &mut th,
        Msg::Item {
            key: k(),
            item: Item::Info("after".into()),
        },
        at(72),
    );
    let took: Vec<_> = th
        .get("k")
        .unwrap()
        .items
        .iter()
        .filter_map(|it| {
            if let Item::Tools { took, .. } = it {
                *took
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        took,
        [3, 5, 6, 8, 9, 10, 11, 12].map(Duration::from_secs),
        "each item ends the run before it, and a tool call of Claude Code starts its run, at the time of its update"
    );
    a_held_turn_starts_at_its_update(&mut th, t0);
}

/// A held turn starts at the time of its update.
fn a_held_turn_starts_at_its_update(th: &mut Threads, t0: Instant) {
    let at = |secs| times::at(t0 + Duration::from_secs(secs));
    update(
        th,
        Msg::Hold {
            key: "h".into(),
            out: outgoing("fork"),
        },
        at(80),
    );
    let held = th.get("h").unwrap();
    assert_eq!(
        (held.busy, held.news),
        (
            Some(t0 + Duration::from_secs(80)),
            Some(t0 + Duration::from_secs(80))
        ),
        "the held turn starts at 80 s"
    );
}

// CORE-3, COMP-3, INTER-9 (decision D3 of #188): a test asks for the file of a step at its line,
// as a click on it does; the transcript tells its parent, which reads the file, and keeps no
// thread for it.
#[test]
fn the_file_of_a_step_goes_to_the_parent() {
    let mut th = Threads::default();
    let out = update(
        &mut th,
        Msg::OpenStepFile {
            place: "docs/a.md".into(),
            line: Some(3),
        },
        times::now(),
    );
    assert!(
        matches!(&out[..], [Out::OpenStepFile { place, line: Some(3) }] if place == "docs/a.md"),
        "{out:?}"
    );
    assert!(th.values().next().is_none(), "no thread");
}

/// The thread `to` shows the history of the thread `from` (FORK-24).
fn share(from: &str, to: &str) -> Msg {
    Msg::Share {
        from: from.into(),
        to: to.into(),
    }
}

/// The items of the thread `key` as text.
fn shown(th: &Threads, key: &str) -> String {
    format!("{:?}", th.get(key).unwrap().items.to_vec())
}

// COMP-4, FORK-1, FORK-24: the history of a thread goes before the items of the fork, in its
// order, with no copy: the fork refers to the items of the thread. A question of the agent that
// waits for an answer stays in the thread only, and the thread does not change.
#[test]
fn a_fork_shares_the_ended_items_of_its_thread() {
    let (mut th, now) = (Threads::default(), testing::now());
    let waits = Item::Question(Box::new(app::Ask::new(3, Vec::new())));
    let thread = [
        Item::User("first".into()),
        Item::Agent("answer".into()),
        waits,
    ];
    thread.into_iter().for_each(|i| th.entry("k").push(i, now));
    th.entry("f").push(Item::User("go".into()), now);
    assert!(update(&mut th, share("k", "f"), times::now()).is_empty());
    assert_eq!(
        shown(&th, "f"),
        r#"[User("first"), Agent("answer"), User("go")]"#
    );
    let (k, f) = (&th.get("k").unwrap().items, &th.get("f").unwrap().items);
    for i in 0..2 {
        let (a, b) = (k.shared(i).unwrap(), f.shared(i).unwrap());
        assert!(Rc::ptr_eq(&a, &b), "item {i} is shared, not copied");
    }
    assert_eq!(k.len(), 3, "the thread does not change");
}

/// The question `q` goes to the thread `k` now.
fn ask_k(q: &str) -> Msg {
    Msg::Send {
        key: "k".into(),
        out: outgoing(q),
        known: None,
    }
}

/// The agent says `t` in the thread `k`.
fn text_k(t: &str) -> Msg {
    Msg::Text {
        key: "k".into(),
        text: t.into(),
    }
}

/// The turn of the thread `k` ends.
fn end_k() -> Msg {
    Msg::TurnEnd {
        key: "k".into(),
        stop: "end_turn".into(),
        held: false,
    }
}

// COMP-4, FORK-13, FORK-24: a fork made while a turn of its thread runs shows the turns that
// ended and the question of the running turn, not its half answer; the end of the turn changes
// nothing; a new share, as a new fork of the agent session makes it (B-1 of #132), takes the
// place of the old history and keeps the own items of the fork.
#[test]
fn a_fork_in_a_turn_shows_the_question_of_the_turn() {
    let (mut th, at) = (Threads::default(), times::now());
    let turn = [ask_k("first"), text_k("one"), end_k(), ask_k("second")];
    turn.into_iter()
        .chain([text_k("tw"), share("k", "f")])
        .for_each(|m| drop(update(&mut th, m, at)));
    let made = r#"[User("first"), Agent("one"), User("second")]"#;
    assert_eq!(shown(&th, "f"), made);
    for m in [text_k("o"), end_k()] {
        update(&mut th, m, at);
    }
    assert_eq!(shown(&th, "f"), made, "the end of the turn changes nothing");
    th.entry("f").push(Item::User("own".into()), testing::now());
    update(&mut th, share("k", "f"), at);
    assert_eq!(
        shown(&th, "f"),
        r#"[User("first"), Agent("one"), User("second"), Agent("two"), User("own")]"#
    );
}

// COMP-4, FORK-13, FORK-24 (review of #132, B-3): a message of the user that the agent tells in a
// turn, after an info, goes after the question of the turn; the fork still shows the history up
// to that question.
#[test]
fn a_fork_in_a_turn_shows_its_question_also_after_a_told_message() {
    let (mut th, at) = (Threads::default(), times::now());
    let info = Msg::Item {
        key: "k".into(),
        item: Item::Info("compacting".into()),
    };
    let told = Msg::User {
        key: "k".into(),
        text: "told".into(),
    };
    let turn = [ask_k("first"), text_k("one"), end_k(), ask_k("second")];
    let rest = [info, told, text_k("tw"), share("k", "f")];
    turn.into_iter()
        .chain(rest)
        .for_each(|m| drop(update(&mut th, m, at)));
    assert!(
        shown(&th, "k").ends_with(r#"User("told"), Agent("tw")]"#),
        "{}",
        shown(&th, "k")
    );
    assert_eq!(
        shown(&th, "f"),
        r#"[User("first"), Agent("one"), User("second")]"#
    );
}

// COMP-4, FORK-24, ASIDE-18, NOTE-27: the first question of a fork leaves its thread when the fork
// fails, with its number, and the shared history stays; a question of the parent with the same
// text stays in it. The next fork shares the thread as it is then, in the place of the old history
// (B-1 of #132).
#[test]
fn a_fork_keeps_its_shared_history_when_its_first_question_leaves() {
    let (mut th, now) = (Threads::default(), testing::now());
    let at = times::now();
    [Item::User("go".into()), Item::Agent("one".into())]
        .into_iter()
        .for_each(|i| th.entry("k").push(i, now));
    th.entry("f").push(Item::User("go".into()), now);
    let unsend = || Msg::Unsend {
        key: "f".into(),
        question: "go".into(),
    };
    update(&mut th, share("k", "f"), at);
    th.entry("f").turn = Some(7);
    let gone = update(&mut th, unsend(), at);
    assert!(
        matches!(&gone[..], [Out::Withdrawn { ns, .. }, Out::Unsent { .. }] if ns == &[7]),
        "the number of the question that leaves goes up (NOTE-27): {gone:?}"
    );
    assert_eq!(shown(&th, "f"), r#"[User("go"), Agent("one")]"#);
    th.entry("k").push(Item::Agent("two".into()), now);
    th.entry("f").push(Item::User("go".into()), now);
    update(&mut th, share("k", "f"), at);
    assert_eq!(
        shown(&th, "f"),
        r#"[User("go"), Agent("one"), Agent("two"), User("go")]"#
    );
}
