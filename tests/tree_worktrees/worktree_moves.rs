//! The kinds of change in the worktree changed view, and the way between the places of a moved
//! file (FILES-83 to FILES-87), in a real git repository with a worktree for agent session 1.

use crate::common;
use common::waits::tick_until;
use common::{app, draw};
use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::{Path, PathBuf};
use zendo::core::app::Target;
use zendo::core::tree::Change;
use zendo::docs::tree::View;
use zendo::runtime::Driver as App;

/// Run git in `dir`, as a test user.
fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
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
}

fn write(p: PathBuf, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A repository on `main` with `a.md` and `b.md`, and the worktree `.worktrees/1` on its own branch.
/// The folder of the test is its own, and a run that stopped before leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let d = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-worktree-moves-{name}-{}",
        zendo::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    write(d.join("a.md"), "# a\n");
    write(d.join("c.md"), "# c\n");
    write(
        d.join("b.md"),
        "# b\n\nThe text of b, long enough for git to see the move.\n",
    );
    write(d.join(".gitignore"), "/.worktrees/\n/.zendo/\n");
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    git(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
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
    // The state of an earlier run can have the tree open already.
    if !a.state.tree {
        a.toggle_tree();
    }
    a.step(|app, cmds| zendo::core::app::tree::show_tree_view(app, cmds, View::WorktreeChanged));
    tick_until(
        &mut a,
        "the answer of git in the worktree changed view",
        |a| !a.docs.tree_view().scanning,
    );
    a
}

/// A click on the button `target`, after a check that its cells show `label`.
fn click(a: &mut App, target: &Target, label: &str) {
    let rows = draw(a, 120, 30);
    let r = a
        .place_of(target)
        .unwrap_or_else(|| panic!("no {target:?} on the screen"));
    let cells: String = rows[usize::from(r.y)]
        .chars()
        .skip(usize::from(r.x))
        .take(3)
        .collect();
    assert_eq!(cells, label, "the button is where it is drawn");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: r.x,
            row: r.y,
            modifiers: KeyModifiers::NONE,
        });
    }
}

/// The change of a file as its row shows it: its letter, and the other place of a move.
fn change(letter: char, to: Option<PathBuf>, from: Option<PathBuf>) -> Change {
    Change { letter, to, from }
}

fn selected(a: &App) -> PathBuf {
    let tree = a.docs.tree_view();
    tree.rows[tree.sel].rel.clone()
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
    std::fs::remove_file(wt.join("c.md")).unwrap();
    let mut a = changed_view(&root);
    let (old, new) = (
        PathBuf::from(".worktrees/1/b.md"),
        PathBuf::from(".worktrees/1/docs/b.md"),
    );
    let tree = a.docs.tree_view();
    assert_eq!(
        tree.changes.get(Path::new(".worktrees/1/a.md")),
        Some(&change('M', None, None))
    );
    assert_eq!(
        tree.changes.get(Path::new(".worktrees/1/n.txt")),
        Some(&change('A', None, None))
    );
    assert_eq!(
        tree.changes.get(&old),
        Some(&change('R', Some(new.clone()), None))
    );
    assert_eq!(
        tree.changes.get(&new),
        Some(&change('R', None, Some(old.clone())))
    );
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains(" M  a.md") && screen.contains(" A  n.txt") && screen.contains(" D  c.md"),
        "{screen}"
    );
    assert!(
        screen.contains(" R  b.md → docs/b.md") && screen.contains("[→]"),
        "{screen}"
    );
    click(&mut a, &Target::TreeMove(new.clone()), "[→]");
    assert_eq!(selected(&a), new, "the new place is selected");
    assert_eq!(
        a.docs
            .library_view()
            .current
            .map(std::path::PathBuf::as_path),
        Some(root.join(&new).as_path()),
        "and its file opens"
    );
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains(" R  b.md") && screen.contains("[←]"),
        "the new place leads back: {screen}"
    );
    assert!(
        screen.contains(" R• b.md"),
        "the open file keeps its dot after the letter: {screen}"
    );
    click(&mut a, &Target::TreeMove(old.clone()), "[←]");
    assert_eq!(selected(&a), old, "the way back selects the old place");
    // The other views show no letters.
    a.step(|app, cmds| zendo::core::app::tree::show_tree_view(app, cmds, View::Worktree));
    a.settle();
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        !screen.contains(" M  a.md") && !screen.contains("[→]"),
        "{screen}"
    );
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
    std::fs::rename(wt.join("b.md"), wt.join("e.md")).unwrap();
    std::fs::rename(wt.join("a.md"), wt.join("a2.md")).unwrap();
    let moved = zendo::core::app::FileOp::Move {
        old: wt.join("b.md"),
        target: wt.join("e.md"),
        done: None,
    };
    let a = changed_view_with(&root, |a| {
        a.send(zendo::core::app::Msg::FileDone {
            op: moved,
            result: Ok(None),
        })
    });
    drop(a);
    // FILES-87: the state keeps the move, so it pairs after a restart too.
    let mut a = changed_view(&root);
    let (old, new) = (
        PathBuf::from(".worktrees/1/b.md"),
        PathBuf::from(".worktrees/1/e.md"),
    );
    let tree = a.docs.tree_view();
    assert_eq!(
        tree.changes.get(&old),
        Some(&change('R', Some(new.clone()), None)),
        "the move of zendo"
    );
    assert_eq!(
        tree.changes.get(Path::new(".worktrees/1/a.md")),
        Some(&change('D', None, None)),
        "a move of the system stays two rows"
    );
    assert_eq!(
        tree.changes.get(Path::new(".worktrees/1/a2.md")),
        Some(&change('A', None, None))
    );
    a.focus_on(zendo::core::app::Focus::Tree);
    a.tree(zendo::core::tree::Msg::Reveal(old.clone()));
    common::key(&mut a, ratatui::crossterm::event::KeyCode::Enter);
    assert_eq!(
        a.docs
            .library_view()
            .current
            .map(std::path::PathBuf::as_path),
        Some(root.join(&new).as_path()),
        "enter follows the move"
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-84: a long new place gives way from its left, and the button stays on its row in a narrow
// tree (the review of W1, W1-1).
#[tokio::test]
async fn a_long_new_place_keeps_its_button() {
    let root = repo("long");
    let wt = root.join(".worktrees/1");
    std::fs::create_dir_all(wt.join("docs/zendo/files/worktree/moves")).unwrap();
    git(&wt, &["mv", "b.md", "docs/zendo/files/worktree/moves/b.md"]);
    let mut a = changed_view(&root);
    let to = PathBuf::from(".worktrees/1/docs/zendo/files/worktree/moves/b.md");
    let rows = draw(&mut a, 90, 30);
    let r = a
        .place_of(&Target::TreeMove(to))
        .expect("the button of the move");
    let cells: String = rows[usize::from(r.y)]
        .chars()
        .skip(usize::from(r.x))
        .take(3)
        .collect();
    assert_eq!(cells, "[→]", "{}", rows[usize::from(r.y)]);
    assert!(
        rows[usize::from(r.y)].contains("b.md → …"),
        "{}",
        rows[usize::from(r.y)]
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-87: only a move that zendo made counts: a note saved under a free name, and a move that the
// runtime refused, pair nothing (the review of W1, W1-3).
#[tokio::test]
async fn a_placed_note_and_a_refused_move_are_no_moves() {
    let root = repo("no-moves");
    let wt = root.join(".worktrees/1");
    let mut a = changed_view(&root);
    a.send(zendo::core::app::Msg::NotePlaced {
        asked: wt.join("b.md"),
        at: wt.join("b-2.md"),
    });
    let refused = zendo::core::app::FileOp::Move {
        old: wt.join("a.md"),
        target: wt.join("z.md"),
        done: None,
    };
    a.send(zendo::core::app::Msg::FileDone {
        op: refused,
        result: Err(zendo::core::app::Refusal::Exists),
    });
    // The state keeps the moves of the tree after each move: only the move that the runtime did.
    let moved = zendo::core::app::FileOp::Move {
        old: wt.join("a.md"),
        target: wt.join("c2.md"),
        done: None,
    };
    a.send(zendo::core::app::Msg::FileDone {
        op: moved,
        result: Ok(None),
    });
    let kept = vec![(
        ".worktrees/1/a.md".to_string(),
        ".worktrees/1/c2.md".to_string(),
    )];
    assert_eq!(a.state.moves, kept);
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-35, FILES-84: the old place of a move is struck, the new place is not (the review of W1,
// W1-9).
#[tokio::test]
async fn the_old_place_of_a_move_is_struck() {
    let root = repo("struck");
    let wt = root.join(".worktrees/1");
    git(&wt, &["mv", "b.md", "e.md"]);
    let mut a = changed_view(&root);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    // The cell of `name` on the first row that has `on` too.
    let struck = |name: &str, on: &str| {
        let (w, h) = (buf.area.width, buf.area.height);
        let row = |y: u16| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        };
        let y = (0..h)
            .find(|&y| row(y).contains(on) && row(y).contains(name))
            .unwrap_or_else(|| panic!("no row with {name} and {on}"));
        let x = row(y)
            .chars()
            .collect::<Vec<_>>()
            .windows(name.len())
            .position(|w| w.iter().collect::<String>() == name)
            .expect("the name") as u16;
        buf[(x, y)]
            .modifier
            .contains(ratatui::style::Modifier::CROSSED_OUT)
    };
    assert!(struck("b.md", "[→]"), "the old place is struck");
    assert!(!struck("e.md", "[←]"), "the new place is not");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}
