//! The lines of the base window (FILES-92, FILES-95).
use super::{INNER, ROWS, body};
use crate::core::docs::base_pick::{Answer, BasePick, Cmd, Label, Msg, Out};
use crate::keys::ListAct;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::slice;
use unicode_width::UnicodeWidthStr;

/// Two clicks on the name of `.worktrees/1`: the window opens and asks git for the branches.
fn open(p: &mut BasePick) -> Cmd {
    let label = Label {
        root: "/r".into(),
        dir: ".worktrees/1".into(),
    };
    p.update(Msg::Click(Some(label.clone())));
    match &p.update(Msg::Click(Some(label)))[..] {
        [Out::Ask(cmd)] => cmd.clone(),
        out => panic!("the window asks for the branches: {out:?}"),
    }
}

/// A window with `n` branches `b00`, `b01`, …
fn window(n: usize) -> BasePick {
    let mut p = BasePick::default();
    let Cmd::Branches { ticket, .. } = open(&mut p) else {
        panic!("no ask for the branches")
    };
    p.update(Msg::Answer(Answer::Branches {
        ticket,
        list: Ok((0..n).map(|i| format!("b{i:02}")).collect()),
    }));
    p
}

fn down(p: &mut BasePick) {
    p.update(Msg::Key {
        key: KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        field: None,
        list: Some(ListAct::Down),
        answer: None,
    });
}

// FILES-92: the selected row stays among the rows that the window shows.
#[test]
fn the_selected_branch_stays_in_the_window() {
    let mut p = window(30);
    (0..20).for_each(|_| down(&mut p));
    let lines = body(p.window().unwrap());
    assert_eq!(lines.len(), ROWS);
    assert_eq!(
        lines.last().unwrap(),
        &("b20".to_string(), Some(20)),
        "{lines:?}"
    );
}

// FILES-92: while git reads the branches the window says so, and an empty list says that there is
// no local branch.
#[test]
fn the_window_says_when_the_branches_load_or_are_none() {
    let mut p = BasePick::default();
    open(&mut p);
    assert_eq!(
        body(p.window().unwrap()),
        [("reading the branches…".to_string(), None)]
    );
    let p = window(0);
    assert_eq!(
        body(p.window().unwrap()),
        [("no local branches".to_string(), None)]
    );
}

// FILES-95: a long error of git wraps to the width of the window, whole.
#[test]
fn a_long_error_wraps_whole() {
    let mut p = BasePick::default();
    let cmd = open(&mut p);
    let error = "fatal: unable to access 'https://example.com/a/very/long/path/of/the/repository.git/': Could not resolve host: example.com";
    p.update(Msg::Answer(cmd.failed(error.into())));
    let lines = body(p.window().unwrap());
    assert!(lines.len() > 2, "{lines:?}");
    assert!(lines.iter().all(|(l, _)| l.width() <= INNER), "{lines:?}");
    let all: String = lines.iter().map(|(l, _)| l.as_str()).collect();
    let squeeze = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert!(squeeze(&all).contains(&squeeze(error)), "{all}");
}

// FILES-95: the error of the branches stays on its own line while the user types and while git
// checks a name.
#[test]
fn the_error_of_the_branches_stays_while_typing() {
    let mut p = BasePick::default();
    let cmd = open(&mut p);
    p.update(Msg::Answer(cmd.failed("git is gone".into())));
    let note = ("the branches did not come: git is gone".to_string(), None);
    assert_eq!(
        body(p.window().unwrap()),
        slice::from_ref(&note),
        "no line about local branches"
    );
    p.update(Msg::Key {
        key: KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        field: None,
        list: None,
        answer: None,
    });
    assert_eq!(
        body(p.window().unwrap()),
        [
            note.clone(),
            ("enter: x (not a local branch)".to_string(), None)
        ]
    );
    p.update(Msg::Key {
        key: KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        field: None,
        list: Some(ListAct::Open),
        answer: None,
    });
    assert_eq!(
        body(p.window().unwrap()),
        [note, ("git reads x…".to_string(), None)],
        "the note stays while git checks"
    );
}
