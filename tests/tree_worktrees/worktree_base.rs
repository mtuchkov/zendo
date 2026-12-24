//! The base of the worktree changed view that the user chooses, and the bases of the delta
//! (FILES-91 to FILES-97, WORK-6, WORK-14 to WORK-16), in a real git repository with a worktree for
//! agent session 1.
use crate::common;
use common::rekey::{click, find, frame, screen};
use common::waits::{tick_until_told, wait_for};
use common::{app, key, typ};
use ratatui::crossterm::event::KeyCode;
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use zendo::core::app::query;
use zendo::core::app::{Focus, info, work};
use zendo::core::docs::base_pick;
use zendo::core::docs::base_pick::BasePick;
use zendo::core::docs::tree as core_tree;
use zendo::core::docs::work::Base;
use zendo::core::docs::{PlainMsg, WorkPlain};

use zendo::core::shared::tree::View;
use zendo::runtime::platform::Driver as App;
use zendo_test_support::test_folder;

/// Run git in `dir`, as a test user.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(p: PathBuf, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A repository on `main` with `a.md` and `b.md`, a bare `origin` beside it with the branch `far`,
/// and the worktree `.worktrees/1` on the branch `agent`: one commit changes `a.md`, the branch
/// `topic` stands there, and one more commit changes `b.md`. The folder of the test is its own,
/// and a run that stopped before leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let top = test_folder::own(
        env::temp_dir().join(format!("zendo-wt-base-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&top);
    let d = top.join("repo");
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    write(d.join("a.md"), "# a\n");
    write(d.join("b.md"), "# b\n");
    write(d.join(".gitignore"), "/.worktrees/\n/.zendo/\n");
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    git(&top, &["clone", "-q", "--bare", "repo", "origin.git"]);
    git(&top.join("origin.git"), &["branch", "far", "main"]);
    // A relative URL, as a clone next to its origin has it.
    git(&d, &["remote", "add", "origin", "../origin.git"]);
    git(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    let wt = d.join(".worktrees/1");
    write(wt.join("a.md"), "# a\n\nby the agent\n");
    git(&wt, &["commit", "-q", "-am", "a"]);
    git(&wt, &["branch", "topic"]);
    write(wt.join("b.md"), "# b\n\nby the agent\n");
    git(&wt, &["commit", "-q", "-am", "b"]);
    d
}

/// The worktree changed view of agent session 1, with the answer of git.
fn changed_view(root: &Path) -> App {
    common::saved(root, |s| s.session = 1);
    let mut a = app(root);
    a.toggle_tree();
    a.tree(core_tree::Msg::ShowView(View::WorktreeChanged));
    settle(&mut a, |a| !query::docs(a).tree_view().files.is_empty());
    a
}

/// The name of the view as a button, and the base window.
fn pick(a: &App) -> &BasePick {
    info::base_pick(a)
}

/// Tick until `done` holds and the tree scans no more, at most `WITHIN`.
fn settle(a: &mut App, done: impl Fn(&App) -> bool) {
    let tell = |a: &App| {
        format!(
            "{:?} {:?}",
            pick(a).window().map(|w| w.stage().clone()),
            files(a)
        )
    };
    tick_until_told(
        a,
        "the tree view with the answer of git",
        |a| done(a) && !query::docs(a).tree_view().scanning,
        tell,
    );
}

fn files(a: &App) -> Vec<String> {
    query::docs(a)
        .tree_view()
        .files
        .iter()
        .map(|p| p.display().to_string())
        .collect()
}

/// Two clicks on the name of the view in the head of the tree, and the local branches in the window.
fn open_window(a: &mut App) {
    let buf = frame(a);
    let at = find(&buf, "worktree Δ vs main", Some(0))
        .or_else(|| find(&buf, "worktree Δ vs main", None))
        .unwrap_or_else(|| panic!("{}", screen(&buf)));
    click(a, at);
    assert!(
        info::base_armed(a),
        "the first click makes the name a button"
    );
    assert!(pick(a).window().is_none());
    frame(a);
    click(a, at);
    settle(a, |a| {
        pick(a).window().is_some_and(|w| !w.rows().is_empty())
    });
}

/// The text inside the base window, row by row.
fn window_text(buf: &common::rekey::Buffer) -> String {
    let (x, y) = find(buf, " base of worktree Δ", None).expect("the window");
    let cell = |cx: u16, cy: u16| buf[(cx, cy)].symbol().to_string();
    let rows = (y + 1..buf.area.height).take_while(|cy| cell(x - 1, *cy) == "│");
    rows.map(|cy| (x..x + 54).map(|cx| cell(cx, cy)).collect::<String>() + "\n")
        .collect()
}

/// Type `name` in the window and press enter; tick until git answers.
fn enter(a: &mut App, name: &str) {
    typ(a, name);
    key(a, KeyCode::Enter);
    settle(a, |a| {
        !pick(a)
            .window()
            .is_some_and(|w| matches!(w.stage(), base_pick::Stage::Wait { .. }))
    });
}

// FILES-91, FILES-92, FILES-93, FILES-96, FILES-97: two clicks on the name of the view open the window with the
// local branches; a typed branch becomes the base, the view lists the changes against it, and the
// head names it.
#[test]
fn a_chosen_branch_becomes_the_base_of_the_changed_view() {
    let root = repo("choose");
    let mut a = changed_view(&root);
    assert_eq!(files(&a), [".worktrees/1/a.md", ".worktrees/1/b.md"]);
    // FILES-91: a key takes the button back; a click on the name puts the focus on the tree.
    a.focus_on(Focus::Note);
    let buf = frame(&mut a);
    click(
        &mut a,
        find(&buf, "worktree Δ vs main", None).expect("the name of the view"),
    );
    assert!(info::base_armed(&a));
    assert_eq!(query::focus(&a), Focus::Tree);
    key(&mut a, KeyCode::Down);
    assert!(!info::base_armed(&a), "a key takes the button back");
    open_window(&mut a);
    let rows: Vec<String> = pick(&a)
        .window()
        .unwrap()
        .rows()
        .iter()
        .map(|r| r.to_string())
        .collect();
    assert_eq!(rows, ["agent", "main", "topic"]);
    assert!(screen(&frame(&mut a)).contains("base of worktree Δ"));
    // `tab` puts the matching branch into the field; enter takes it.
    typ(&mut a, "top");
    key(&mut a, KeyCode::Tab);
    enter(&mut a, "");
    assert!(pick(&a).window().is_none(), "the window closes");
    settle(&mut a, |a| files(a) == [".worktrees/1/b.md"]);
    assert_eq!(query::docs(&a).tree_view().base, Some("topic"));
    assert!(screen(&frame(&mut a)).contains("worktree Δ vs topic"));
    let _ = fs::remove_dir_all(root.parent().unwrap());
}

// FILES-94: a branch that only origin has asks for a fetch; `y` fetches it, and it becomes the base.
// FILES-95: a branch that origin does not have either keeps the base and shows the error of git.
#[test]
fn a_branch_of_origin_is_fetched_and_a_failed_fetch_keeps_the_base() {
    let root = repo("fetch");
    let mut a = changed_view(&root);
    open_window(&mut a);
    enter(&mut a, "nowhere");
    assert!(screen(&frame(&mut a)).contains("Fetch it from origin? y / n"));
    key(&mut a, KeyCode::Char('y'));
    settle(&mut a, |a| {
        pick(a)
            .window()
            .is_some_and(|w| matches!(w.stage(), base_pick::Stage::Failed(_)))
    });
    // FILES-95: the whole error of git shows, wrapped in the window.
    let Some(base_pick::Stage::Failed(error)) = pick(&a).window().map(|w| w.stage().clone()) else {
        panic!("failed")
    };
    assert!(
        error.starts_with("nowhere did not come from origin: ") && error.len() > 40,
        "{error}"
    );
    let shown: String = window_text(&frame(&mut a))
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let error: String = error.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(shown.contains(&error), "the whole error: {error}");
    key(&mut a, KeyCode::Esc);
    assert!(pick(&a).window().is_none());
    assert_eq!(
        query::docs(&a).tree_view().base,
        Some("main"),
        "the base stays"
    );

    open_window(&mut a);
    enter(&mut a, "far");
    key(&mut a, KeyCode::Char('y'));
    settle(&mut a, |a| pick(a).window().is_none());
    assert!(
        git(&root, &["branch", "--list", "far"]).contains("far"),
        "a local branch now"
    );
    assert_eq!(query::docs(&a).tree_view().base, Some("far"));
    settle(&mut a, |a| {
        files(a) == [".worktrees/1/a.md", ".worktrees/1/b.md"]
    });
    let _ = fs::remove_dir_all(root.parent().unwrap());
}

/// Tick until the delta has a text of its base, at most `WITHIN`.
fn delta_text(a: &mut App) -> (String, String) {
    wait_for("the text of the base of the delta", || {
        let (label, text) = work::delta_base_of(a);
        let found = text.map(|text| (label.clone(), text));
        found.ok_or_else(|| {
            a.tick();
            label
        })
    })
}

// WORK-14, WORK-15: the delta starts at the base of the worktree and names it at its top.
// WORK-16: a new base of the worktree is read again. WORK-6: `main` and `origin/main` come in turn.
#[test]
fn the_delta_compares_with_the_base_of_the_worktree() {
    let root = repo("delta");
    git(&root, &["fetch", "-q", "origin"]);
    // WORK-15, FILES-97: with no tree, the label names the default base of a worktree.
    common::saved(&root, |s| s.session = 1);
    let mut a = app(&root);
    a.open_file(root.join(".worktrees/1/b.md"));
    a.tick();
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    assert_eq!(
        delta_text(&mut a),
        ("vs worktree base main".into(), "# b\n".into())
    );
    drop(a);
    let mut a = changed_view(&root);
    a.focus_on(Focus::Note);
    a.open_file(root.join(".worktrees/1/b.md"));
    a.tick();
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    assert_eq!(query::docs(&a).work_view().base, Base::Worktree);
    assert_eq!(
        delta_text(&mut a),
        ("vs worktree base main".into(), "# b\n".into())
    );

    open_window(&mut a);
    enter(&mut a, "topic");
    settle(&mut a, |a| query::docs(a).tree_view().base == Some("topic"));
    assert_eq!(
        delta_text(&mut a),
        ("vs worktree base topic".into(), "# b\n".into()),
        "b.md at the merge base with topic"
    );
    let (_, a_at_topic) = {
        a.open_file(root.join(".worktrees/1/a.md"));
        a.tick();
        delta_text(&mut a)
    };
    assert_eq!(
        a_at_topic, "# a\n\nby the agent\n",
        "a.md changed before topic"
    );

    for (base, label) in [
        (Base::LastVisit, "vs git HEAD (no visit saved yet)"),
        (Base::GitHead, "vs git HEAD"),
        (Base::Main, "vs main"),
        (Base::OriginMain, "vs origin/main"),
    ] {
        a.docs_msg(PlainMsg::Work(WorkPlain::SwitchBase));
        assert_eq!(query::docs(&a).work_view().base, base);
        let (got, text) = delta_text(&mut a);
        assert_eq!(got, label);
        let want = if matches!(base, Base::Main | Base::OriginMain) {
            "# a\n"
        } else {
            "# a\n\nby the agent\n"
        };
        assert_eq!(text, want, "{label}");
    }
    let _ = fs::remove_dir_all(root.parent().unwrap());
}

// WORK-17: with no base of the worktree to find, the delta compares with git HEAD and says why at
// its top. WORK-15: a file of the main checkout names its base before any scan of the tree.
#[test]
fn a_missing_worktree_base_compares_with_head() {
    let root = repo("no-base");
    git(&root, &["fetch", "-q", "origin"]);
    // SESSIONS-23: agent session 0 works in the main checkout.
    common::saved(&root, |s| s.session = 0);
    let mut a = app(&root);
    a.open_file(root.join("a.md"));
    a.tick();
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    assert_eq!(
        delta_text(&mut a),
        ("vs worktree base origin/main".into(), "# a\n".into())
    );
    drop(a);
    git(&root, &["branch", "-m", "main", "trunk"]);
    common::saved(&root, |s| s.session = 1);
    let mut a = app(&root);
    a.open_file(root.join(".worktrees/1/b.md"));
    a.tick();
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    let (label, text) = delta_text(&mut a);
    assert!(
        label.starts_with("vs git HEAD (no worktree base: ") && label.contains("main"),
        "{label}"
    );
    assert_eq!(text, "# b\n\nby the agent\n", "the text of HEAD");
    let _ = fs::remove_dir_all(root.parent().unwrap());
}
