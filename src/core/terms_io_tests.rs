//! The terminals and their programs as a component, without a process (COMP-4).
use super::{Command, Instant, Msg, Out, Terminals, update};
use crate::core::app::TermCmd;

fn command() -> Command {
    Command {
        program: "claude".into(),
        args: vec![],
        claude: true,
        codex: None,
    }
}

// COMP-4, COMMAND-1, SESSIONS-6, SESSIONS-7: the terminals change by their messages; a session
// runs from its start, takes the keys, and goes with the stop of all.
#[test]
fn the_terminals_change_by_their_messages() {
    let mut t = Terminals::default();
    let mut outs = update(
        &mut t,
        Msg::Write {
            n: 0,
            bytes: b"x".to_vec(),
        },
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
    ));
    outs.extend(update(
        &mut t,
        Msg::Write {
            n: 0,
            bytes: b"y".to_vec(),
        },
    ));
    outs.extend(update(&mut t, Msg::Pressed(Some((0, (1, 2, 3, 4))))));
    let at = Instant::now();
    outs.extend(update(&mut t, Msg::QuitAsked(at)));
    assert!(t.running(0) && t.pressed.is_some() && t.quit_asked == Some(at));
    outs.extend(update(&mut t, Msg::StopAll));
    assert!(!t.running(0));
    let asked: Vec<TermCmd> = outs
        .into_iter()
        .filter_map(|o| if let Out::Cmd(c) = o { Some(c) } else { None })
        .collect();
    assert!(
        matches!(&asked[..], [TermCmd::Open { .. }, TermCmd::Write { bytes, .. }, TermCmd::StopAll] if bytes == b"y"),
        "{asked:?}"
    );
    assert!(update(&mut t, Msg::Tick).is_empty() && update(&mut t, Msg::Finished).is_empty());
}
