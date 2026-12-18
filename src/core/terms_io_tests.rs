//! The terminals and their programs as a component, without a process (COMP-4).
use super::{
    Command, Instant, Message, Msg, News, Out, Said, Snap, TermCmd, Terminals, session, update,
};
use crate::core::shared::session::QUIT_AGAIN;
use crate::text::terminal::shell;
use std::num::NonZero;
use std::path::PathBuf;
use std::time::Duration;

fn command() -> Command {
    Command {
        program: "claude".into(),
        args: vec![],
        claude: true,
        codex: None,
    }
}

// COMP-4, COMMAND-1, SESSIONS-6, SESSIONS-7, MSG-3: the terminals change by their messages; a
// session runs from its start, takes the keys, and goes with the stop of all; the first quit takes
// the time that `update` gets.
#[test]
fn the_terminals_change_by_their_messages() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let mut outs = update(
        &mut t,
        Msg::Write {
            n: 0,
            bytes: b"x".to_vec(),
        },
        now,
    );
    outs.extend(update(
        &mut t,
        Msg::Open {
            n: 0,
            command: command(),
            id: "id-1".into(),
            prompt: None,
            root: "/repo".into(),
        },
        now,
    ));
    outs.extend(update(
        &mut t,
        Msg::Write {
            n: 0,
            bytes: b"y".to_vec(),
        },
        now,
    ));
    outs.extend(update(&mut t, Msg::Pressed(Some((0, (1, 2, 3, 4)))), now));
    outs.extend(update(&mut t, Msg::QuitAgain, now));
    assert!(t.running(0) && t.pressed.is_some() && t.quit_asked == Some(now));
    outs.extend(update(&mut t, Msg::StopAll, now));
    assert!(!t.running(0));
    let asked: Vec<TermCmd> = outs
        .into_iter()
        .filter_map(|o| if let Out::Cmd(c) = o { Some(c) } else { None })
        .collect();
    assert!(
        matches!(&asked[..], [TermCmd::Open { .. }, TermCmd::Write { bytes, .. }, TermCmd::StopAll] if bytes == b"y"),
        "{asked:?}"
    );
    let quiet = News::Terms(Box::default());
    assert!(
        update(&mut t, Msg::News(quiet), now).is_empty()
            && update(&mut t, Msg::Finished, now).is_empty()
    );
}

// COMP-4, COMP-6, CLIMSG-1, SESSIONS-12: the news of the runtime changes the terminals, and the
// messages of the Claude Code sessions and then the sessions that ended go up, in the order of one
// tick.
#[test]
fn the_news_of_the_runtime_tells_the_messages_and_the_ends() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let open = Msg::Open {
        n: 0,
        command: command(),
        id: "id-1".into(),
        prompt: None,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    let news = session::News {
        facts: Vec::new(),
        ended: vec![0],
        finished: Vec::new(),
        messages: vec![(0, Message::Text("the parser".into()))],
    };
    let outs = update(&mut t, Msg::News(News::Terms(Box::new(news))), now);
    assert_eq!(
        outs,
        [
            Out::Said(Said::Message(0, Message::Text("the parser".into()))),
            Out::Said(Said::Ended(0))
        ]
    );
    assert!(update(&mut t, Msg::News(News::Terms(Box::default())), now).is_empty());
}

// COMP-4, COMP-6, SUB-3: the screens that the runtime told show in their slots.
#[test]
fn the_screens_of_the_runtime_show_in_their_slots() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let open = Msg::OpenShell {
        i: 0,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    let n = shell(0);
    let (rows, cols) = (
        NonZero::new(5).expect("rows"),
        NonZero::new(40).expect("columns"),
    );
    let mut printed = vt100::Parser::new(rows, cols, 0);
    printed.process(b"one output");
    let snaps = vec![(n, Snap::of(printed.screen()))];
    assert!(update(&mut t, Msg::News(News::Screens(snaps)), now).is_empty());
    assert_eq!(t.text(n), "one output");
}

// COMP-4, COMMAND-2: a program that did not start leaves no terminal in its slot, and its error
// goes up for the status bar.
#[test]
fn a_program_that_did_not_start_goes_up_with_its_error() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let open = Msg::OpenShell {
        i: 0,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    let n = shell(0);
    assert!(t.running(n), "the model waits for the shell");
    let failed = News::Failed {
        n,
        error: "No such file or directory".into(),
    };
    let outs = update(&mut t, Msg::News(failed), now);
    assert!(!t.running(n), "no terminal in the slot");
    let error = "No such file or directory".to_string();
    assert_eq!(outs, [Out::Said(Said::Failed { n, error })]);
}

/// The facts of the terminals where the shell of terminal 0 runs a command (`busy`) or waits at
/// its prompt.
fn shell_news(busy: bool) -> session::News {
    let n = shell(0);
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
    session::News {
        facts,
        ..Default::default()
    }
}

/// The news of a look of the thread of terminal 0 before its command started.
fn idle_shell() -> session::News {
    shell_news(false)
}

/// The answer to the ask with the ticket `ticket`: the shell of terminal 0 runs a command.
fn busy_shell_told(ticket: u64) -> Msg {
    Msg::News(News::Told {
        ticket,
        news: Box::new(shell_news(true)),
    })
}

// TERM-18, SESSIONS-6, COMP-6, TICKET-1 (issue #233): with a terminal that runs, the quit asks
// the service for the facts of this moment and waits for that answer. News that the threads of
// the terminals told on their own can come before the answer: it does not answer the ask, and
// neither does the answer to the ask of an earlier quit. The quit decides with the count of the
// programs that run at its answer, and waits for no answer after it decided or was called off.
#[test]
fn only_the_answer_to_the_ask_lets_the_quit_decide() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let open = Msg::OpenShell {
        i: 0,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    assert!(!t.quit_waits(), "no quit waits before the first one");
    let check = |t: &mut Terminals| update(t, Msg::CheckQuit, now);
    assert_eq!(
        check(&mut t),
        [
            Out::Said(Said::QuitReady(None)),
            Out::Cmd(TermCmd::Tell { ticket: 1 })
        ],
        "the quit asks once"
    );
    assert!(t.quit_waits(), "the quit waits for its answer");
    update(&mut t, Msg::News(News::Terms(Box::default())), now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(None))],
        "the news of a look is no answer, and the quit does not ask again"
    );
    let told = |ticket| {
        Msg::News(News::Told {
            ticket,
            news: Box::default(),
        })
    };
    update(&mut t, told(1), now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(Some(0)))],
        "the answer came: the shell runs no command"
    );
    update(&mut t, Msg::QuitOver, now);
    assert!(!t.quit_waits(), "a quit that decided waits for no answer");
    assert_eq!(
        check(&mut t),
        [
            Out::Said(Said::QuitReady(None)),
            Out::Cmd(TermCmd::Tell { ticket: 2 })
        ],
        "the next quit asks again"
    );
    // A step calls that quit off before its answer comes, and the root tells the terminals after
    // the step (`cli::quit_off`); the answer comes during the quit after it.
    update(&mut t, Msg::QuitOff, now);
    assert!(
        !t.quit_waits(),
        "a quit that is called off waits for no answer"
    );
    check(&mut t);
    update(&mut t, busy_shell_told(2), now);
    assert!(t.busy(0), "the facts of the older answer apply");
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(None))],
        "the answer to an older ask is no answer"
    );
    update(&mut t, busy_shell_told(3), now);
    update(&mut t, Msg::News(News::Terms(Box::new(idle_shell()))), now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(Some(1)))],
        "the quit decides with the facts of its answer, not with the older news after it"
    );
}

// SESSIONS-6, SESSIONS-19, COMP-3: the first quit with a session that runs asks, and a quit within
// 5 s of the question stops each session; a quit after the 5 s asks again. The terminals decide
// with the time of the message.
#[test]
fn a_quit_within_five_seconds_of_the_question_stops_the_sessions() {
    let mut t = Terminals::default();
    let now = Instant::now();
    let open = Msg::Open {
        n: 0,
        command: command(),
        id: "a".into(),
        prompt: None,
        root: PathBuf::from("/repo"),
    };
    update(&mut t, open, now);
    assert_eq!(
        update(&mut t, Msg::QuitAgain, now),
        [Out::Said(Said::QuitStops(false))],
        "the first quit asks"
    );
    assert!(t.running(0), "the sessions run after the question");
    let soon = now + QUIT_AGAIN - Duration::from_millis(1);
    let out = update(&mut t, Msg::QuitAgain, soon);
    assert_eq!(
        out,
        [Out::Said(Said::QuitStops(true)), Out::Cmd(TermCmd::StopAll)],
        "the quit again stops them"
    );
    assert!(!t.running(0), "the stop took the sessions away");
    let late = now + QUIT_AGAIN;
    assert_eq!(
        update(&mut t, Msg::QuitAgain, late),
        [Out::Said(Said::QuitStops(false))],
        "after 5 s the quit asks again"
    );
}
