//! What the agent group does itself with a question that did not go and with its side chats when
//! a fork is refused or the agent stops (ADR 0048, rule 2; COMP-4): a model and a message, and
//! its model and its out-messages.
use crate::core::agent::connection::{self, link};
use crate::core::agent::{Agent, Heard, Msg, NotSent, Out, Wish, support};
use crate::core::app;
use crate::core::shared::Outgoing;
use crate::core::shared::agent::Event;
use crate::core::shared::{At, Item};
use crate::core::times;

fn now() -> At {
    times::now()
}

fn question(q: &str) -> Outgoing {
    Outgoing {
        question: q.into(),
        text: q.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    }
}

/// The error that the group heard for the thread `key`, and whether the root heard the question
/// that did not go after it.
fn not_sent(outs: &[Out], key: &str) -> (Option<String>, bool) {
    let error = outs
        .iter()
        .position(|o| matches!(o, Out::Heard(Heard::Error { key: Some(k), .. }) if k == key));
    let heard = outs
        .iter()
        .position(|o| matches!(o, Out::Heard(Heard::NotSent { key: k }) if k == key));
    let text = error.and_then(|i| match &outs[i] {
        Out::Heard(Heard::Error { text, .. }) => Some(text.clone()),
        _ => None,
    });
    (text, error.zip(heard).is_some_and(|(e, h)| e < h))
}

// COMMAND-7, S72-10: a question that did not go says so in its thread, with the reason, and says
// that the questions of its queue went back too while the thread has a queue; the root then takes
// the queue and ends the turn.
#[test]
fn the_group_says_why_a_question_did_not_go() {
    let key = app::session_key(0);
    let mut g = Agent::default();
    let because = || Msg::QuestionNotSent(NotSent::because(key.clone(), "disk full".into()));
    let (text, heard) = not_sent(&g.update(because(), now()), &key);
    let text = text.expect("the error of the thread");
    assert!(
        text.contains("(disk full)") && !text.contains("went back"),
        "{text}"
    );
    assert!(heard, "the root hears it after the error");
    support::busy(&mut g, &key, "first", now());
    g.update(Msg::thread_ask(key.clone(), question("next")), now());
    let (text, _) = not_sent(&g.update(because(), now()), &key);
    assert!(text.is_some_and(|t| t.contains("the questions after it went back")));
}

// S72-10, CLAUDE-47: the last question of the thread goes back into the input of the session of
// the thread, else into the input that the root names.
#[test]
fn the_question_that_did_not_go_goes_back_into_its_input() {
    let mut g = Agent::default();
    let key = app::session_key(2);
    support::items(&mut g, &key, [Item::User("why".into())], now());
    let back = |key: &str| Wish::QuestionBack {
        key: key.into(),
        fallback: 4,
    };
    g.update(Msg::Wish(back(&key)), now());
    assert_eq!(g.input_text(2), "why");
    support::items(&mut g, "other", [Item::User("how".into())], now());
    g.update(Msg::Wish(back("other")), now());
    assert_eq!(g.input_text(4), "how");
}

/// The group of an agent that copies sessions, with a side chat of agent session 0, and its key
/// and the slot of its input.
fn with_side() -> (Agent, String, usize) {
    let mut g = Agent::default();
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(Msg::Connection(connection::Msg::Link(start)), now());
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
    };
    g.update(Msg::Connection(connection::Msg::Link(ready)), now());
    let opened = g.update(Msg::side_open(0), now());
    let (key, input) = opened
        .into_iter()
        .find_map(|o| match o {
            Out::SideOpened { key, input } => Some((key, input)),
            _ => None,
        })
        .expect("the side chat opens");
    (g, key, input)
}

// ASIDE-6: the agent cannot fork: the tab closes, its draft goes back into the input of its
// thread, and the thread says why; the root hears nothing of it.
#[test]
fn a_refused_fork_closes_its_tab_and_gives_its_draft_back() {
    let (mut g, key, input) = with_side();
    g.update(Msg::input_type(input, "draft".into()), now());
    let refused = Event::Refused {
        key: key.clone(),
        text: "cannot fork".into(),
    };
    let outs = g.update(Msg::Event(refused), now());
    assert!(!outs.iter().any(|o| matches!(o, Out::Heard(_))), "{outs:?}");
    assert!(g.side_tabs(0).is_empty(), "the tab closed");
    assert!(g.input_text(0).contains("draft"));
    let thread = g.threads().get(&app::session_key(0)).expect("the thread");
    assert!(
        thread
            .items
            .iter()
            .any(|i| matches!(i, Item::Error(t) if t == "cannot fork"))
    );
}

// ASIDE-24, ASIDE-2: when the agent stops, each side chat stays, and its thread forgets the
// session of its fork, so that its next question goes to a new fork.
#[test]
fn the_side_chats_forget_their_forks_when_the_agent_stops() {
    let (mut g, key, _) = with_side();
    g.update(Msg::thread_session(key.clone(), "abc".into(), false), now());
    g.update(Msg::Wish(Wish::ReopenSides), now());
    assert_eq!(g.side_tabs(0).len(), 1, "the tab stays");
    let thread = g.threads().get(&key);
    assert!(thread.is_none_or(|t| t.session.is_none()));
}

fn side_refork(g: &mut Agent, key: &str) -> Option<String> {
    let outs = g.update(Msg::side_take_refork(key.to_string()), now());
    outs.into_iter().find_map(|o| match o {
        Out::SideRefork(from) => Some(from),
        _ => None,
    })
}

// ASIDE-2, ASIDE-24: the next question of a side chat after the stop of the agent forks the
// session that its thread had.
#[test]
fn a_side_chat_forks_its_old_session_after_the_agent_stops() {
    let (mut g, key, _) = with_side();
    g.update(Msg::thread_session(key.clone(), "abc".into(), false), now());
    g.update(Msg::Wish(Wish::ReopenSides), now());
    assert_eq!(side_refork(&mut g, &key).as_deref(), Some("abc"));
}

// FORK-13, ASIDE-24: a fork whose first question waited for the end of the turn of its thread
// waits no more when the agent stops: the end of a later turn sends it nothing.
#[test]
fn a_fork_waits_no_more_when_the_agent_stops() {
    use crate::text::session_ids as ids;
    let (mut g, _, _) = with_side();
    g.update(Msg::side_open_fork(0, ids::fork(0, 1), false), now());
    let fork = g
        .side_tabs(0)
        .into_iter()
        .find(|t| t.fork.is_some())
        .expect("the fork");
    g.update(Msg::side_waits(fork.key.clone(), true), now());
    g.update(Msg::Wish(Wish::ReopenSides), now());
    let outs = g.update(Msg::side_turn_ended(0), now());
    let goes = outs
        .iter()
        .any(|o| matches!(o, Out::SidesGo(keys) if keys.contains(&fork.key)));
    assert!(!goes, "{outs:?}");
}

// ASIDE-18, ASIDE-24: a first question that waited for the fork of its tab goes back into the
// input of the tab when the agent stops.
#[test]
fn the_first_question_of_a_side_chat_goes_back_when_the_agent_stops() {
    let (mut g, key, input) = with_side();
    g.update(Msg::thread_hold(key.clone(), question("first")), now());
    let forking = Msg::side_forking(key.clone(), Box::new(question("first")), false);
    g.update(forking, now());
    g.update(Msg::Wish(Wish::ReopenSides), now());
    assert!(
        g.input_text(input).contains("first"),
        "{}",
        g.input_text(input)
    );
}

// BG-15, ASIDE-3, #94: the first question of a tab, held while its fork is made, goes when the
// fork is there, with the notes for the agent of its thread before its text; it goes once.
#[test]
fn the_first_question_of_a_tab_takes_the_notes_of_its_thread() {
    use crate::core::agent::Scan;
    use crate::core::agent::background_work::background::{Bg, Msg as BgMsg};
    let (mut g, key, _) = with_side();
    let at = now();
    let bg = Bg {
        pgid: 7,
        label: "job 7".into(),
        started: at.instant,
        key: key.clone(),
        stopping: None,
    };
    g.update(Msg::Work(BgMsg::Found(vec![bg]).into()), at);
    g.update(Msg::stop_process(7), at);
    g.update(Msg::from(Scan::scanned(1, Vec::new(), Vec::new())), at);
    g.update(Msg::thread_hold(key.clone(), question("first")), at);
    let forking = Msg::side_forking(key.clone(), Box::new(question("first")), false);
    g.update(forking, at);
    let mut first = || {
        let outs = g.update(Msg::Wish(Wish::SideFirst(key.clone())), at);
        outs.into_iter().find_map(|o| match o {
            Out::SidePending(first) => Some(first.text),
            _ => None,
        })
    };
    let note =
        "The user stopped the background process `job 7` in zendo: it did not end by itself.";
    assert_eq!(first(), Some(format!("{note}\n\nfirst")));
    assert_eq!(first(), None, "the first question goes once");
}
