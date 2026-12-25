//! The model of the base window of the worktree changed view (FILES-91 to FILES-99).
use super::{Answer, BasePick, Cmd, Found, Label, ListAct, Msg, Out, PathBuf, QuestionAct, Stage};
use crate::core::shared::base_git::Unfetched;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};

/// A key with the actions of the default keymap.
fn key(code: KeyCode) -> Msg {
    let list = match code {
        KeyCode::Enter => Some(ListAct::Open),
        KeyCode::Down => Some(ListAct::Down),
        KeyCode::Up => Some(ListAct::Up),
        _ => None,
    };
    let answer = match code {
        KeyCode::Char('y') => Some(QuestionAct::Yes),
        KeyCode::Char('n') => Some(QuestionAct::No),
        KeyCode::Tab => Some(QuestionAct::Complete),
        _ => None,
    };
    Msg::Key {
        key: KeyEvent::new(code, KeyModifiers::NONE),
        field: None,
        list,
        answer,
    }
}

fn typed(p: &mut BasePick, text: &str) {
    text.chars()
        .for_each(|c| drop(p.update(key(KeyCode::Char(c)))));
}

fn wt() -> PathBuf {
    PathBuf::from(".worktrees/1")
}

fn on() -> Label {
    Label {
        root: "/r".into(),
        dir: wt(),
    }
}

/// Two clicks on the name of `.worktrees/1`: the window opens and asks git for the branches.
fn ask_list(p: &mut BasePick) -> Cmd {
    assert!(p.update(Msg::Click(Some(on()))).is_empty());
    let cmd = match &p.update(Msg::Click(Some(on())))[..] {
        [Out::Ask(cmd @ Cmd::Branches { root, dir, .. })] if *root == on().root && *dir == wt() => {
            cmd.clone()
        }
        out => panic!("the window asks for the branches of .worktrees/1: {out:?}"),
    };
    assert!(p.window().unwrap().loading(), "the branches are read");
    cmd
}

/// The answer of git to the ask `cmd` for the branches: the local branches `branches`.
fn listed(cmd: &Cmd, branches: &[&str]) -> Msg {
    let Cmd::Branches { ticket, .. } = cmd else {
        panic!("no ask for the branches: {cmd:?}")
    };
    let list = Ok(branches.iter().map(|b| b.to_string()).collect());
    Msg::Answer(Answer::Branches {
        ticket: *ticket,
        list,
    })
}

/// A window open on `.worktrees/1` with the local branches `branches`, and its ask for them.
fn open_asking(branches: &[&str]) -> (BasePick, Cmd) {
    let mut p = BasePick::default();
    let cmd = ask_list(&mut p);
    p.update(listed(&cmd, branches));
    (p, cmd)
}

/// A window open on `.worktrees/1` with the local branches `branches`.
fn open_with(branches: &[&str]) -> BasePick {
    open_asking(branches).0
}

/// A window with the branches `main`, `feat/one` and `Feature-two`.
fn open() -> BasePick {
    open_with(&["main", "feat/one", "Feature-two"])
}

fn check(name: &str) -> Out {
    Out::Ask(Cmd::Check {
        root: "/r".into(),
        dir: wt(),
        name: name.into(),
    })
}

fn checked(p: &mut BasePick, name: &str, found: Found) -> Vec<Out> {
    p.update(Msg::Answer(Answer::Checked {
        dir: wt(),
        name: name.into(),
        found,
    }))
}

/// Enter on the typed `name`, which origin may have: the question of a fetch.
fn asks_fetch(p: &mut BasePick, name: &str) {
    typed(p, name);
    assert_eq!(p.update(key(KeyCode::Enter)), [check(name)]);
    checked(p, name, Found::Missing);
    assert_eq!(p.window().unwrap().stage(), &Stage::Ask(name.into()));
}

fn fetch(name: &str) -> Out {
    Out::Ask(Cmd::Fetch {
        root: "/r".into(),
        dir: wt(),
        name: name.into(),
    })
}

// FILES-91: the first click on the name of the view makes it a button, the second opens the window
// with the local branches; a click elsewhere, a key, or a change of the view takes the button back.
#[test]
fn two_clicks_on_the_name_open_the_window() {
    let mut p = BasePick::default();
    p.update(Msg::Click(Some(on())));
    assert_eq!(p.armed(), Some(&on()));
    assert!(p.window().is_none());
    p.update(Msg::Click(None));
    assert_eq!(p.armed(), None);
    p.update(Msg::Click(Some(on())));
    p.update(key(KeyCode::Char('x')));
    assert_eq!(p.armed(), None, "a key takes the button back");
    p.update(Msg::Click(Some(on())));
    p.update(Msg::Disarm);
    p.update(Msg::Click(Some(on())));
    assert!(
        p.window().is_none(),
        "one click after the change of the view"
    );
    let other = Label {
        root: "/r".into(),
        dir: ".worktrees/2".into(),
    };
    p.update(Msg::Click(Some(other)));
    assert!(
        p.window().is_none(),
        "the name of another session is a new button"
    );
    let p = open();
    assert_eq!(
        p.window().unwrap().rows(),
        ["main", "feat/one", "Feature-two"]
    );
}

// FILES-92: the text filters the branches without regard to case; up and down move the selection;
// esc closes the window.
#[test]
fn typing_filters_the_branches() {
    let mut p = open();
    typed(&mut p, "FEAT");
    assert_eq!(p.window().unwrap().rows(), ["feat/one", "Feature-two"]);
    p.update(key(KeyCode::Down));
    p.update(key(KeyCode::Down));
    assert_eq!(
        p.window().unwrap().selected(),
        1,
        "the selection stays in the rows"
    );
    p.update(key(KeyCode::Up));
    assert_eq!(p.window().unwrap().selected(), 0);
    p.update(key(KeyCode::Esc));
    assert!(p.window().is_none());
}

// FILES-93: with no text, enter takes the selected row; a branch that names a commit becomes the
// base by its full ref, and the window closes.
#[test]
fn enter_takes_the_selected_branch() {
    let mut p = open();
    p.update(key(KeyCode::Down));
    assert_eq!(p.update(key(KeyCode::Enter)), [check("feat/one")]);
    let out = checked(
        &mut p,
        "feat/one",
        Found::Commit("refs/heads/feat/one".into()),
    );
    assert_eq!(
        out,
        [Out::SetBase {
            dir: wt(),
            name: "refs/heads/feat/one".into()
        }]
    );
    assert!(p.window().is_none());
    let mut p = open();
    assert_eq!(
        p.update(key(KeyCode::Enter)),
        [check("main")],
        "no text: the first row"
    );
}

// FILES-93, FILES-94: a typed name that is a branch goes; a typed name that is part of a branch
// name goes as typed, so `feat` with a local `feat/a` asks for a fetch of `feat`; after up or down
// enter takes the selected row; typing again takes the text again; a click on a row takes it.
#[test]
fn enter_takes_the_typed_name_unless_the_selection_moved() {
    let mut p = open_with(&["main", "feat/a"]);
    typed(&mut p, "main");
    assert_eq!(p.update(key(KeyCode::Enter)), [check("main")]);
    let mut p = open_with(&["main", "feat/a"]);
    asks_fetch(&mut p, "feat");
    let mut p = open_with(&["main", "feat/a", "feat/b"]);
    typed(&mut p, "feat");
    p.update(key(KeyCode::Down));
    assert_eq!(
        p.update(key(KeyCode::Enter)),
        [check("feat/b")],
        "the moved selection"
    );
    let mut p = open_with(&["main", "feat/a", "feat/b"]);
    typed(&mut p, "fea");
    p.update(key(KeyCode::Down));
    typed(&mut p, "t");
    assert_eq!(
        p.update(key(KeyCode::Enter)),
        [check("feat")],
        "typing takes the text again"
    );
    let mut p = open();
    typed(&mut p, "origin/x");
    assert!(p.window().unwrap().rows().is_empty());
    assert_eq!(p.update(key(KeyCode::Enter)), [check("origin/x")]);
    let mut p = open();
    assert_eq!(p.update(Msg::Row(2)), [check("Feature-two")]);
}

// FILES-93: `tab` puts the selected row into the field; enter takes it then.
#[test]
fn tab_completes_the_selected_branch() {
    let mut p = open_with(&["main", "feat/a", "feat/b"]);
    typed(&mut p, "feat");
    p.update(key(KeyCode::Down));
    p.update(key(KeyCode::Tab));
    assert_eq!(p.window().unwrap().field().text(), "feat/b");
    assert_eq!(p.update(key(KeyCode::Enter)), [check("feat/b")]);
}

// FILES-94: a name that is no local branch asks whether to fetch it from origin; `y` fetches it,
// and the fetched branch becomes the base. `n` goes back to the list.
#[test]
fn a_missing_branch_asks_for_a_fetch() {
    let mut p = open();
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('n')));
    assert_eq!(p.window().unwrap().stage(), &Stage::Pick);
    p.update(key(KeyCode::Enter));
    checked(&mut p, "far", Found::Missing);
    assert_eq!(p.update(key(KeyCode::Char('y'))), [fetch("far")]);
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Ok(()),
    }));
    assert_eq!(
        out,
        [Out::SetBase {
            dir: wt(),
            name: "refs/heads/far".into()
        }]
    );
    assert!(p.window().is_none());
}

// FILES-94: a fetch that ends after the window closed still sets the base; a late answer of a
// check does not take the place of the fetch that waits.
#[test]
fn a_fetch_sets_the_base_after_the_window_closed() {
    let mut p = open();
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('y')));
    assert!(
        checked(&mut p, "far", Found::Commit("refs/remotes/far".into())).is_empty(),
        "the fetch waits"
    );
    assert_eq!(
        p.window().unwrap().stage(),
        &Stage::Wait {
            name: "far".into(),
            fetch: true
        }
    );
    p.update(key(KeyCode::Esc));
    assert!(p.window().is_none());
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Ok(()),
    }));
    assert_eq!(
        out,
        [Out::SetBase {
            dir: wt(),
            name: "refs/heads/far".into()
        }]
    );
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Ok(()),
    }));
    assert!(out.is_empty(), "one fetch, one base");
}

// FILES-99, FILES-95: a fetch that the runtime refused for a name that is no branch tells why with
// the words of the base window, the only place of these words.
#[test]
fn a_refused_fetch_says_that_the_name_is_not_a_branch() {
    let mut p = open();
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('y')));
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Err(Unfetched::Invalid),
    }));
    assert!(out.is_empty(), "no new base: {out:?}");
    assert_eq!(
        p.window().unwrap().stage(),
        &Stage::Failed("far did not come from origin: far is not a branch".into())
    );
}

// FILES-95: a failed fetch keeps the base and shows the error of git; esc closes the window. With
// the window closed, the error goes to the status bar.
#[test]
fn a_failed_fetch_keeps_the_base_and_shows_the_error() {
    let mut p = open();
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('y')));
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Err(Unfetched::Error("no such ref".into())),
    }));
    assert!(out.is_empty(), "no new base: {out:?}");
    assert!(matches!(p.window().unwrap().stage(), Stage::Failed(e) if e.contains("no such ref")));
    p.update(key(KeyCode::Esc));
    assert!(p.window().is_none());

    let mut p = open();
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('y')));
    p.update(key(KeyCode::Esc));
    let out = p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: "far".into(),
        result: Err(Unfetched::Error("no such ref".into())),
    }));
    assert!(
        matches!(&out[..], [Out::Flash(e)] if e.contains("no such ref")),
        "{out:?}"
    );
}

// FILES-99: a name that is no branch says so and fetches nothing.
#[test]
fn an_invalid_name_says_so_and_fetches_nothing() {
    for name in ["-x", "a..b", "HEAD~1"] {
        let mut p = open();
        typed(&mut p, name);
        p.update(key(KeyCode::Enter));
        assert!(checked(&mut p, name, Found::Invalid).is_empty());
        assert_eq!(
            p.window().unwrap().stage(),
            &Stage::Failed(format!("{name} is not a branch"))
        );
        assert!(p.update(key(KeyCode::Char('y'))).is_empty(), "no fetch");
    }
}

// FILES-92, FILES-95: branches that do not come leave an empty list with the error, and the window
// no longer waits for them, also after a key.
#[test]
fn branches_that_do_not_come_show_the_error() {
    let mut p = BasePick::default();
    let cmd = ask_list(&mut p);
    p.update(Msg::Answer(cmd.failed("git is gone".into())));
    let w = p.window().unwrap();
    assert!(!w.loading());
    assert!(
        w.note().is_some_and(|n| n.contains("git is gone")),
        "{:?}",
        w.note()
    );
    p.update(key(KeyCode::Char('x')));
    assert!(!p.window().unwrap().loading());
}

// TICKET-1, TICKET-4, FILES-92: the window takes only the list of branches that its own open asked
// for, by its ticket: the list or the failure of an older open of the same checkout, a late list,
// or a failure after the list changes neither the rows nor the note.
#[test]
fn a_late_list_of_branches_changes_nothing() {
    let mut p = BasePick::default();
    let first = ask_list(&mut p);
    p.update(key(KeyCode::Esc));
    let second = ask_list(&mut p);
    p.update(Msg::Answer(first.clone().failed("git is gone".into())));
    let w = p.window().unwrap();
    assert!(w.loading(), "the window still waits for its own list");
    assert_eq!(w.note(), None);
    p.update(listed(&second, &["main", "feat/one", "Feature-two"]));
    p.update(listed(&first, &["late"]));
    p.update(listed(&second, &["late"]));
    p.update(Msg::Answer(second.failed("git is gone".into())));
    let w = p.window().unwrap();
    assert_eq!(w.rows(), ["main", "feat/one", "Feature-two"]);
    assert_eq!(w.note(), None);
}

// FILES-94, FILES-95: a failed ask counts for its own kind: a failed check of an old name or an
// old list of branches leaves the fetch that waits; a failed fetch shows in the window, or in the
// status bar when the window closed, and the next fetch can start.
#[test]
fn a_failed_ask_counts_for_its_own_kind() {
    let (mut p, list) = open_asking(&["main", "feat/one", "Feature-two"]);
    asks_fetch(&mut p, "far");
    p.update(key(KeyCode::Char('y')));
    let failed = |ask: Cmd| Msg::Answer(ask.failed("broken".into()));
    assert!(
        p.update(failed(Cmd::Check {
            root: "/r".into(),
            dir: wt(),
            name: "old".into()
        }))
        .is_empty()
    );
    p.update(failed(list));
    assert_eq!(
        p.window().unwrap().stage(),
        &Stage::Wait {
            name: "far".into(),
            fetch: true
        },
        "the fetch still waits"
    );
    p.update(key(KeyCode::Esc));
    let out = p.update(failed(Cmd::Fetch {
        root: "/r".into(),
        dir: wt(),
        name: "far".into(),
    }));
    assert!(
        matches!(&out[..], [Out::Flash(e)] if e.contains("broken")),
        "{out:?}"
    );
    reopen(&mut p);
    asks_fetch(&mut p, "far");
    assert_eq!(
        p.update(key(KeyCode::Char('y'))),
        [fetch("far")],
        "the next fetch starts"
    );
    let mut p = open();
    typed(&mut p, "x");
    p.update(key(KeyCode::Enter));
    p.update(failed(Cmd::Check {
        root: "/r".into(),
        dir: wt(),
        name: "x".into(),
    }));
    assert!(matches!(p.window().unwrap().stage(), Stage::Failed(e) if e.contains("broken")));
}

/// Two clicks open the window again, with the branches `main`, `feat/one` and `Feature-two`.
fn reopen(p: &mut BasePick) {
    let cmd = ask_list(p);
    p.update(listed(&cmd, &["main", "feat/one", "Feature-two"]));
}

/// The answer of the fetch of `name`.
fn fetched(p: &mut BasePick, name: &str, result: Result<(), Unfetched>) -> Vec<Out> {
    p.update(Msg::Answer(Answer::Fetched {
        dir: wt(),
        name: name.into(),
        result,
    }))
}

fn set(name: &str) -> Vec<Out> {
    vec![Out::SetBase {
        dir: wt(),
        name: format!("refs/heads/{name}"),
    }]
}

/// A fetch of `name` that starts, and the window closed with esc, then open again.
fn fetch_and_close(p: &mut BasePick, name: &str) {
    asks_fetch(p, name);
    assert_eq!(p.update(key(KeyCode::Char('y'))), [fetch(name)]);
    p.update(key(KeyCode::Esc));
    reopen(p);
}

// FILES-93, FILES-94: the last choice of the user for a checkout wins: a fetch that started before a
// later fetch or a later pick only fetches, and sets no base when it ends.
#[test]
fn the_last_choice_wins_over_an_older_fetch() {
    let mut p = open();
    fetch_and_close(&mut p, "far");
    asks_fetch(&mut p, "near");
    p.update(key(KeyCode::Char('y')));
    assert_eq!(fetched(&mut p, "near", Ok(())), set("near"));
    assert!(
        fetched(&mut p, "far", Ok(())).is_empty(),
        "the base stays near"
    );

    let mut p = open();
    fetch_and_close(&mut p, "far");
    assert_eq!(p.update(key(KeyCode::Enter)), [check("main")]);
    assert_eq!(
        checked(&mut p, "main", Found::Commit("refs/heads/main".into())),
        [Out::SetBase {
            dir: wt(),
            name: "refs/heads/main".into()
        }]
    );
    assert!(fetched(&mut p, "far", Ok(())).is_empty(), "the pick stays");
}

// FILES-94: each fetch that runs gets its own answer: an older fetch that fails tells it.
#[test]
fn each_fetch_gets_its_own_answer() {
    let mut p = open();
    fetch_and_close(&mut p, "far");
    asks_fetch(&mut p, "near");
    p.update(key(KeyCode::Char('y')));
    let old = fetched(&mut p, "far", Err(Unfetched::Error("gone".into())));
    assert!(
        matches!(&old[..], [Out::Flash(e)] if e.contains("gone")),
        "{old:?}"
    );
    assert_eq!(
        p.window().unwrap().stage(),
        &Stage::Wait {
            name: "near".into(),
            fetch: true
        }
    );
    assert_eq!(fetched(&mut p, "near", Ok(())), set("near"));
    assert!(
        fetched(&mut p, "near", Ok(())).is_empty(),
        "no fetch runs any more"
    );
}

// FILES-94: a second fetch of a branch whose fetch runs starts no second git: the window waits for
// the fetch that runs, which is the last choice now and sets the base.
#[test]
fn a_fetch_that_runs_is_not_started_twice() {
    let mut p = open();
    fetch_and_close(&mut p, "far");
    asks_fetch(&mut p, "far");
    assert!(
        p.update(key(KeyCode::Char('y'))).is_empty(),
        "no second fetch"
    );
    assert_eq!(
        p.window().unwrap().stage(),
        &Stage::Wait {
            name: "far".into(),
            fetch: true
        },
        "the window waits for the fetch that runs"
    );
    assert_eq!(fetched(&mut p, "far", Ok(())), set("far"));
    assert!(p.window().is_none());
    assert!(
        fetched(&mut p, "far", Ok(())).is_empty(),
        "one fetch, one answer"
    );
}

// FILES-93: a typed name that matches no row stays the choice after down.
#[test]
fn down_with_no_rows_keeps_the_typed_name() {
    let mut p = open();
    typed(&mut p, "nothing-like-it");
    p.update(key(KeyCode::Down));
    assert_eq!(p.update(key(KeyCode::Enter)), [check("nothing-like-it")]);
}

// FILES-93: an answer for another name or another checkout than the one that waits changes nothing.
#[test]
fn an_old_answer_changes_nothing() {
    let mut p = open();
    p.update(key(KeyCode::Enter));
    assert!(checked(&mut p, "other", Found::Commit("refs/heads/other".into())).is_empty());
    let out = p.update(Msg::Answer(Answer::Checked {
        dir: "".into(),
        name: "main".into(),
        found: Found::Commit("refs/heads/main".into()),
    }));
    assert!(out.is_empty());
    assert!(p.window().is_some());
}
