//! The branch of the context in the top line and in the float (FILES-59 to FILES-65), in a real git
//! repository on `main` with a worktree on the branch `agent` for agent session 1.

use crate::common;
use common::{app, draw, key, saved};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::text::counts;

use zendo::core::app as core_app;
use zendo::core::docs::editor::read;
use zendo::core::shared::state::Recap;
use zendo::core::shared::tree::View;
use zendo::runtime::platform::{Driver as App, clock};
use zendo_test_support::test_folder;

/// Run git in `dir`, as a test user.
fn git(dir: &Path, args: &[&str]) {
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
}

fn write(p: PathBuf, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A git repository in its own folder on `branch`, with `a.md`. A run that stopped before leaves
/// nothing behind.
fn git_repo(name: &str, branch: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-branch-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", branch]);
    write(d.join("a.md"), "# a\n\nbody main\n");
    write(d.join(".gitignore"), "/.worktrees/\n/.zendo/\n");
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    d
}

/// The repository on `main`, and `.worktrees/1` on the branch `agent`.
fn repo(name: &str) -> PathBuf {
    let d = git_repo(name, "main");
    git(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    write(d.join(".worktrees/1/a.md"), "# a\n\nbody one\n");
    d
}

/// The top line of the screen.
fn top(a: &mut App) -> String {
    draw(a, 120, 30)[0].clone()
}

/// The words of the top line.
fn words(a: &mut App) -> Vec<String> {
    top(a).split_whitespace().map(str::to_string).collect()
}

fn names(a: &mut App, branch: &str) -> bool {
    words(a).iter().any(|w| w == branch)
}

// FILES-59, FILES-65
#[tokio::test]
async fn the_top_line_names_the_branch_of_the_session() {
    let root = repo("session");
    let mut a = app(&root);
    a.switch_session(1);
    a.focus_on(Focus::Claude);
    assert!(
        names(&mut a, "agent") && !names(&mut a, "main"),
        "session 1: its worktree\n{}",
        top(&mut a)
    );
    a.switch_session(2);
    assert!(
        names(&mut a, "main") && !names(&mut a, "agent"),
        "session 2 has no worktree: the main checkout\n{}",
        top(&mut a)
    );
    git(&root, &["checkout", "-q", "-b", "trunk"]);
    // The next look at the disk tells the new branch; zendo looks once a second.
    a.look();
    assert!(
        names(&mut a, "trunk"),
        "a new branch shows without a restart\n{}",
        top(&mut a)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-60
#[tokio::test]
async fn the_top_line_names_the_branch_of_the_document() {
    let root = repo("doc");
    let notes = git_repo("doc-notes", "notes");
    let mut a = app(&root);
    a.switch_session(2);
    a.open_file(notes.join("a.md"));
    a.focus_on(Focus::Note);
    assert!(
        names(&mut a, "notes"),
        "the note pane: the branch of the document\n{}",
        top(&mut a)
    );
    a.focus_on(Focus::Claude);
    assert!(
        names(&mut a, "main") && !names(&mut a, "notes"),
        "the chat: the branch of the session\n{}",
        top(&mut a)
    );
    a.switch_session(1);
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    assert!(
        names(&mut a, "agent"),
        "the version of session 1 is in its worktree\n{}",
        top(&mut a)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

/// The tree open in `view`, with the focus.
fn tree_in(a: &mut App, view: View) {
    if !query::state(a).tree {
        a.toggle_tree();
    }
    while query::docs(a).tree_view().view != view {
        key(a, KeyCode::Char('v'));
    }
    a.focus_on(Focus::Tree);
}

// FILES-61
#[tokio::test]
async fn the_top_line_names_the_branch_of_the_view() {
    let root = repo("view");
    let mut a = app(&root);
    a.switch_session(1);
    a.focus_on(Focus::Tree);
    tree_in(&mut a, View::Text);
    assert!(
        names(&mut a, "main") && !names(&mut a, "agent"),
        "the text view: the main checkout\n{}",
        top(&mut a)
    );
    tree_in(&mut a, View::Worktree);
    assert!(
        names(&mut a, "agent") && !names(&mut a, "main"),
        "the worktree view: the worktree\n{}",
        top(&mut a)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-64
#[tokio::test]
async fn a_worktree_view_without_a_worktree_names_no_branch() {
    let root = repo("no-worktree");
    let mut a = app(&root);
    a.switch_session(1);
    tree_in(&mut a, View::Worktree);
    a.switch_session(2);
    a.focus_on(Focus::Tree);
    assert!(
        query::docs(&a).tree_view().view.is_worktree(),
        "the view stays"
    );
    assert!(
        !names(&mut a, "main") && !names(&mut a, "agent"),
        "no branch\n{}",
        top(&mut a)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-63
#[tokio::test]
async fn holding_m_and_u_names_their_branch() {
    let root = repo("peek");
    git(&root, &["checkout", "-q", "-b", "trunk"]);
    let mut a = app(&root);
    a.switch_session(1);
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    assert!(names(&mut a, "agent"), "{}", top(&mut a));
    key(&mut a, KeyCode::Char('m'));
    assert!(
        names(&mut a, "main") && !names(&mut a, "agent"),
        "m: main\n{}",
        top(&mut a)
    );
    // The key goes up: the held version ends (FILES-46).
    a.on_key(KeyEvent::new_with_kind(
        KeyCode::Char('m'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    ));
    key(&mut a, KeyCode::Char('u'));
    assert!(
        names(&mut a, "trunk") && !names(&mut a, "agent"),
        "u: the main checkout\n{}",
        top(&mut a)
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-62
#[tokio::test]
async fn the_float_names_the_branch_of_the_document() {
    let root = repo("float");
    let notes = git_repo("float-notes", "notes");
    let mut a = app(&root);
    a.switch_session(1);
    a.open_file(notes.join("a.md"));
    a.focus_on(Focus::Claude);
    // `alt-n`: a new note in a float.
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    let screen = draw(&mut a, 120, 40);
    let line = screen
        .iter()
        .find(|l| l.contains("close ]"))
        .unwrap_or_else(|| panic!("no float:\n{}", screen.join("\n")));
    assert!(
        line.contains("agent"),
        "a new note goes to the checkout of the session (FILES-49)\n{line}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

// FILES-80: the branch stands at the left end of the top line, before the path of the document, and
// the buttons stay at the right end.
#[tokio::test]
async fn the_branch_stands_left_of_the_path() {
    let root = repo("left");
    let mut a = app(&root);
    a.switch_session(1);
    a.open_file(root.join(".worktrees/1/a.md"));
    a.focus_on(Focus::Note);
    let line = top(&mut a);
    assert!(line.trim_start().starts_with("agent · a.md"), "{line}");
    assert!(line.trim_end().ends_with("[sound]"), "{line}");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-45, DOC-1: in the main checkout, holding `m` shows the text of `main`, not the text that
// the note pane holds for read mode.
#[tokio::test]
async fn holding_m_in_the_main_checkout_shows_main() {
    let root = git_repo("peek-held", "main");
    write(root.join("a.md"), "# a\n\nbody on disk\n");
    let mut a = app(&root);
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    assert!(
        draw(&mut a, 120, 30)
            .iter()
            .any(|row| row.contains("body on disk")),
        "the file on disk first"
    );
    key(&mut a, KeyCode::Char('m'));
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen.iter().any(|row| row.contains("body main")),
        "m: the text of main\n{}",
        screen.join("\n")
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-45, DOC-2: a move key that ends the peek at `main` moves the read cursor in the rows of
// the session version, which shows again.
#[tokio::test]
async fn a_move_key_that_ends_a_peek_moves_in_the_session_text() {
    let root = git_repo("peek-move", "main");
    write(root.join("a.md"), "# a\n\nshort\n");
    git(&root, &["commit", "-qam", "short"]);
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    let body: String = (0..40).map(|n| format!("paragraph {n}\n\n")).collect();
    write(root.join(".worktrees/1/a.md"), &format!("# a\n\n{body}"));
    let mut a = app(&root);
    a.switch_session(1);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    a.reader(read::Msg::Place { row: 10, col: 0 });
    a.tick();
    key(&mut a, KeyCode::Char('m'));
    let peeked = query::docs(&a).writer().reader().row();
    key(&mut a, KeyCode::Down);
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        peeked + 1,
        "the key moved the cursor"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, FILES-48: while the open document has no version in the session, the model keeps no
// rows of it: the read keys move the cursor in no rows.
#[tokio::test]
async fn no_rows_while_the_document_has_no_version() {
    let root = repo("no-version-rows");
    write(
        root.join("c.md"),
        &format!(
            "# c\n\n{}",
            (0..30).map(|n| format!("line {n}\n\n")).collect::<String>()
        ),
    );
    let mut a = app(&root);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("c.md"));
    a.focus_on(Focus::Note);
    a.tick();
    a.switch_session(1);
    a.focus_on(Focus::Note);
    a.reader(read::Msg::ToTop);
    (0..15).for_each(|_| key(&mut a, KeyCode::Down));
    assert_eq!(
        query::docs(&a).writer().reader().row(),
        0,
        "no rows to move in"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// DOC-7, FILES-45: while `m` waits for the version of `main`, the model keeps the blocks of the
// document, so a version with the same text renders no block again.
#[tokio::test]
async fn a_peek_at_the_same_text_renders_no_block_again() {
    let root = git_repo("peek-renders", "main");
    let body: String = (0..40).map(|n| format!("paragraph {n}\n\n")).collect();
    write(root.join("a.md"), &format!("# a\n\n{body}"));
    git(&root, &["commit", "-qam", "paragraphs"]);
    let mut a = app(&root);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    let before = query::docs(&a).writer().renders();
    assert!(before > 0, "the document rendered its blocks");
    // The key asks for the version of `main`; its answer has not come yet.
    let m = core_app::Msg::Key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE));
    let asked = a.commands_of(m, clock::now());
    assert!(!asked.is_empty(), "the peek asks for the other version");
    assert_eq!(
        query::docs(&a).writer().renders(),
        before,
        "the model keeps its blocks while the peek waits"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-45, BUDGET-1: while the user peeks at the version of `main` of a long note with a recap, a
// draw hashes no text in the size of the note: the note keeps the hash of its text.
#[tokio::test]
async fn a_peek_with_a_recap_hashes_no_text_on_a_draw() {
    let root = git_repo("peek-recap", "main");
    let body: String = (0..5000).map(|n| format!("paragraph {n}\n\n")).collect();
    write(root.join("a.md"), &format!("# a\n\n{body}"));
    git(&root, &["commit", "-qam", "paragraphs"]);
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    write(root.join(".worktrees/1/a.md"), "# a\n\nshort\n");
    let recap = Recap {
        text: "- Decides: the hall.".into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    saved(&root, |s| s.file("a.md").recap = Some(recap));
    let mut a = app(&root);
    a.switch_session(1);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    key(&mut a, KeyCode::Char('m'));
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen.iter().any(|row| row.contains("paragraph 3"))
            && screen.iter().any(|row| row.contains("RECAP")),
        "the text of main with its recap\n{}",
        screen.join("\n")
    );
    let bytes = counts::bytes_hashed();
    draw(&mut a, 120, 30);
    let bytes = counts::bytes_hashed() - bytes;
    assert!(
        query::docs(&a).library_view().peek.is_some(),
        "the peek goes on"
    );
    assert!(
        bytes < body.len() / 8,
        "a draw hashes no text in the size of the note: {bytes} of {}",
        body.len()
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
