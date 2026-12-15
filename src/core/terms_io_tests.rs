//! The terminals and their programs as a component, without a process (COMP-4).
use super::{
    Command, Instant, Message, Msg, News, Out, Said, Snap, TermCmd, Terminals, session, update,
};
use std::num::NonZero;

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
    outs.extend(update(&mut t, Msg::QuitAsked, now));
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
    let n = session::shell(0);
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
    let n = session::shell(0);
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

// TERM-18, SESSIONS-6, COMP-6, TICKET-1 (issue #233): with a terminal that runs, the quit asks
// the service for the facts of this moment and waits for that answer. News that the threads of
// the terminals told on their own can come before the answer: it does not answer the ask.
#[test]
fn only_the_answer_to_the_ask_lets_the_quit_decide() {
    let now = Instant::now();
    let mut t = Terminals::default();
    let open = Msg::OpenShell {
        i: 0,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    let check = |t: &mut Terminals| update(t, Msg::CheckQuit, now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(false)), Out::Cmd(TermCmd::Tell)],
        "the quit asks once"
    );
    update(&mut t, Msg::News(News::Terms(Box::default())), now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(false))],
        "the news of a look is no answer, and the quit does not ask again"
    );
    update(&mut t, Msg::News(News::Told(Box::default())), now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(true))],
        "the answer came"
    );
    update(&mut t, Msg::QuitDecided, now);
    assert_eq!(
        check(&mut t),
        [Out::Said(Said::QuitReady(false)), Out::Cmd(TermCmd::Tell)],
        "the next quit asks again"
    );
}
