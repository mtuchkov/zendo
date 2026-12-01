//! The kinds of change in the worktree changed view, and the way between the places of a moved
//! file (FILES-83 to FILES-87), in a real git repository with a worktree for agent session 1.

mod common;
use common::{app, draw};
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::app::Target;
use zendo::docs::tree::{ChangeKind, View};
use zendo::runtime::Driver as App;

/// Run git in `dir`, as a test user.
fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn write(p: PathBuf, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A repository on `main` with `a.md` and `b.md`, and the worktree `.worktrees/1` on its own branch.
/// The folder of the test is its own, and a run that stopped before leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zendo-worktree-moves-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    write(d.join("a.md"), "# a\n");
    write(d.join("b.md"), "# b\n\nThe text of b, long enough for git to see the move.\n");
    write(d.join(".gitignore"), "/.worktrees/\n/.zendo/\n");
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    git(&d, &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"]);
    d
}

/// The worktree changed view of agent session 1, with the answer of git.
fn changed_view(root: &Path) -> App {
    changed_view_with(root, |_| {})
}

/// The worktree changed view, after `before` (what zendo did in the worktree).
fn changed_view_with(root: &Path, before: impl FnOnce(&mut App)) -> App {
    let mut a = app(root);
    before(&mut a);
    a.switch_session(1);
    a.toggle_tree();
    a.step(|app, cmds| zendo::app::tree::show_tree_view(app, cmds, View::WorktreeChanged));
    let end = Instant::now() + Duration::from_secs(20);
    while a.docs.files.tree().scanning() {
        assert!(Instant::now() < end, "timeout");
        std::thread::sleep(Duration::from_millis(10));
        a.tick();
    }
    a
}

fn click(a: &mut App, target: &Target) {
    let r = a.place_of(target).unwrap_or_else(|| panic!("no {target:?} on the screen"));
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: r.x, row: r.y, modifiers: KeyModifiers::NONE });
    }
}

fn selected(a: &App) -> PathBuf {
    let tree = a.docs.files.tree();
    tree.rows()[tree.sel].rel.clone()
}

// FILES-83, FILES-84, FILES-85, FILES-86, FILES-87: `a_move_leads_to_its_new_place_and_back`.
#[tokio::test]
async fn a_move_leads_to_its_new_place_and_back() {
    let root = repo("back");
    let wt = root.join(".worktrees/1");
    std::fs::create_dir_all(wt.join("docs")).unwrap();
    git(&wt, &["mv", "b.md", "docs/b.md"]);
    write(wt.join("a.md"), "# a\n\nchanged\n");
    write(wt.join("n.txt"), "new\n");
    let mut a = changed_view(&root);
    let (old, new) = (PathBuf::from(".worktrees/1/b.md"), PathBuf::from(".worktrees/1/docs/b.md"));
    let tree = a.docs.files.tree();
    assert_eq!(tree.change(Path::new(".worktrees/1/a.md")), Some(&ChangeKind::Modified));
    assert_eq!(tree.change(Path::new(".worktrees/1/n.txt")), Some(&ChangeKind::Added));
    assert_eq!(tree.change(&old), Some(&ChangeKind::MovedTo(new.clone())));
    assert_eq!(tree.change(&new), Some(&ChangeKind::MovedFrom(old.clone())));
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(screen.contains(" M  a.md") && screen.contains(" A  n.txt"), "{screen}");
    assert!(screen.contains(" R  b.md → docs/b.md") && screen.contains("[→]"), "{screen}");
    click(&mut a, &Target::TreeMove(new.clone()));
    assert_eq!(selected(&a), new, "the new place is selected");
    assert_eq!(a.docs.files.current_path(), Some(root.join(&new).as_path()), "and its file opens");
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(screen.contains(" R  b.md") && screen.contains("[←]"), "the new place leads back: {screen}");
    click(&mut a, &Target::TreeMove(old.clone()));
    assert_eq!(selected(&a), old, "the way back selects the old place");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-86, FILES-87: a move that zendo made pairs its places, though git sees a deleted and a new
// file; `enter` on the old place opens the file at the new one. A move that zendo did not make
// stays two rows.
#[tokio::test]
async fn a_move_of_zendo_pairs_its_places_and_enter_follows_it() {
    let root = repo("own");
    let wt = root.join(".worktrees/1");
    std::fs::rename(wt.join("b.md"), wt.join("c.md")).unwrap();
    std::fs::rename(wt.join("a.md"), wt.join("a2.md")).unwrap();
    let mut a = changed_view_with(&root, |a| a.files(zendo::app::FilesMsg::Moved { old: wt.join("b.md"), new: wt.join("c.md") }));
    let (old, new) = (PathBuf::from(".worktrees/1/b.md"), PathBuf::from(".worktrees/1/c.md"));
    let tree = a.docs.files.tree();
    assert_eq!(tree.change(&old), Some(&ChangeKind::MovedTo(new.clone())), "the move of zendo");
    assert_eq!(tree.change(Path::new(".worktrees/1/a.md")), Some(&ChangeKind::Deleted), "a move of the system stays two rows");
    assert_eq!(tree.change(Path::new(".worktrees/1/a2.md")), Some(&ChangeKind::Added));
    a.focus_on(zendo::app::Focus::Tree);
    a.tree(zendo::app::TreeMsg::Reveal(old.clone()));
    common::key(&mut a, ratatui::crossterm::event::KeyCode::Enter);
    assert_eq!(a.docs.files.current_path(), Some(root.join(&new).as_path()), "enter follows the move");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}
