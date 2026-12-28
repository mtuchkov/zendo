//! The messages of Claude Code and the ends of its sessions, in the order of one tick, and the
//! quit with a terminal.
use super::{App, Cmd, agent, session_key, settle_quit};
use crate::core::app::leaving_group;
use crate::core::app::new::tests;
use crate::core::app::{Commands, Msg, events, float, query, quit_wait, step, sub};
use crate::core::shared::Item;
use crate::core::shared::session;
use crate::core::shared::session::Message;
use crate::core::shared::session::TermCmd;
use crate::core::shared::session::TermNews;
use crate::core::times;
use crate::core::{agent as core_agent, docs};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::terminal;
use std::time::{Duration, Instant};

/// An app with the Claude session `id` kept for agent session 0, and its thread with a question.
fn kept(id: &str) -> App {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let key = session_key(0);
    app.state
        .set_session(&app.cfg.threads_key(), &key, id.into());
    events::agent_msg(
        &mut app,
        &mut cmds,
        core_agent::Msg::thread_item(key, Item::User("q".into())),
    );
    app
}

/// What the runtime told in one tick: messages of Claude Code, and the slots that ended. The
/// root gives the news to the agent group, and the terminals tell the messages and the ends.
fn told(app: &mut App, cmds: &mut Commands, messages: Vec<(usize, Message)>, ended: Vec<usize>) {
    let news = session::News {
        facts: Vec::new(),
        ended,
        finished: Vec::new(),
        messages,
    };
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::from(TermNews::Terms(Box::new(news))),
    );
}

// NAMES-1, NAMES-4: a `/clear` and the text of the new conversation in one tick: the text counts
// for the name of the new conversation.
#[test]
fn a_clear_and_its_text_in_one_tick_name_the_new_conversation() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    told(
        &mut app,
        &mut cmds,
        vec![
            (
                0,
                Message::Session {
                    id: "s2".into(),
                    clear: true,
                },
            ),
            (0, Message::Text("the parser".into())),
        ],
        vec![],
    );
    let t = app
        .agent
        .threads()
        .get(&session_key(0))
        .expect("the thread");
    assert_eq!(
        (t.items().name_from(), t.items().len()),
        (1, 2),
        "the text comes after the start of the conversation"
    );
}

// SESSIONS-13: a Claude session starts and its Claude Code session ends in one tick: the thread
// goes, and the chat opens the agent session again.
#[test]
fn a_start_and_an_end_in_one_tick_open_the_session_again() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    events::agent_msg(&mut app, &mut cmds, core_agent::Msg::view_show());
    told(
        &mut app,
        &mut cmds,
        vec![(
            0,
            Message::Session {
                id: "s3".into(),
                clear: false,
            },
        )],
        vec![0],
    );
    let t = app
        .agent
        .threads()
        .get(&session_key(0))
        .expect("a new thread");
    assert!(
        t.opened() && t.session().is_none(),
        "opened: {}, session: {:?}",
        t.opened(),
        t.session()
    );
}

// SESSIONS-12, COMP-7: a Claude Code session that ended goes at the agent too.
#[test]
fn an_ended_session_goes_at_the_agent() {
    let mut app = kept("s1");
    let mut cmds = Commands::default();
    let start = core_agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    events::agent_msg(&mut app, &mut cmds, start);
    cmds.link.clear();
    told(&mut app, &mut cmds, vec![], vec![0]);
    let forgot = cmds
        .link
        .into_iter()
        .any(|c| matches!(c, Cmd::Agent(c) if matches!(c.to_agent(), Some(agent::Cmd::Forget { key }) if *key == session_key(0))));
    assert!(forgot, "the agent forgets the session");
}

/// The ticket of the ask of the quit for the facts of the terminals in `cmds`, if one went.
fn told_ticket(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|cmd| match cmd {
        Cmd::Agent(core_agent::Cmd::Term(TermCmd::Tell { ticket })) => Some(*ticket),
        _ => None,
    })
}

// TERM-18, TICKET-1, COMP-6 (issue #233): a quit asks the terminals for the facts of this moment,
// and a step calls the quit off before the answer comes, as a write that fails during the exit or
// the drop of a large file does. The answer that comes later is for no quit: the next quit asks
// again and does not decide on the older facts.
#[test]
fn a_quit_that_is_called_off_leaves_its_answer_to_no_quit() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    app.quit = true;
    let (quits, cmds) = step::run(&mut app, settle_quit);
    let first = told_ticket(&cmds).expect("the quit asks the terminals");
    assert!(!quits, "the quit waits for the answer");
    step::run(&mut app, |app, _| app.quit = false);
    let answer = TermNews::Told {
        ticket: first,
        news: Box::default(),
    };
    let at = app.now;
    step::update(&mut app, Msg::agent(answer), at);
    app.quit = true;
    let (quits, cmds) = step::run(&mut app, settle_quit);
    assert!(!quits, "the next quit does not decide on the older answer");
    assert!(
        told_ticket(&cmds).is_some_and(|ticket| ticket != first),
        "the next quit asks again"
    );
}

/// The facts of the terminals where the shell of terminal 0 runs a command (`busy`) or waits at
/// its prompt.
fn shell_facts(busy: bool) -> Box<session::News> {
    let n = terminal::shell(0);
    let mut facts = vec![None; n + 1];
    let state = if busy {
        session::State::Works
    } else {
        session::State::Idle
    };
    facts[n] = Some(session::Fact {
        state,
        pid: Some(7),
        busy,
        pending: None,
        result: None,
    });
    Box::new(session::News {
        facts,
        ..Default::default()
    })
}

// TERM-18, TICKET-1 (issue #233): the quit decides with the facts of its answer. The thread of the
// terminal can tell an older fact, of a look before the command started, after the answer and
// before the quit decides: the quit still asks before it stops the command that the answer told.
#[test]
fn the_quit_decides_with_the_facts_of_its_answer() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    app.quit = true;
    let (_, cmds) = step::run(&mut app, settle_quit);
    let ticket = told_ticket(&cmds).expect("the quit asks the terminals");
    let at = app.now;
    let answer = TermNews::Told {
        ticket,
        news: shell_facts(true),
    };
    step::update(&mut app, Msg::agent(answer), at);
    step::update(
        &mut app,
        Msg::agent(TermNews::Terms(shell_facts(false))),
        at,
    );
    let (quits, _) = step::run(&mut app, settle_quit);
    assert!(
        !quits,
        "the quit asks before it stops the command of its answer"
    );
    assert!(!app.quit, "the quit waits for the second quit");
}

// WRITE-7, CORE-3, COMP-3: the loop tells the exit that its writes ended; the root runs the steps
// of the quit, and the query of the root gives what they decided. With no terminal, zendo ends.
#[test]
fn the_exit_settles_the_quit_and_the_query_tells_the_end() {
    let mut app = tests::app();
    app.quit = true;
    let at = app.now;
    step::update(&mut app, Msg::leaving(leaving_group::Msg::settle()), at);
    assert!(query::quits(&app), "the steps of the quit end zendo");
}

// WRITE-7, TERM-18, CORE-3: with a terminal open, the steps of the quit wait for the answer of
// the terminals: the query tells that zendo does not end yet, and the quit stays asked.
#[test]
fn the_exit_with_a_terminal_waits_for_its_answer() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    app.quit = true;
    let at = app.now;
    let cmds = step::update(&mut app, Msg::leaving(leaving_group::Msg::settle()), at);
    assert!(told_ticket(&cmds).is_some(), "the quit asks the terminals");
    assert!(!query::quits(&app), "zendo waits for the answer");
    assert!(app.quit, "the quit stays asked");
}

// WRITE-7, CORE-3: the loop leaves at an error of its draw; the exit quits as the quit key does,
// and decides no end: the loop has no exit then.
#[test]
fn a_way_out_asks_for_the_quit() {
    let mut app = tests::app();
    let at = app.now;
    step::update(&mut app, Msg::leaving(leaving_group::Msg::way_out()), at);
    assert!(app.quit, "a way out asks for the quit");
    assert!(!query::quits(&app), "a way out decides no end");
}

// WRITE-7, S76-12 (B4B-21): the loop leaves at an error of its draw after the quit asked for its
// writes: the ending asks for no second quit, so the text of the float goes to the writer once.
#[test]
fn a_way_out_after_the_quit_asks_for_no_second_save() {
    let mut app = tests::app();
    step::run(&mut app, float::open_float);
    let at = app.now;
    for c in "a text".chars() {
        let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        step::update(&mut app, Msg::Key(key), at);
    }
    let writes = |cmds: &[Cmd]| {
        cmds.iter()
            .filter(|c| matches!(c, Cmd::Docs(docs::Cmd::Writes(_))))
            .count()
    };
    let quit = step::update(&mut app, Msg::leaving(leaving_group::Msg::way_out()), at);
    assert!(app.quit, "the first way out asks for the quit");
    assert_eq!(writes(&quit), 1, "the quit saves the text: {quit:?}");
    let again = step::update(&mut app, Msg::leaving(leaving_group::Msg::way_out()), at);
    assert_eq!(writes(&again), 0, "no second save: {again:?}");
    assert!(app.quit, "the quit stays asked");
}

// TERM-18, TICKET-1, seam 7: the root tells the terminals that a quit is called off only when that
// quit asked them and has not decided: a step with no such ask tells them nothing.
#[test]
fn only_a_quit_that_asked_the_terminals_is_called_off_to_them() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    // The terminals hold an ask that no quit of the root made: a step tells them nothing.
    step::run(&mut app, |app, cmds| {
        let check = core_agent::Msg::term_check_quit();
        events::agent_msg(app, cmds, check)
    });
    step::run(&mut app, |_, _| {});
    assert!(!app.quit_asked, "no quit asked: nothing to call off");
    assert!(app.agent.quit_waits(), "no step told the terminals");
    step::run(&mut app, |app, cmds| {
        let over = core_agent::Msg::term_quit_over();
        events::agent_msg(app, cmds, over)
    });
    app.quit = true;
    let (quits, _) = step::run(&mut app, settle_quit);
    assert!(
        !quits && app.quit_asked && app.agent.quit_waits(),
        "the quit asks"
    );
    step::run(&mut app, |app, _| app.quit = false);
    assert!(
        !app.quit_asked && !app.agent.quit_waits(),
        "called off once"
    );
}

/// A step of the quit test below at `secs` seconds after `t0`.
fn at_secs(app: &mut App, t0: Instant, secs: u64, msg: Msg) -> Vec<Cmd> {
    let at = times::at(t0 + Duration::from_secs(secs));
    step::update(app, msg, at)
}

/// The steps of the quit at `secs` after `t0`, with the answer of the terminals, a busy shell:
/// whether zendo ends.
fn settle_with_a_busy_shell(app: &mut App, t0: Instant, secs: u64) -> bool {
    let cmds = at_secs(app, t0, secs, Msg::leaving(leaving_group::Msg::settle()));
    if let Some(ticket) = told_ticket(&cmds) {
        let answer = TermNews::Told {
            ticket,
            news: shell_facts(true),
        };
        at_secs(app, t0, secs, Msg::agent(answer));
        at_secs(app, t0, secs, Msg::leaving(leaving_group::Msg::settle()));
    }
    query::quits(app)
}

/// The quit key of the keymap.
fn quit_key() -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL))
}

/// The answer `key` of the window of the quit, as its key of the keymap.
fn window_key(c: char) -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

// WRITE-7, WRITE-42, WRITE-44, SESSIONS-6: a change that never answers and a busy shell do not
// trap the user. The steps of the quit come first and ask about the shell; the quit again within
// 5 s stops it; then the quit waits for the change, which opens the window after 10 s with no
// answer, and the forced close ends the wait.
#[test]
fn a_hung_write_and_a_busy_shell_do_not_trap_the_user() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    let t0 = app.now.instant;
    at_secs(&mut app, t0, 0, quit_key());
    assert!(
        !settle_with_a_busy_shell(&mut app, t0, 0),
        "the question of the shell"
    );
    assert!(!app.quit, "zendo stays open for the question");
    at_secs(&mut app, t0, 1, quit_key());
    assert!(
        settle_with_a_busy_shell(&mut app, t0, 1),
        "the quit again within 5 s stops the shell"
    );
    at_secs(
        &mut app,
        t0,
        1,
        Msg::leaving(leaving_group::Msg::in_order(true)),
    );
    assert!(
        app.quit && query::exit_waits(&app),
        "the quit waits for the change"
    );
    at_secs(&mut app, t0, 11, window_key('f'));
    assert!(!query::exit_waits(&app), "the forced close ends the wait");
}

/// The steps of the quit at `secs` after `t0`, with the answer of the terminals, an idle shell:
/// whether zendo ends.
fn settle_with_an_idle_shell(app: &mut App, t0: Instant, secs: u64) -> bool {
    let cmds = at_secs(app, t0, secs, Msg::leaving(leaving_group::Msg::settle()));
    if let Some(ticket) = told_ticket(&cmds) {
        let answer = TermNews::Told {
            ticket,
            news: shell_facts(false),
        };
        at_secs(app, t0, secs, Msg::agent(answer));
        at_secs(app, t0, secs, Msg::leaving(leaving_group::Msg::settle()));
    }
    query::quits(app)
}

// WRITE-46, WRITE-48: once the steps of the quit decided it and no change in order runs, the
// watches of the core end with the notice, the quit waits while programs stop, as the runtime
// tells, and the line counts them.
#[test]
fn the_quit_waits_for_the_programs_that_stop() {
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    let t0 = app.now.instant;
    at_secs(&mut app, t0, 0, quit_key());
    assert!(
        settle_with_an_idle_shell(&mut app, t0, 0),
        "the steps end zendo"
    );
    at_secs(
        &mut app,
        t0,
        0,
        Msg::leaving(leaving_group::Msg::in_order(false)),
    );
    assert!(sub::subscriptions(&app).is_empty(), "the watches end");
    at_secs(
        &mut app,
        t0,
        0,
        Msg::leaving(leaving_group::Msg::stopping(2)),
    );
    assert!(query::exit_waits(&app), "the quit waits for the programs");
    let line = quit_wait::line(&app).unwrap_or_default();
    assert!(line.starts_with("stopping 2 programs…"), "{line}");
    at_secs(
        &mut app,
        t0,
        1,
        Msg::leaving(leaving_group::Msg::stopping(0)),
    );
    assert!(!query::exit_waits(&app), "zendo closes");
}

/// Whether `cmds` hold the command `quit` of the ending for the runtime.
fn asks(cmds: &[Cmd], quit: leaving_group::QuitCmd) -> bool {
    cmds.iter()
        .any(|cmd| matches!(cmd, Cmd::Quit(asked) if *asked == quit))
}

// WRITE-46, WRITE-47, WRITE-50, CORE-3, SUB-2: the notice of the quit is a command of the core. It
// goes once the steps decided the quit and the runtime told, after them, that no change in order
// waits; until then the core keeps its subscriptions, which end with it. Two seconds after it the
// core asks once to kill what still stops.
#[test]
fn the_notice_and_the_kill_are_commands_of_the_core() {
    use leaving_group::QuitCmd;
    let mut app = tests::app();
    let open = core_agent::Msg::term_open_shell(0, "/repo".into());
    step::run(&mut app, |app, cmds| events::agent_msg(app, cmds, open));
    let t0 = app.now.instant;
    at_secs(&mut app, t0, 0, quit_key());
    // The loop tells whether a change in order runs only after the steps of the quit: until a fact
    // that came after them, the core gives no notice.
    assert!(
        settle_with_an_idle_shell(&mut app, t0, 0),
        "the steps end zendo"
    );
    assert!(
        !sub::subscriptions(&app).is_empty(),
        "no fact of the changes in order yet: the core keeps its subscriptions"
    );
    let busy = at_secs(
        &mut app,
        t0,
        0,
        Msg::leaving(leaving_group::Msg::in_order(true)),
    );
    assert!(!asks(&busy, QuitCmd::Notice), "a change waits: no notice");
    let ended = at_secs(
        &mut app,
        t0,
        1,
        Msg::leaving(leaving_group::Msg::in_order(false)),
    );
    assert!(asks(&ended, QuitCmd::Notice), "the notice: {ended:?}");
    assert!(sub::subscriptions(&app).is_empty(), "the subscriptions end");
    at_secs(
        &mut app,
        t0,
        1,
        Msg::leaving(leaving_group::Msg::stopping(1)),
    );
    let early = at_secs(&mut app, t0, 2, Msg::Tick);
    assert!(!asks(&early, QuitCmd::Kill), "no kill before 2 s");
    let late = at_secs(&mut app, t0, 3, Msg::Tick);
    assert!(asks(&late, QuitCmd::Kill), "the kill at 2 s: {late:?}");
    let again = at_secs(&mut app, t0, 4, Msg::Tick);
    assert!(
        !asks(&again, QuitCmd::Kill) && !asks(&again, QuitCmd::Notice),
        "each goes once"
    );
}
