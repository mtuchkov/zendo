//! The make of the base `main` by the file tree alone, with no other component (COMP-4).
use super::super::{Cmd, FileTree, Msg, News, Out};
use crate::core::shared::tree::{Made, Scan, Scanned, View, Want};
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

/// The words of git when it refuses, as the runtime gives them.
const REFUSED: &str = "git branch ended with exit status: 128\nfatal: cannot set up tracking";

fn up(f: &mut FileTree, msg: Msg) -> Vec<Out> {
    f.update(msg, testing::now())
}

/// A tree of the repository `/r` in the worktree changed view of `.worktrees/1`, whose scan runs:
/// the scan.
fn changed_view() -> (FileTree, Scan) {
    let mut f = FileTree::default();
    let scan = Msg::Scan {
        root: "/r".into(),
        notes: None,
        worktree: Some(".worktrees/1".into()),
        main: false,
    };
    up(&mut f, scan);
    up(&mut f, Msg::ShowView(View::WorktreeChanged));
    let scan = f
        .tree
        .scan(Path::new("/r"))
        .expect("the scan of the changes");
    (f, scan)
}

/// The answer of git to `scan`: no local `main` while `origin/main` is there, or the changes.
fn answer(scan: &Scan, main_from_origin: bool) -> Msg {
    let changes = if main_from_origin {
        Err("no local main, only origin/main".to_string())
    } else {
        Ok(Vec::new())
    };
    Msg::News(News::Scanned(Box::new(Scanned {
        scan: scan.clone(),
        files: Vec::new(),
        dirs: Vec::new(),
        notes_files: Vec::new(),
        named_files: Vec::new(),
        changes: Some(changes),
        made: Made::default(),
        against: Some("main".into()),
        main_from_origin,
    })))
}

fn made(made: Result<bool, &str>) -> Msg {
    Msg::News(News::MadeMain(made.map_err(str::to_string)))
}

/// Whether `out` is a new scan of the changes with the default base.
fn rescans(out: &Out) -> bool {
    let want = Want::Changes {
        worktree: ".worktrees/1".into(),
        base: None,
    };
    matches!(out, Out::Do(Cmd::ScanTree(scan)) if scan.want == want)
}

// FILES-147: the first answer that needs `main` makes it, in the repository of the scan; the
// answers wait meanwhile, so the view reads the changes; when `main` came, the status bar says so,
// the bases are read again, and the view scans again. An answer of a make that the tree does not
// wait for changes nothing (TICKET-1).
#[test]
fn a_scan_that_needs_main_makes_it_once_and_waits() {
    let (mut f, scan) = changed_view();
    let out = up(&mut f, answer(&scan, true));
    assert!(
        matches!(&out[..], [Out::Do(Cmd::MakeMain { dir })] if dir == Path::new("/r")),
        "{out:?}"
    );
    assert!(f.tree.scanning(), "the view reads the changes");
    assert!(up(&mut f, answer(&scan, true)).is_empty(), "one make");
    let out = up(&mut f, made(Ok(true)));
    assert!(
        matches!(&out[..], [Out::Flash(text), Out::MainMade, scan] if text == "created main from origin/main" && rescans(scan)),
        "{out:?}"
    );
    assert!(matches!(
        &up(&mut f, answer(&scan, false))[..],
        [Out::Changed]
    ));
    assert_eq!(f.tree.error(), None);
    assert!(up(&mut f, made(Ok(true))).is_empty(), "no make waits");
}

// FILES-148: a `main` that another run made meanwhile is taken with no word; a refusal of git says
// why in one line, in the status bar and in the view, and the tree makes no `main` again.
#[test]
fn main_there_is_taken_and_a_refusal_says_why_once() {
    let (mut f, scan) = changed_view();
    up(&mut f, answer(&scan, true));
    let out = up(&mut f, made(Ok(false)));
    assert!(
        matches!(&out[..], [Out::MainMade, scan] if rescans(scan)),
        "{out:?}"
    );
    up(&mut f, answer(&scan, true));
    let out = up(&mut f, made(Err(REFUSED)));
    let line = "cannot create main from origin/main: cannot set up tracking";
    assert!(
        matches!(&out[..], [Out::Flash(text), scan] if text == line && rescans(scan)),
        "{out:?}"
    );
    assert!(matches!(
        &up(&mut f, answer(&scan, true))[..],
        [Out::Changed]
    ));
    assert_eq!(f.tree.error(), Some(line));
    let dir = PathBuf::from("/r/.worktrees/1");
    assert!(up(&mut f, Msg::NeedMain(dir)).is_empty(), "no make again");
}

// FILES-147: the delta needs `main` once, in the checkout of its file; the answer of a scan that
// needs it waits for that make too. In another view, the tree scans nothing again.
#[test]
fn the_delta_needs_main_once() {
    let (mut f, scan) = changed_view();
    let dir = PathBuf::from("/r/.worktrees/1");
    let out = up(&mut f, Msg::NeedMain(dir.clone()));
    assert!(
        matches!(&out[..], [Out::Do(Cmd::MakeMain { dir: d })] if *d == dir),
        "{out:?}"
    );
    assert!(up(&mut f, Msg::NeedMain(dir.clone())).is_empty());
    assert!(
        up(&mut f, answer(&scan, true)).is_empty(),
        "the answer waits"
    );
    f.set_view(View::Text);
    let out = up(&mut f, made(Ok(true)));
    assert!(
        matches!(&out[..], [Out::Flash(_), Out::MainMade]),
        "{out:?}"
    );
    let out = up(&mut f, Msg::NeedMain(dir));
    assert!(
        matches!(&out[..], [Out::Do(Cmd::MakeMain { .. })]),
        "a need after a make"
    );
}

// FILES-147, FILES-100, TICKET-1: an answer of a scan that the tree waits for no more, as the user
// chose another base or left the view, makes no `main`.
#[test]
fn an_old_answer_makes_no_main() {
    let (mut f, scan) = changed_view();
    let set = Msg::SetBase {
        dir: ".worktrees/1".into(),
        name: "refs/heads/topic".into(),
    };
    up(&mut f, set);
    let out = up(&mut f, answer(&scan, true));
    assert!(
        !out.iter()
            .any(|o| matches!(o, Out::Do(Cmd::MakeMain { .. }))),
        "{out:?}"
    );
    let (mut f, scan) = changed_view();
    up(&mut f, Msg::ShowView(View::Text));
    let out = up(&mut f, answer(&scan, true));
    assert!(
        !out.iter()
            .any(|o| matches!(o, Out::Do(Cmd::MakeMain { .. }))),
        "{out:?}"
    );
    assert!(
        matches!(
            &up(&mut f, Msg::NeedMain("/r".into()))[..],
            [Out::Do(Cmd::MakeMain { .. })]
        ),
        "no make started"
    );
}
