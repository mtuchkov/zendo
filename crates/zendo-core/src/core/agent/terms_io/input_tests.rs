//! The input of the terminals that depends on the screen of a program, through their messages
//! (COMP-4).
use crate::core::agent::terms_io::{Msg, News, Out, Said, TermCmd, Terminals, update};
use crate::core::shared::session::output::Output;
use crate::core::shared::session::{Fact, Mouse, News as Facts, Snap, State};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEventKind};
use crate::text::terminal::shell;
use zendo_test_support::testing;

/// The terminals with the shell of terminal 0 in the chat pane, whose screen got `printed`.
fn shell_in_pane(printed: &[u8]) -> Terminals {
    let (now, n) = (testing::now(), shell(0));
    let mut t = Terminals::default();
    let open = Msg::OpenShell {
        i: 0,
        root: "/repo".into(),
    };
    update(&mut t, open, now);
    update(&mut t, Msg::Pane(Some(n)), now);
    let mut parser = vt100::Parser::new(5.try_into().unwrap(), 40.try_into().unwrap(), 0);
    parser.process(printed);
    let snaps = vec![(n, Snap::of(parser.screen()))];
    update(&mut t, Msg::News(News::Screens(snaps)), now);
    t
}

/// The bytes that the terminals wrote for `msg`.
fn written(t: &mut Terminals, msg: Msg) -> (Vec<Said>, Vec<Vec<u8>>) {
    let (mut said, mut bytes) = (Vec::new(), Vec::new());
    for o in update(t, msg, testing::now()) {
        match o {
            Out::Said(s) => said.push(s),
            Out::Cmd(TermCmd::Write { bytes: b, .. }) => bytes.push(b),
            o => panic!("no other out: {o:?}"),
        }
    }
    (said, bytes)
}

fn mouse(kind: MouseEventKind, over: Option<(u16, u16, u16, u16)>) -> Msg {
    Msg::Mouse(Mouse {
        kind,
        mods: KeyModifiers::NONE,
        moved: (0, 0),
        over,
    })
}

// SESSIONS-9, TERM-13, COMP-4: a key goes to the program in the mode of the cursor keys that its
// screen asks for; a slot with no program gets nothing.
#[test]
fn a_key_goes_in_the_mode_of_the_cursor_keys_of_the_screen() {
    let up = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
    let key = |t: &mut Terminals| {
        written(
            t,
            Msg::Key {
                n: shell(0),
                key: up,
            },
        )
    };
    assert_eq!(key(&mut shell_in_pane(b"$ ")).1, [b"\x1b[A".to_vec()]);
    assert_eq!(key(&mut shell_in_pane(b"\x1b[?1h")).1, [b"\x1bOA".to_vec()]);
    let none = written(
        &mut Terminals::default(),
        Msg::Key {
            n: shell(0),
            key: up,
        },
    );
    assert_eq!(none, (vec![], vec![]), "no program runs");
}

// TERM-43, TERM-47, COMP-4: a program that reports the mouse gets the press, and the drag and the
// release go to it also outside its screen; the press tells the parent to give it the keys.
#[test]
fn a_program_that_reports_the_mouse_gets_it() {
    let mut t = shell_in_pane(b"\x1b[?1002h\x1b[?1006h");
    let down = written(
        &mut t,
        mouse(MouseEventKind::Down(MouseButton::Left), Some((2, 3, 40, 5))),
    );
    assert_eq!(
        down,
        (
            vec![Said::MouseTaken { pressed: true }],
            vec![b"\x1b[<0;3;4M".to_vec()]
        )
    );
    let drag = Msg::Mouse(Mouse {
        kind: MouseEventKind::Drag(MouseButton::Left),
        mods: KeyModifiers::NONE,
        moved: (50, 0),
        over: None,
    });
    let drag = written(&mut t, drag);
    assert_eq!(
        drag,
        (
            vec![Said::MouseTaken { pressed: false }],
            vec![b"\x1b[<32;40;4M".to_vec()]
        ),
        "the nearest cell"
    );
    let up = written(&mut t, mouse(MouseEventKind::Up(MouseButton::Left), None));
    assert_eq!(up.0, [Said::MouseTaken { pressed: false }]);
    let after = written(&mut t, mouse(MouseEventKind::Up(MouseButton::Left), None));
    assert_eq!(
        after,
        (vec![], vec![]),
        "the release ended the press: no cell outside the screen"
    );
}

// TERM-43, TERM-44, TERM-45, COMP-4: a program that does not report the mouse does not take it;
// the wheel over it on the alternate screen asks for arrow keys, which go as many as the parent
// tells, in the mode of its cursor keys; with no terminal on the screen nothing takes the mouse.
#[test]
fn the_wheel_over_the_alternate_screen_is_arrow_keys() {
    let over = Some((1, 1, 40, 5));
    let main = written(
        &mut shell_in_pane(b"$ "),
        mouse(MouseEventKind::ScrollUp, over),
    );
    assert_eq!(main, (vec![], vec![]), "the main screen scrolls in zendo");
    let mut t = shell_in_pane(b"\x1b[?1049h\x1b[?1h");
    let click = written(&mut t, mouse(MouseEventKind::Down(MouseButton::Left), over));
    assert_eq!(click, (vec![], vec![]), "a click is for zendo");
    let wheel = written(&mut t, mouse(MouseEventKind::ScrollDown, over));
    assert_eq!(
        wheel,
        (
            vec![Said::Wheel {
                n: shell(0),
                up: false
            }],
            vec![]
        )
    );
    let arrows = written(
        &mut t,
        Msg::Arrows {
            n: shell(0),
            up: false,
            lines: 3,
        },
    );
    assert_eq!(arrows.1, [b"\x1bOB\x1bOB\x1bOB".to_vec()]);
    update(&mut t, Msg::Pane(None), testing::now());
    assert_eq!(
        written(&mut t, mouse(MouseEventKind::ScrollDown, over)),
        (vec![], vec![])
    );
}

// TERM-24, TERM-27, TERM-30, TERM-32, TERM-33: the result of the last command of a terminal is the
// text for the input, with the name of the terminal; a terminal with no result and an agent
// session give none.
#[test]
fn the_result_of_a_command_is_text_for_the_input() {
    let (now, n) = (testing::now(), shell(0));
    let mut t = shell_in_pane(b"$ ");
    let result = |done: bool, exit: Option<i32>, dropped: usize| Output {
        command: "make".into(),
        exit,
        text: "ok".into(),
        dropped,
        done,
    };
    let told = |t: &mut Terminals, o: Option<Output>| {
        let mut facts = vec![None; n + 1];
        facts[n] = Some(Fact {
            state: State::Idle,
            pid: None,
            busy: false,
            pending: None,
            result: o,
        });
        update(
            t,
            Msg::News(News::Terms(Box::new(Facts {
                facts,
                ..Default::default()
            }))),
            now,
        );
    };
    assert_eq!(t.result_text(n, "F5"), None, "no command ended");
    told(&mut t, Some(result(true, Some(2), 0)));
    assert_eq!(
        t.result_text(n, "F5").as_deref(),
        Some("Terminal F5: `make` · exit 2\n```text\nok\n```\n")
    );
    told(&mut t, Some(result(false, None, 4)));
    let runs = "Terminal [>]: `make` · runs, not complete: the output so far\n(4 earlier lines dropped)\n```text\nok\n```\n";
    assert_eq!(t.result_text(n, "[>]").as_deref(), Some(runs));
    told(&mut t, Some(result(true, None, 0)));
    assert!(
        t.result_text(n, "F5")
            .is_some_and(|text| text.contains("· exit code unknown"))
    );
    assert_eq!(
        t.result_text(0, "F6"),
        None,
        "an agent session has no result"
    );
}
