//! The lines of the base window (FILES-92, FILES-95).
use super::{INNER, ROWS, body};
use crate::core::docs::{Cmd, Docs, Msg, Out};
use crate::core::shared::base_git::{Answer as BaseAnswer, Cmd as BaseCmd};
use crate::core::shared::base_window::BaseView;
use crate::core::shared::field_msg::FieldMsg;
use crate::core::times;
use crate::keys::ListAct;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;
use std::slice;
use unicode_width::UnicodeWidthStr;

/// Two clicks on the name of `.worktrees/1`: the window opens and asks git for the branches.
fn open(p: &mut Docs) -> BaseCmd {
    let label = || Some((PathBuf::from("/r"), PathBuf::from(".worktrees/1")));
    p.update(Msg::base_click(label()), times::now());
    match p.update(Msg::base_click(label()), times::now()).as_slice() {
        [Out::Do(Cmd::Base(cmd))] => cmd.clone(),
        out => panic!("the window asks for the branches: {out:?}"),
    }
}

/// A window with `n` branches `b00`, `b01`, …
fn window(n: usize) -> Docs {
    let mut p = Docs::default();
    let BaseCmd::Branches { ticket, .. } = open(&mut p) else {
        panic!("no ask for the branches")
    };
    let list = Ok((0..n).map(|i| format!("b{i:02}")).collect());
    let answer = BaseAnswer::Branches { ticket, list };
    p.update(Msg::News(answer.into()), times::now());
    p
}

/// A key in the window, with its action of `[list]`.
fn key(p: &mut Docs, code: KeyCode, list: Option<ListAct>) {
    let key = KeyEvent::new(code, KeyModifiers::NONE);
    let msg = Msg::base_key(FieldMsg::Key { act: None, key }, list, None);
    p.update(msg, times::now());
}

fn down(p: &mut Docs) {
    key(p, KeyCode::Down, Some(ListAct::Down));
}

/// What the open window shows.
fn view(p: &Docs) -> BaseView {
    p.base_view().expect("the window is open")
}

// FILES-92: the selected row stays among the rows that the window shows.
#[test]
fn the_selected_branch_stays_in_the_window() {
    let mut p = window(30);
    (0..20).for_each(|_| down(&mut p));
    let lines = body(&view(&p));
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
    let mut p = Docs::default();
    open(&mut p);
    assert_eq!(
        body(&view(&p)),
        [("reading the branches…".to_string(), None)]
    );
    let p = window(0);
    assert_eq!(body(&view(&p)), [("no local branches".to_string(), None)]);
}

// FILES-95: a long error of git wraps to the width of the window, whole.
#[test]
fn a_long_error_wraps_whole() {
    let mut p = Docs::default();
    let cmd = open(&mut p);
    let error = "fatal: unable to access 'https://example.com/a/very/long/path/of/the/repository.git/': Could not resolve host: example.com";
    p.update(Msg::News(cmd.failed(error.into()).into()), times::now());
    let lines = body(&view(&p));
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
    let mut p = Docs::default();
    let cmd = open(&mut p);
    p.update(
        Msg::News(cmd.failed("git is gone".into()).into()),
        times::now(),
    );
    let note = ("the branches did not come: git is gone".to_string(), None);
    assert_eq!(
        body(&view(&p)),
        slice::from_ref(&note),
        "no line about local branches"
    );
    key(&mut p, KeyCode::Char('x'), None);
    assert_eq!(
        body(&view(&p)),
        [
            note.clone(),
            ("enter: x (not a local branch)".to_string(), None)
        ]
    );
    key(&mut p, KeyCode::Enter, Some(ListAct::Open));
    assert_eq!(
        body(&view(&p)),
        [note, ("git reads x…".to_string(), None)],
        "the note stays while git checks"
    );
}
