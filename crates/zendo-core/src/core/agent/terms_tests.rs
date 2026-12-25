//! The terminals as the agent group publishes them, through the messages of the group (COMP-4).
use crate::core::agent::terms_io::{self, TermCmd};
use crate::core::agent::{Agent, Cmd, Msg, Out, Start};
use crate::core::shared::Programs;
use crate::core::shared::session::output::Output;
use crate::core::shared::session::{Fact, Mouse, News, Snap, State};
use crate::core::times;
use crate::keys::{KeyModifiers, MouseButton, MouseEventKind};
use crate::text::terminal::shell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use zendo_test_support::testing;
use zendo_test_support::testing::screen::test_terminal;

fn terms(g: &mut Agent, msg: terms_io::Msg) -> Vec<Out> {
    g.update(Msg::Terms(msg), times::now())
}

/// The news of the runtime where slot `n` waits for the user, with the process 7, and the shell of
/// terminal 0 runs `make`, whose output so far is `ok`.
fn news(n: usize) -> News {
    let mut facts = vec![None; shell(1)];
    facts[n] = Some(Fact {
        state: State::Waits,
        pid: Some(7),
        busy: false,
        pending: None,
        result: None,
    });
    let output = Output {
        command: "make".into(),
        exit: None,
        text: "ok".into(),
        dropped: 0,
        done: false,
    };
    facts[shell(0)] = Some(Fact {
        state: State::Works,
        pid: None,
        busy: true,
        pending: None,
        result: Some(output),
    });
    News {
        facts,
        ..News::default()
    }
}

// COMP-2, COMP-4, SESSIONS-14, TERM-1, TERM-4, TERM-24, TERM-37, SESSIONS-7, SUB-1, FORK-20,
// VIEW-8: the group tells the facts of its terminals: which slot runs, its state and process,
// which one shows on the full screen and in the chat pane, the terminal for a block, the results,
// the zendo session of a slot and the start of zendo.
#[test]
fn the_group_tells_the_facts_of_its_terminals() {
    let at = testing::now();
    let start = Start {
        name_model: None,
        naming_off: false,
        root: PathBuf::from("/repo"),
        at,
        env: BTreeMap::new(),
        shell_env: BTreeMap::new(),
        programs: Programs::default(),
    };
    let mut g = Agent::of(start);
    assert_eq!(g.born(), Some(at));
    assert!(!g.slot_runs(shell(0)) && g.shown_slots().is_empty());
    terms(
        &mut g,
        terms_io::Msg::OpenShell {
            i: 0,
            root: "/repo".into(),
        },
    );
    terms(
        &mut g,
        terms_io::Msg::News(terms_io::News::Terms(Box::new(news(2)))),
    );
    assert!(g.slot_runs(shell(0)) && g.slot_runs(2) && !g.slot_runs(1));
    assert_eq!(
        (g.slot_state(2), g.slot_pid(2), g.slot_state(1)),
        (Some(State::Waits), Some(7), None)
    );
    assert!(g.terminal_busy(0) && !g.terminal_busy(1));
    assert_eq!(
        g.free_terminal(),
        Some(1),
        "the F5 terminal runs a command: a new [>]"
    );
    assert_eq!(g.terminal_results(), [shell(0)]);
    assert!(
        g.result_text(shell(0), "F5")
            .is_some_and(|t| t.starts_with("Terminal F5: `make` · runs"))
    );
    terms(&mut g, terms_io::Msg::Pane(Some(shell(0))));
    assert_eq!(
        (g.pane_slot(), g.full_screen(), g.shown_slots()),
        (Some(shell(0)), None, vec![shell(0)])
    );
    terms(&mut g, terms_io::Msg::View(Some(2)));
    assert_eq!(
        (g.full_screen(), g.shown_slots()),
        (Some(2), vec![2, shell(0)])
    );
    assert_eq!((g.zendo_id(2), g.running_fork(9)), (2, None));
}

// COMP-2, COMP-5, TERM-37, SESSIONS-7, TERM-18: the root tells the terminals through the
// constructors of the group, and names no message of the terminals.
#[test]
fn the_root_tells_the_terminals_through_the_constructors_of_the_group() {
    let mut g = Agent::default();
    let at = times::now();
    g.update(Msg::term_open_shell(0, "/repo".into()), at);
    g.update(Msg::term_pane(Some(shell(0))), at);
    g.update(Msg::term_view(Some(shell(0))), at);
    assert_eq!(
        (g.slot_runs(shell(0)), g.pane_slot(), g.full_screen()),
        (true, Some(shell(0)), Some(shell(0)))
    );
    g.update(Msg::term_check_quit(), at);
    assert!(g.quit_waits(), "the quit asked the runtime");
    g.update(Msg::term_quit_off(), at);
    assert!(!g.quit_waits());
}

// COMP-4, TERM-18: the group tells whether the quit waits for the facts of its terminals.
#[test]
fn the_group_tells_whether_the_quit_waits() {
    let mut g = Agent::default();
    terms(
        &mut g,
        terms_io::Msg::OpenShell {
            i: 0,
            root: "/repo".into(),
        },
    );
    assert!(!g.quit_waits());
    terms(&mut g, terms_io::Msg::CheckQuit);
    assert!(g.quit_waits(), "the quit asked the runtime");
    terms(&mut g, terms_io::Msg::QuitOff);
    assert!(!g.quit_waits());
}

// COMP-3, COMP-4, TERM-43, TERM-44, TERM-47: the answers of the terminals to the mouse go up as
// outs of the group, and its write as a command of the group; the group tells the text on a screen.
#[test]
fn the_group_lifts_the_answers_to_the_mouse() {
    let mut g = Agent::default();
    terms(
        &mut g,
        terms_io::Msg::OpenShell {
            i: 0,
            root: "/repo".into(),
        },
    );
    terms(&mut g, terms_io::Msg::Pane(Some(shell(0))));
    let mut parser = vt100::Parser::new(5.try_into().unwrap(), 40.try_into().unwrap(), 0);
    parser.process(b"\x1b[?1049hok");
    let snaps = vec![(shell(0), Snap::of(parser.screen()))];
    terms(&mut g, terms_io::Msg::News(terms_io::News::Screens(snaps)));
    assert_eq!(g.screen_text(shell(0)), "ok");
    let wheel = terms_io::Msg::Mouse(Mouse {
        kind: MouseEventKind::ScrollUp,
        mods: KeyModifiers::NONE,
        moved: (0, 0),
        over: Some((0, 0, 40, 5)),
    });
    let out = terms(&mut g, wheel);
    assert!(
        matches!(&out[..], [Out::Wheel { n, up: true }] if *n == shell(0)),
        "{out:?}"
    );
    parser.process(b"\x1b[?1000h\x1b[?1006h");
    terms(
        &mut g,
        terms_io::Msg::News(terms_io::News::Screens(vec![(
            shell(0),
            Snap::of(parser.screen()),
        )])),
    );
    let press = terms_io::Msg::Mouse(Mouse {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        moved: (0, 0),
        over: Some((0, 0, 40, 5)),
    });
    let out = terms(&mut g, press);
    assert!(
        matches!(
            &out[..],
            [
                Out::MouseTaken { pressed: true },
                Out::TermsAsk(Cmd::Term(TermCmd::Write { .. }))
            ]
        ),
        "{out:?}"
    );
}

// COMP-1, COMP-4, VIEW-1, SESSIONS-7, TERM-37: the view of the group draws the screen of the
// program of a slot from the snapshot that came in its message, and gives the place of the cursor;
// a slot without a program gives no cursor.
#[test]
fn the_view_of_the_group_draws_the_screen_of_a_slot() {
    use ratatui::layout::Rect;
    let mut g = Agent::default();
    terms(
        &mut g,
        terms_io::Msg::OpenShell {
            i: 0,
            root: "/repo".into(),
        },
    );
    let mut parser = vt100::Parser::new(2.try_into().unwrap(), 8.try_into().unwrap(), 0);
    parser.process(b"$ ls");
    let snaps = vec![(shell(0), Snap::of(parser.screen()))];
    terms(&mut g, terms_io::Msg::News(terms_io::News::Screens(snaps)));
    let mut term = test_terminal(10, 3);
    let (area, mut cursor) = (Rect::new(2, 1, 8, 2), None);
    term.draw(|f| cursor = g.draw(f, shell(0), area)).unwrap();
    let row: String = (2..10)
        .map(|x| term.backend().buffer()[(x, 1)].symbol().to_string())
        .collect();
    assert_eq!((row.as_str(), cursor), ("$ ls    ", Some((6, 1))));
    term.draw(|f| cursor = g.draw(f, 0, area)).unwrap();
    assert_eq!(cursor, None, "no program runs in the slot");
}
