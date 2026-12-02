//! The transcript without an app (COMP-4).
use super::*;
use std::time::Duration;

fn tool(id: &str, title: &str, state: ToolState) -> ToolUse {
    ToolUse { id: id.into(), title: title.into(), kind: "read".into(), state, ..Default::default() }
}

fn outgoing(text: &str) -> Outgoing {
    Outgoing { question: text.into(), text: text.into(), attach: vec![], sent: None, command: false, n: 1, fresh: false }
}

// COMP-4, ACT-2: the answer of the agent streams into one message; a tool call joins a run of
// tools, an update only moves it forward, and its end asks the parent to reload.
#[test]
fn the_answer_and_the_tool_calls_go_into_the_thread() {
    let (mut th, t0) = (Threads::default(), Instant::now());
    let key = || "k".to_string();
    update(&mut th, Msg::User { key: key(), text: "why".into(), now: t0 });
    update(&mut th, Msg::Thought { key: key() });
    assert!(th.get("k").unwrap().thinking);
    update(&mut th, Msg::Text { key: key(), text: "  Be".into(), now: t0 });
    update(&mut th, Msg::Text { key: key(), text: "cause".into(), now: t0 });
    assert!(matches!(&th.get("k").unwrap().items[..], [Item::User(_), Item::Agent(s)] if s == "Because"));
    assert!(update(&mut th, Msg::Tool { key: key(), tool: tool("1", "Read a.rs", ToolState::Pending), now: t0 }).is_empty());
    let done = update(&mut th, Msg::Tool { key: key(), tool: tool("1", "", ToolState::Done), now: t0 });
    assert!(matches!(done[..], [Out::Reload]));
    update(&mut th, Msg::Tool { key: key(), tool: tool("1", "", ToolState::Pending), now: t0 });
    assert!(matches!(&th.get("k").unwrap().items[2], Item::Tools { uses, .. } if uses[0].title == "Read a.rs" && uses[0].state == ToolState::Done));
    assert!(update(&mut th, Msg::Tool { key: key(), tool: tool("2", "", ToolState::Done), now: t0 }).len() == 1, "an unknown call without a title shows nothing");
    assert_eq!(th.get("k").unwrap().items.len(), 3);
}

// COMP-4, CLAUDE-5, CLAUDE-40, CLAUDE-66: a session with a question is kept; the end of a turn
// times the tools and gives the next message of the queue; a held turn ends its hold.
#[test]
fn the_end_of_a_turn_gives_the_next_message() {
    let (mut th, t0) = (Threads::default(), Instant::now());
    let at = At { instant: t0 + Duration::from_secs(2), local: chrono::Local::now() };
    assert!(update(&mut th, Msg::Session { key: "k".into(), id: "s1".into(), resumed: true }).is_empty(), "no question yet");
    th.entry("k").busy = Some(t0);
    assert!(matches!(&update(&mut th, Msg::Session { key: "k".into(), id: "s1".into(), resumed: false })[..], [Out::KeepSession(k)] if k == "k"));
    update(&mut th, Msg::Tool { key: "k".into(), tool: tool("1", "Read", ToolState::Pending), now: t0 });
    th.entry("k").queue.push(outgoing("next"));
    let out = update(&mut th, Msg::TurnEnd { key: "k".into(), stop: "cancelled".into(), held: false, now: at });
    assert!(matches!(&out[..], [Out::Ended { next: Some(o), follows: true, .. }] if o.text == "next"));
    let t = th.get("k").unwrap();
    assert!(t.busy.is_none() && t.queue.is_empty());
    assert!(matches!(&t.items[..], [Item::Info(r), Item::Tools { took: Some(d), .. }, Item::Info(s)] if r.starts_with("resumed") && *d == Duration::from_secs(2) && s == "stopped"), "{:?}", t.items);
    let held = update(&mut th, Msg::TurnEnd { key: "k".into(), stop: "end_turn".into(), held: true, now: at });
    assert!(matches!(&held[..], [Out::Held(k)] if k == "k"));
}

// COMP-4, CLAUDE-5, CLAUDE-66: a question waits in the queue while a turn runs; sent, it shows in
// the thread, its turn runs, and the session of the thread is kept before the prompt goes.
#[test]
fn a_question_waits_or_goes_to_the_agent() {
    let (mut th, t0) = (Threads::default(), Instant::now());
    assert!(matches!(&update(&mut th, Msg::Ask { key: "k".into(), out: outgoing("one") })[..], [Out::Dispatch { out, .. }] if out.text == "one"));
    assert!(matches!(&update(&mut th, Msg::Send { key: "k".into(), out: outgoing("one"), known: None, now: t0 })[..], [Out::Prompt { text, .. }] if text == "one"), "no session to keep yet");
    let t = th.get("k").unwrap();
    assert!(t.busy == Some(t0) && t.turn == Some(1) && t.primed && matches!(&t.items[..], [Item::User(q)] if q == "one"));
    assert!(update(&mut th, Msg::Ask { key: "k".into(), out: outgoing("two") }).is_empty(), "the turn runs");
    assert_eq!(th.get("k").unwrap().queue.len(), 1);
    th.entry("k").session = Some("s1".into());
    let sent = update(&mut th, Msg::Send { key: "k".into(), out: outgoing("two"), known: None, now: t0 });
    assert!(matches!(&sent[..], [Out::KeepSession(_), Out::Prompt { .. }]));
}

// COMP-4, CLIMSG-1, CLIMSG-4, CLIMSG-9, SESSIONS-4: a question that the chat sent to Claude Code
// shows once; its tool calls between two texts are one item; its answer ends the turn.
#[test]
fn the_messages_of_claude_code_go_into_the_thread() {
    use crate::session::Message;
    let (mut th, t0) = (Threads::default(), Instant::now());
    let cli = |m: Message| Msg::Cli { key: "k".into(), message: m, now: t0 };
    update(&mut th, Msg::ToCli { key: "k".into(), sent: "fix it".into(), shown: "fix it".into(), info: Some("sent to the tool; it queues the message while it works".into()), now: t0 });
    update(&mut th, cli(Message::Prompt("fix it".into())));
    update(&mut th, cli(Message::Prompt("typed there".into())));
    for id in ["1", "2"] {
        update(&mut th, cli(Message::Tool { id: id.into(), title: "Read".into(), kind: "read".into() }));
    }
    assert!(matches!(&update(&mut th, cli(Message::Answer("done".into())))[..], [Out::CliAnswered(k)] if k == "k"));
    let items = &th.get("k").unwrap().items;
    assert!(matches!(&items[..], [Item::User(_), Item::Info(_), Item::User(t), Item::Tools { uses, .. }, Item::Agent(a)] if t == "typed there" && uses.len() == 2 && a == "done"), "{items:?}");
}

// COMP-4, HISTORY-2, HISTORY-10, HANDOFF-6, CLAUDE-47: a new thread keeps the queue when it is
// asked to; the queue goes back to the input; a thread opens once; a late turn ends the thread.
#[test]
fn a_new_thread_keeps_its_queue_and_a_late_turn_ends() {
    let (mut th, t0) = (Threads::default(), Instant::now());
    th.entry("k").queue.extend([outgoing("one"), outgoing("two")]);
    th.entry("k").session = Some("s1".into());
    update(&mut th, Msg::Fresh { key: "k".into(), keep_queue: true });
    assert!(th.get("k").unwrap().session.is_none() && th.get("k").unwrap().queue.len() == 2);
    assert!(matches!(&update(&mut th, Msg::Next("k".into()))[..], [Out::Dispatch { out, .. }] if out.text == "one"));
    assert!(matches!(&update(&mut th, Msg::TakeQueue("k".into()))[..], [Out::Queued { parts, .. }] if parts == &["two"]));
    assert!(update(&mut th, Msg::TakeQueue("k".into())).is_empty());
    assert!(matches!(&update(&mut th, Msg::Open("k".into()))[..], [Out::Open(_)]));
    assert!(update(&mut th, Msg::Open("k".into())).is_empty(), "once");
    th.entry("k").busy = Some(t0);
    update(&mut th, Msg::Late { key: "k".into(), now: t0 });
    let t = th.get("k").unwrap();
    assert!(t.busy.is_none() && t.dropped && matches!(t.items.last(), Some(Item::Info(s)) if s == "stopped"));
    update(&mut th, Msg::Undrop("k".into()));
    update(&mut th, Msg::Fresh { key: "k".into(), keep_queue: false });
    assert!(th.get("k").is_none(), "the thread goes");
}

// COMP-4, CLAUDE-5, CLAUDE-40: the prompt resumes the session that the repository kept before the
// question, not one that the thread opened since.
#[test]
fn the_prompt_resumes_the_session_that_was_kept() {
    let mut th = Threads::default();
    th.entry("k").session = Some("opened".into());
    let out = update(&mut th, Msg::Send { key: "k".into(), out: outgoing("one"), known: None, now: Instant::now() });
    assert!(matches!(&out[..], [Out::KeepSession(_), Out::Prompt { known: None, .. }]), "{out:?}");
}

// COMP-4, ACT-4, ACT-5: the cursor moves over the choices; a question with many answers takes
// several; the answer goes after the last question; a cancel ends it without picks.
#[test]
fn the_question_of_the_agent_takes_the_choices_of_the_user() {
    use crate::agent::Question;
    let q = |many| Question { field: "f".into(), text: "which".into(), choices: vec![("a".into(), "A".into()), ("b".into(), "B".into())], many, other: None };
    let mut th = Threads::default();
    th.entry("k").push(Item::Question(Box::new(crate::core::app::Ask::new(7, vec![q(true), q(false)]))), Instant::now());
    let choose = |th: &mut Threads, choice| update(th, Msg::Choose { key: "k".into(), choice });
    choose(&mut th, Choice::Up);
    choose(&mut th, Choice::Toggle);
    choose(&mut th, Choice::Down);
    choose(&mut th, Choice::Toggle);
    assert!(choose(&mut th, Choice::Answer(String::new())).is_empty(), "one more question");
    let out = choose(&mut th, Choice::Answer("mine".into()));
    assert!(matches!(&out[..], [Out::Reply { request: 7, picks: Some(p) }] if p[0].values == ["b", "a"] && p[1].own == "mine"), "{out:?}");
    assert!(choose(&mut th, Choice::Cancel).is_empty(), "the question is done");
    th.entry("k").push(Item::Question(Box::new(crate::core::app::Ask::new(8, vec![q(false)]))), Instant::now());
    assert!(matches!(&choose(&mut th, Choice::Cancel)[..], [Out::Reply { request: 8, picks: None }]));
}

// RESP-1: a question gets its number when it comes: an idle one goes with it, the ones that wait
// in the queue keep theirs when they leave it, and a question sent at once gets one too (the
// review of S12 step 5, P14-8).
#[test]
fn each_question_gets_its_own_number_when_it_comes() {
    let (mut th, t0) = (Threads::default(), Instant::now());
    let unnumbered = |text: &str| Outgoing { n: 0, ..outgoing(text) };
    let dispatched = |outs: Vec<Out>| outs.into_iter().find_map(|o| if let Out::Dispatch { out, .. } = o { Some(out.n) } else { None });
    let first = dispatched(update(&mut th, Msg::Ask { key: "k".into(), out: unnumbered("one") })).expect("an idle question goes");
    update(&mut th, Msg::Send { key: "k".into(), out: Outgoing { n: first, ..outgoing("one") }, known: None, now: t0 });
    update(&mut th, Msg::Ask { key: "k".into(), out: unnumbered("two") });
    update(&mut th, Msg::Ask { key: "k".into(), out: unnumbered("three") });
    let queued: Vec<usize> = th.get("k").unwrap().queue.iter().map(|o| o.n).collect();
    assert_eq!(queued, [first + 1, first + 2], "the questions that wait have their numbers");
    assert_eq!(dispatched(update(&mut th, Msg::Next("k".into()))), Some(first + 1), "and keep them when they leave the queue");
    update(&mut th, Msg::Send { key: "j".into(), out: unnumbered("at once"), known: None, now: t0 });
    assert_eq!(th.get("j").unwrap().turn, Some(first + 3), "a question sent at once gets one too");
    assert!(first > 0);
}
