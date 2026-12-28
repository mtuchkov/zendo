use super::{App, Question, Then, close_fork, ids, io, open_tab, session_key, sides_msg};
use crate::core::agent;
use crate::core::app::cmd::Cmd;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{ALL_KEY, chat, events, step};
use crate::core::shared::Outgoing;
use crate::core::shared::agent::ForkCmd;
use crate::core::shared::agent::ForkTold as Told;
use crate::core::shared::agent::{self as agent_types, Event, fork_key};
use crate::core::times;

/// The ticket of the question for the number of a fork of agent session 0 among `cmds`.
fn number_asked(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Number {
            parent: 0,
            start: 0,
            ticket,
        })) => Some(*ticket),
        _ => None,
    })
}

/// The answer of the runtime with the number `n` for the question `ticket`, as the runtime gives
/// it: in the messages of the agent group and of the side chats (COMP-6).
fn number_told(n: usize, ticket: u64) -> Msg {
    Msg::agent(Told::Number { n: Some(n), ticket })
}

// FORK-6, FORK-7, COMP-6, TICKET-1: `/fork` asks the runtime for the number of the fork through the
// agent group; an answer whose ticket does not wait opens no fork, and the answer of the question
// that waits opens it once.
#[test]
fn a_fork_opens_only_at_the_answer_that_waits() {
    let mut app = tests::app();
    let q = Question {
        shown: "/fork go on".into(),
        text: "/fork go on".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).unwrap_or_else(|| {
        panic!("the number of the fork is asked through the agent group: {cmds:?}")
    });
    let at = times::now();
    step::update(&mut app, number_told(3, ticket + 1), at);
    assert!(
        app.agent.side_tabs(0).is_empty(),
        "an answer that no fork waits for opens none"
    );
    step::update(&mut app, number_told(3, ticket), at);
    let forks: Vec<String> = app.agent.side_tabs(0).into_iter().map(|x| x.key).collect();
    assert_eq!(
        forks,
        [fork_key(ids::fork(0, 3))],
        "the fork that waited opens with its number"
    );
    step::update(&mut app, number_told(4, ticket), at);
    assert_eq!(app.agent.side_tabs(0).len(), 1, "the answer goes on once");
}

/// The fork `0-1` of agent session 0 as a tab that shows; its key.
fn fork_tab(app: &mut App) -> String {
    let id = ids::fork(0, 1);
    step::run(app, |app, cmds| {
        sides_msg(app, cmds, agent::Msg::side_open_fork(0, id, true))
    });
    fork_key(id)
}

/// The ticket of the look at the checkouts among `cmds`.
fn dirty_asked(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Dirty { ticket, .. })) => Some(*ticket),
        _ => None,
    })
}

/// The answer `told` of the runtime about the checkouts, as the runtime gives it (COMP-6).
fn told(app: &mut App, told: Told) {
    step::update(app, Msg::agent(told), times::now());
}

// FORK-8, FORK-19, TICKET-1: the close of a fork waits for the look at its checkout; an answer of
// another ticket, a failed look, and a late answer after the action went on close no fork.
#[test]
fn a_fork_closes_only_at_the_look_that_waits() {
    let mut app = tests::app();
    let key = fork_tab(&mut app);
    let open = |app: &App| app.agent.side_tabs(0).len();
    let (_, cmds) = step::run(&mut app, |app, cmds| close_fork(app, cmds, &key));
    let ticket = dirty_asked(&cmds)
        .unwrap_or_else(|| panic!("the close looks at the checkout first: {cmds:?}"));
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket: ticket + 1,
        },
    );
    assert_eq!(
        open(&app),
        1,
        "an answer that no close waits for closes nothing"
    );
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(open(&app), 0, "the close that waited goes on");
    fork_tab(&mut app);
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(
        open(&app),
        1,
        "a second answer to the same look closes nothing"
    );
    let (_, cmds) = step::run(&mut app, |app, cmds| close_fork(app, cmds, &key));
    let ticket = dirty_asked(&cmds).expect("the second close looks at the checkout");
    told(&mut app, Told::Failed { ticket });
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(open(&app), 1, "a failed look ends the wait of its close");
}

/// The text of the chat input of agent session 0.
fn typed(app: &App) -> String {
    app.agent.input_text(0)
}

// FAIL-1, FORK-6, HISTORY-12: a question about the checkouts that fails gives the text that the
// user typed back to the input of its thread: `/fork …` that waited for its number, and `/new …`
// that waited for the look at the checkout.
#[test]
fn a_failed_question_gives_the_typed_text_back() {
    let mut app = tests::app();
    let q = Question {
        shown: "/fork go on".into(),
        text: "/fork go on".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    told(&mut app, Told::Failed { ticket });
    assert_eq!(
        typed(&app),
        "/fork go on",
        "the fork goes back into the input"
    );
    let (_, _) = step::run(&mut app, |app, cmds| {
        chat::input(app, cmds, agent::Msg::input_take_text)
    });
    let q = Question {
        shown: "/new x".into(),
        text: "/new x".into(),
        ..Question::default()
    };
    let then = Then::Ask {
        session: 0,
        key: session_key(0),
        q,
        scope: ALL_KEY.into(),
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| io::confirm_dirty(app, cmds, then));
    let ticket = dirty_asked(&cmds)
        .unwrap_or_else(|| panic!("the new thread looks at the checkout: {cmds:?}"));
    told(&mut app, Told::Failed { ticket });
    assert_eq!(
        typed(&app),
        "/new x",
        "the new thread goes back into the input"
    );
}

// FORK-10, ACT-4: the question of an edit of a fork outside its worktree is a question of the turn
// of the fork: the end of the turn closes it, and no later pick goes to the agent.
#[test]
fn the_end_of_its_turn_closes_the_outside_question_of_a_fork() {
    let mut app = tests::app();
    let key = fork_tab(&mut app);
    let choice = agent_types::Choice {
        id: "allow".into(),
        name: "Allow".into(),
        allow: true,
        always: false,
    };
    let edit = Event::Permission {
        key: key.clone(),
        request: 1,
        title: "Edit /elsewhere/a.md".into(),
        kind: "edit".into(),
        diffs: Vec::new(),
        choices: vec![choice],
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        events::agent_msg(app, cmds, agent::Msg::Event(edit))
    });
    let edit = cmds.into_iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Edit(edit))) => Some(edit),
        _ => None,
    });
    let edit = edit.expect("the edit of the fork asks whether it stays in its worktree");
    told(
        &mut app,
        Told::Edit {
            edit,
            outside: true,
        },
    );
    let asking = |app: &App| {
        app.agent
            .threads()
            .get(&key)
            .is_some_and(|t| t.asking().is_some())
    };
    assert!(asking(&app), "the question waits");
    let ended = agent::Msg::Event(Event::TurnEnd {
        key: key.clone(),
        stop: "cancelled".into(),
    });
    step::update(&mut app, Msg::agent(ended), times::now());
    assert!(!asking(&app), "the end of the turn closes it");
}

/// What the agent tells of the thread `key`, as the runtime gives it.
fn heard(app: &mut App, event: Event) {
    step::update(app, Msg::agent(agent::Msg::Event(event)), times::now());
}

/// Thread 0 with a session and the answered question `first`; with `busy`, the question `second`
/// too, whose answer has come only in part.
fn parent_thread(app: &mut App, busy: bool) {
    let key = session_key(0);
    step::run(app, |app, cmds| {
        let session = agent::Msg::thread_session(key.clone(), "p".into(), false);
        events::agent_msg(app, cmds, session);
        chat::ask(app, cmds, "first".into(), ALL_KEY.into());
    });
    let text = |text: &str| Event::Text {
        key: key.clone(),
        text: text.into(),
    };
    heard(app, text("one"));
    heard(app, turn_end(&key));
    if busy {
        step::run(app, |app, cmds| {
            chat::ask(app, cmds, "second".into(), ALL_KEY.into())
        });
        heard(app, text("tw"));
    }
}

fn turn_end(key: &str) -> Event {
    Event::TurnEnd {
        key: key.into(),
        stop: "end_turn".into(),
    }
}

/// `/fork` with no question in agent session 0, and the number 0 from the runtime: the key of the
/// tab of the fork, which shows.
fn fork_with_no_question(app: &mut App) -> String {
    let q = Question {
        shown: "/fork".into(),
        text: "/fork".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    step::update(app, number_told(0, ticket), times::now());
    fork_key(ids::fork(0, 0))
}

/// The items of the thread `key` as text.
fn items_of(app: &App, key: &str) -> String {
    let items = app.agent.threads().get(key).map(|t| t.items().to_vec());
    format!("{:?}", items.unwrap_or_default())
}

// FORK-1, FORK-24, issue #83: right after the user makes a fork, before its first question, the tab
// of the fork shows the history of its thread, and the thread does not change.
#[test]
fn a_new_fork_shows_the_history_of_its_thread_before_its_first_question() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let parent = items_of(&app, &session_key(0));
    assert!(parent.contains(r#"User("first")"#), "{parent}");
    let key = fork_with_no_question(&mut app);
    assert_eq!(
        app.agent.side_tabs(0).first().map(|t| t.key.clone()),
        Some(key.clone()),
        "the fork opened"
    );
    assert_eq!(
        items_of(&app, &key),
        parent,
        "the tab shows the history at once"
    );
    assert_eq!(
        items_of(&app, &session_key(0)),
        parent,
        "the thread does not change"
    );
}

/// The rest `text` of the answer in thread 0.
fn answer(app: &mut App, text: &str) {
    let text = Event::Text {
        key: session_key(0),
        text: text.into(),
    };
    heard(app, text);
}

// FORK-13, FORK-24: a fork made while its thread answers shows at once the turns that ended and
// the question of the running turn, not its half answer; the end of the turn changes nothing in
// the fork.
#[test]
fn a_fork_made_in_a_turn_shows_the_question_of_the_turn() {
    let mut app = tests::app();
    parent_thread(&mut app, true);
    let key = fork_with_no_question(&mut app);
    let made = r#"[User("first"), Agent("one"), User("second")]"#;
    assert_eq!(items_of(&app, &key), made, "at once");
    answer(&mut app, "o");
    heard(&mut app, turn_end(&session_key(0)));
    assert_eq!(
        items_of(&app, &key),
        made,
        "the end of the turn changes nothing"
    );
}

/// The parent asks `q`, and the agent answers it and ends the turn.
fn parent_turn(app: &mut App, q: &str) {
    step::run(app, |app, cmds| {
        chat::ask(app, cmds, q.into(), ALL_KEY.into())
    });
    answer(app, "more");
    heard(app, turn_end(&session_key(0)));
}

/// `/fork go` in agent session 0, and the number 0 from the runtime: the key of the fork, and the
/// commands of the answer of the runtime.
fn fork_with_go(app: &mut App) -> (String, Vec<Cmd>) {
    let q = Question {
        shown: "/fork go".into(),
        text: "/fork go".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    let cmds = step::update(app, number_told(0, ticket), times::now());
    (fork_key(ids::fork(0, 0)), cmds)
}

// FORK-24: a fork keeps the history of its thread as it was when it was made, also when its
// thread ends more turns, before and after the fork has its session.
#[test]
fn a_fork_keeps_its_history_when_its_thread_goes_on() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let (key, _) = fork_with_go(&mut app);
    let before = items_of(&app, &key);
    assert!(before.contains(r#"User("go")"#), "{before}");
    parent_turn(&mut app, "second");
    assert_eq!(items_of(&app, &key), before, "while its fork is made");
    let copied = agent_types::Event::Session {
        key: key.clone(),
        id: "f".into(),
        resumed: false,
    };
    heard(&mut app, copied);
    let forked = items_of(&app, &key);
    parent_turn(&mut app, "third");
    assert_eq!(items_of(&app, &key), forked, "with its session");
}

// FORK-1, FORK-13: a fork made while its thread answers is made at once: the agent gets the fork
// of the session with no wait for the end of the turn, and the fork says nothing of a wait.
#[test]
fn a_fork_during_a_turn_goes_at_once() {
    let mut app = tests::app();
    parent_thread(&mut app, true);
    let (key, cmds) = fork_with_go(&mut app);
    let forked = cmds.iter().any(|c| match c {
        Cmd::Agent(c) => {
            matches!(c.to_agent(), Some(agent_types::Cmd::Fork { key: k, .. }) if *k == key)
        }
        _ => false,
    });
    assert!(forked, "the fork goes at once: {cmds:?}");
    let items = items_of(&app, &key);
    assert!(!items.contains("waits"), "{items}");
}

// FORK-5, FORK-24: a fork that came back after a restart, whose session the repository keeps,
// shows only its own messages: its agent session gives its history.
#[test]
fn a_fork_with_a_saved_session_shows_only_its_own_messages() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let id = ids::fork(0, 0);
    let key = fork_key(id);
    let threads = app.cfg.threads_key();
    app.state.set_session(&threads, &key, "f".into());
    step::run(&mut app, |app, cmds| {
        sides_msg(app, cmds, agent::Msg::side_open_fork(0, id, false))
    });
    parent_turn(&mut app, "second");
    assert_eq!(items_of(&app, &key), "[]");
}

/// The agent commands among `cmds` for the thread `key`: `F` for a fork, `P` for a prompt.
fn sent_to(cmds: &[Cmd], key: &str) -> Vec<&'static str> {
    cmds.iter()
        .filter_map(|c| match c {
            Cmd::Agent(c) => c.to_agent(),
            _ => None,
        })
        .filter_map(|c| match c {
            agent_types::Cmd::Fork { key: k, .. } if k == key => Some("F"),
            agent_types::Cmd::Prompt { key: k, .. } if k == key => Some("P"),
            _ => None,
        })
        .collect()
}

// FORK-13, FORK-2: a fork with no question is made at once, from the history that the agent holds
// then; its first question, after its session came, goes to that session with no second fork.
#[test]
fn a_fork_with_no_question_is_made_at_once() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let q = Question {
        shown: "/fork".into(),
        text: "/fork".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    let cmds = step::update(&mut app, number_told(0, ticket), times::now());
    let key = fork_key(ids::fork(0, 0));
    assert_eq!(
        sent_to(&cmds, &key),
        ["F"],
        "the fork goes at once: {cmds:?}"
    );
    let forked = agent_types::Event::Session {
        key: key.clone(),
        id: "f".into(),
        resumed: false,
    };
    heard(&mut app, forked);
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        chat::ask(app, cmds, "go".into(), ALL_KEY.into())
    });
    assert_eq!(sent_to(&cmds, &key), ["P"], "{cmds:?}");
}

/// The thread of agent session 0 asks `q`, and the agent answers it and ends the turn, while a tab
/// may show.
fn parent_asks(app: &mut App, q: &str) {
    let out = Outgoing {
        question: q.into(),
        text: q.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    };
    step::run(app, |app, cmds| {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::thread_send(session_key(0), out, None),
        )
    });
    answer(app, "more");
    heard(app, turn_end(&session_key(0)));
}

// FORK-13, FORK-1 (B-1 of #132): `/fork` with no question while the thread answers makes the fork
// of the agent session at once; after the turn of the thread ends, the first question of the fork
// goes to its session with no second fork.
#[test]
fn a_fork_with_no_question_during_a_turn_is_made_at_once() {
    let mut app = tests::app();
    parent_thread(&mut app, true);
    let q = Question {
        shown: "/fork".into(),
        text: "/fork".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    let cmds = step::update(&mut app, number_told(0, ticket), times::now());
    let key = fork_key(ids::fork(0, 0));
    assert_eq!(sent_to(&cmds, &key), ["F"], "{cmds:?}");
    answer(&mut app, "o");
    heard(&mut app, turn_end(&session_key(0)));
    let forked = agent_types::Event::Session {
        key: key.clone(),
        id: "f".into(),
        resumed: false,
    };
    heard(&mut app, forked);
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        chat::ask(app, cmds, "go".into(), ALL_KEY.into())
    });
    assert_eq!(sent_to(&cmds, &key), ["P"], "{cmds:?}");
}

// FORK-1, FORK-24 (B-1 of #132): when the fork of a fork with no question fails, its next question
// forks the thread again, and the tab shows the history of the thread as the agent forks it then,
// so the tab and the agent of the fork hold the same history.
#[test]
fn a_failed_fork_shares_the_history_of_its_next_fork() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let key = fork_with_no_question(&mut app);
    let failed = Event::Error {
        key: Some(key.clone()),
        text: "the fork failed".into(),
    };
    heard(&mut app, failed);
    parent_asks(&mut app, "second");
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        chat::ask(app, cmds, "go".into(), ALL_KEY.into())
    });
    assert_eq!(sent_to(&cmds, &key), ["F"], "{cmds:?}");
    let items = items_of(&app, &key);
    assert!(
        items.starts_with(r#"[User("first"), Agent("one"), User("second"), Agent("more")"#),
        "{items}"
    );
}

/// The agent commands among `cmds`.
fn to_agent(cmds: &[Cmd]) -> impl Iterator<Item = &agent_types::Cmd> {
    cmds.iter().filter_map(|c| match c {
        Cmd::Agent(c) => c.to_agent(),
        _ => None,
    })
}

/// The fork that `cmds` ask the agent for, for the tab `key`: its ticket and the session that it
/// copies.
fn fork_asked(cmds: &[Cmd], key: &str) -> Option<(u64, String)> {
    to_agent(cmds).find_map(|c| match c {
        agent_types::Cmd::Fork {
            key: k,
            ticket,
            from,
            ..
        } if k == key => Some((*ticket, from.clone())),
        _ => None,
    })
}

/// The copy of the session `from` comes for the tab `key` as the answer `ticket`: the commands of
/// the step.
fn copy_came(app: &mut App, key: &str, ticket: u64, from: &str) -> Vec<Cmd> {
    copy_told(app, key, (ticket, from), None)
}

/// The copy of `copy_came`, whose agent told `told` of its parent.
fn copy_told(
    app: &mut App,
    key: &str,
    (ticket, from): (u64, &str),
    told: Option<agent_types::ForkParent>,
) -> Vec<Cmd> {
    let forked = Event::Forked {
        key: key.into(),
        id: format!("copy-{ticket}"),
        ticket,
        from: from.into(),
        told,
    };
    step::update(app, Msg::agent(agent::Msg::Event(forked)), times::now())
}

/// The text of the prompt that `cmds` send to the thread `key`.
fn prompt_to(cmds: &[Cmd], key: &str) -> Option<String> {
    to_agent(cmds).find_map(|c| match c {
        agent_types::Cmd::Prompt { key: k, text, .. } if k == key => Some(text.clone()),
        _ => None,
    })
}

// FORK-25, ASIDE-18, TICKET-1: a copy of another session than the thread of the fork does not
// open: the agent forgets it, the tab says why, and the question goes back into the input of the
// tab. The next question asks a new fork; while it waits, an answer to the earlier ask opens
// nothing, and the copy of the new ask opens and gets the question.
#[test]
fn a_fork_opens_no_copy_of_another_session() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let (key, cmds) = fork_with_go(&mut app);
    let (ticket, from) = fork_asked(&cmds, &key).expect("the fork goes to the agent");
    assert_eq!(from, "p", "the fork copies the session of its thread");
    let cmds = copy_came(&mut app, &key, ticket, "other");
    let forgot =
        to_agent(&cmds).any(|c| matches!(c, agent_types::Cmd::Forget { key: k } if *k == key));
    assert!(forgot, "the agent forgets the copy: {cmds:?}");
    assert!(
        sent_to(&cmds, &key).is_empty(),
        "no question goes: {cmds:?}"
    );
    let items = items_of(&app, &key);
    assert!(
        items.contains("is not of the thread of this tab"),
        "{items}"
    );
    let input = app.agent.side_tabs(0)[0].input;
    assert_eq!(app.agent.input_text(input), "go");
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        chat::ask(app, cmds, "go".into(), ALL_KEY.into())
    });
    let (again, from) = fork_asked(&cmds, &key).expect("the question asks a new fork");
    assert_eq!(from, "p");
    let cmds = copy_came(&mut app, &key, ticket, "p");
    assert!(
        sent_to(&cmds, &key).is_empty(),
        "the answer to the earlier ask opens nothing while the new one waits: {cmds:?}"
    );
    assert!(app.agent.side_fork_asked(&key), "the new ask still waits");
    let cmds = copy_came(&mut app, &key, again, "p");
    assert_eq!(sent_to(&cmds, &key), ["P"], "{cmds:?}");
}

// ASIDE-24, FORK-25: after the agent stopped, the next question of a side chat forks the session
// of the side chat again, and the copy opens when the agent reports that session and its last user
// message: the first question of the side chat, which went with its boundary.
#[test]
fn a_side_chat_after_a_stop_opens_the_copy_of_its_own_session() {
    let mut app = tests::app();
    parent_thread(&mut app, false);
    let q = Question {
        shown: "/side what is it".into(),
        text: "/side what is it".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let key = app.agent.side_tabs(0)[0].key.clone();
    let (ticket, from) = fork_asked(&cmds, &key).expect("the side chat forks its thread");
    let cmds = copy_came(&mut app, &key, ticket, &from);
    let first = prompt_to(&cmds, &key).expect("the first question goes with its boundary");
    heard(&mut app, turn_end(&key));
    heard(
        &mut app,
        Event::Exited {
            text: "stopped".into(),
        },
    );
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        chat::ask(app, cmds, "and then".into(), ALL_KEY.into())
    });
    let (again, own) = fork_asked(&cmds, &key).expect("the next question forks again");
    assert_eq!(
        own,
        format!("copy-{ticket}"),
        "the side chat copies its own session"
    );
    let told = agent_types::ForkParent {
        parent: own.clone(),
        last_user: Some(first.chars().take(200).collect()),
    };
    let cmds = copy_told(&mut app, &key, (again, &own), Some(told));
    assert_eq!(sent_to(&cmds, &key), ["P"], "the copy opens: {cmds:?}");
}
