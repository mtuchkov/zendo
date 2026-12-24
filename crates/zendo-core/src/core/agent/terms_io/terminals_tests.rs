//! The terminals of the model without a process (MODEL-2, MODEL-5).
use super::{
    Command, FORK_SLOTS, Fact, Message, Path, SESSIONS, SLOTS, Snap, State, TERMINALS, TermCmd,
    Terminals, shell,
};
use crate::core::shared::session::News;
use std::mem;

fn fact(state: State, busy: bool) -> Fact {
    Fact {
        state,
        pid: Some(7),
        busy,
        pending: None,
        result: None,
    }
}

fn command() -> Command {
    Command {
        program: "claude".into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    }
}

// COMMAND-1, SESSIONS-7: the model counts a session as running from its start, and asks the
// service with commands; input for a slot without a program goes nowhere.
#[test]
fn a_session_runs_from_its_start_and_takes_commands() {
    let mut t = Terminals::default();
    let mut asks = Vec::new();
    t.write(0, b"x", &mut asks);
    assert!(!t.running(0) && mem::take(&mut asks).is_empty());
    t.open(
        0,
        &command(),
        "id-1",
        Some("go on"),
        Path::new("/repo"),
        &mut asks,
    );
    t.open(0, &command(), "id-1", None, Path::new("/repo"), &mut asks);
    t.write(0, b"x", &mut asks);
    assert!(t.running(0) && t.count() == 1 && t.state(0) == Some(State::Works));
    let asked = mem::take(&mut asks);
    assert!(
        matches!(&asked[..], [TermCmd::Open { n: 0, id, prompt: Some(_), .. }, TermCmd::Write { n: 0, .. }] if id == "id-1"),
        "{asked:?}"
    );
    t.view = Some(0);
    t.failed(0);
    assert!(
        !t.running(0) && t.view.is_none(),
        "a program that did not start shows no terminal"
    );
}

// MODEL-5, SESSIONS-12, ATTN-1: the facts of the service are what the model knows; a session
// that ended leaves the full screen, and the model takes each end once.
#[test]
fn the_news_of_the_service_are_the_facts_of_the_model() {
    let mut t = Terminals::default();
    let mut asks = Vec::new();
    t.open(1, &command(), "id", None, Path::new("/repo"), &mut asks);
    t.open_shell(0, Path::new("/repo"), &mut asks);
    t.view = Some(1);
    let mut facts: Vec<Option<Fact>> = vec![None; SLOTS];
    (facts[1], facts[shell(0)]) = (
        Some(fact(State::Waits, false)),
        Some(fact(State::Works, true)),
    );
    t.news(News {
        facts: facts.clone(),
        ..News::default()
    });
    assert_eq!(
        (t.state(1), t.pid(1), t.busy(0), t.count()),
        (Some(State::Waits), Some(7), true, 2)
    );
    assert_eq!(
        t.free_terminal(),
        Some(1),
        "`F5` runs a command: a new `[>]`"
    );
    facts[1] = None;
    t.news(News {
        facts,
        ended: vec![1],
        finished: vec![1],
        messages: vec![(1, Message::Answer("done".into()))],
    });
    assert_eq!(t.tick(), vec![1]);
    assert!(t.tick().is_empty() && t.view.is_none() && !t.running(1));
    assert_eq!(
        (t.finished(), t.finished().len(), t.messages().len()),
        (vec![1], 0, 1)
    );
}

// TERM-40, SESSIONS-16: the model asks for a new size of a terminal only when its size changes,
// and the terminal of the chat pane has the size of the pane.
#[test]
fn a_terminal_gets_a_size_when_its_size_changes() {
    let mut t = Terminals::default();
    let mut asks = Vec::new();
    t.open(0, &command(), "id", None, Path::new("/repo"), &mut asks);
    t.open_shell(0, Path::new("/repo"), &mut asks);
    mem::take(&mut asks);
    t.pane = Some(shell(0));
    t.resize(40, 120, &mut asks);
    t.resize(40, 120, &mut asks);
    t.resize_pane(30, 50, &mut asks);
    let sizes: Vec<(usize, (u16, u16))> = mem::take(&mut asks)
        .into_iter()
        .filter_map(|c| {
            if let TermCmd::Size { n, size } = c {
                Some((n, size))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(sizes, vec![(0, (40, 120)), (shell(0), (30, 50))]);
}

// TERM-44: a snapshot shows the screen of the program as text, with its input modes; the model
// reads them without the process.
#[test]
fn a_snapshot_is_the_screen_of_the_model() {
    let mut t = Terminals::default();
    let mut asks = Vec::new();
    t.open(0, &command(), "id", None, Path::new("/repo"), &mut asks);
    assert_eq!(t.text(0), "", "no snapshot yet");
    let mut parser = vt100::Parser::new(5.try_into().unwrap(), 20.try_into().unwrap(), 100);
    parser.process(b"one\r\ntwo\x1b[?2004h\x1b[?1h");
    t.screens(vec![
        (0, Snap::of(parser.screen())),
        (3, Snap::of(parser.screen())),
    ]);
    assert_eq!(t.text(0), "one\ntwo");
    assert_eq!(
        t.with_screen(0, |s| (
            s.bracketed_paste(),
            s.application_cursor(),
            s.cursor_position()
        )),
        Some((true, true, (1, 3)))
    );
    assert!(
        !t.alternate(0) && t.text(3).is_empty(),
        "a slot without a program keeps no screen"
    );
}

// TERM-45: a snapshot of a screen that the user scrolled back shows the earlier lines.
#[test]
fn a_snapshot_of_a_scrolled_screen_shows_earlier_lines() {
    let mut parser = vt100::Parser::new(5.try_into().unwrap(), 20.try_into().unwrap(), 100);
    let lines: String = (1..=50).map(|i| format!("line-{i}\r\n")).collect();
    parser.process(lines.as_bytes());
    assert!(
        Snap::of(parser.screen())
            .screen
            .contents()
            .contains("line-50")
    );
    parser.screen_mut().set_scrollback(30);
    let text = Snap::of(parser.screen()).screen.contents();
    assert!(
        text.contains("line-20") && !text.contains("line-50"),
        "{text}"
    );
}

// FORK-20: each fork keeps its slot after the slots of the terminals; a new fork gets a free one,
// never the slot that waits for the end of a turn; the slot names its fork.
#[test]
fn a_fork_slot_is_its_own_and_never_the_held_one() {
    let mut t = Terminals::default();
    let first = SESSIONS + TERMINALS;
    let a = t.fork_slot(100, None).unwrap();
    assert_eq!(a, first);
    assert_eq!(
        t.fork_slot(100, None),
        Some(a),
        "the same fork, the same slot"
    );
    assert_eq!(
        (t.zendo_id(a), t.slot_of_fork(100), t.running_fork(100)),
        (100, Some(a), None)
    );
    assert_eq!(t.zendo_id(2), 2, "an agent session is its own id");
    let all: Vec<usize> = (1..FORK_SLOTS)
        .map(|k| t.fork_slot(100 + k, None).unwrap())
        .collect();
    assert_eq!(all.len(), FORK_SLOTS - 1);
    // Every slot had a fork, and none runs: a new fork takes one, but not the held one.
    assert_ne!(t.fork_slot(200, Some(first)), Some(first));
}
