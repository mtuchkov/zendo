//! The worktree views of the file tree and the recap of the worktree (FILES-26 to FILES-37), in a
//! real git repository with a worktree for agent session 1; agent session 0 works in the main
//! checkout (SESSIONS-23).
use crate::common;
use crate::common::docs_mode;
use crate::common::file_act;
use crate::common::session_key;
use common::waits::tick_until;
use common::{app, ask_slow_in, draw, key, select_open_document, until};
use ratatui::backend::TestBackend;
use zendo::core::docs;
use zendo::core::shared::disk::Source;
use zendo::core::shared::read_place;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{env, fs, process};
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, info, wake};
use zendo::core::shared::file_prompt::FilePrompt;
use zendo::core::shared::tree::View;
use zendo::docs::disk;
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;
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

/// A repository on `main` with `a.md`, `b.md` and `c.md`, and the worktree `.worktrees/1` on its own
/// branch. The folder of the test is its own, and a run that stopped before leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-worktree-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    for f in ["a", "b", "c"] {
        write(d.join(format!("{f}.md")), &format!("# {f}\n"));
    }
    write(d.join(".gitignore"), "/.worktrees/\n/.zendo/\n");
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    git(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    d
}

/// The tree open in `view`.
fn tree_in(root: &Path, view: View) -> App {
    tree_with_keys(root, view, "")
}

/// The same, with the keymap file `keys` of the user.
fn tree_with_keys(root: &Path, view: View, keys: &str) -> App {
    // SESSIONS-23: agent session 1 has the worktree `.worktrees/1`; session 0 works in the main checkout.
    common::saved(root, |s| s.session = 1);
    let mut a = if keys.is_empty() {
        app(root)
    } else {
        common::app_with_keys(root, keys)
    };
    a.toggle_tree();
    // As a click on its letter: `v` would show the hint over the tree (FILES-73, FILES-74).
    a.tree(docs::Msg::tree_show_view(view));
    // FILES-79: the text views walk the files on a thread.
    a.settle();
    a
}

/// Tick until the worktree changed view has the answer of git (ADR 0009), at most `WITHIN`.
fn settle(a: &mut App) {
    tick_until(a, "the answer of git in the worktree changed view", |a| {
        !query::docs(a).tree_view().scanning
    });
}

fn files(a: &App) -> Vec<String> {
    query::docs(a)
        .tree_view()
        .files
        .iter()
        .map(|p| p.display().to_string())
        .collect()
}

// FILES-26
#[test]
fn the_worktree_view_lists_the_files_of_the_session_worktree() {
    let root = repo("view");
    write(root.join(".worktrees/1/src/new.rs"), "fn main() {}\n");
    write(root.join("main-only.md"), "# only in the main checkout\n");
    let a = tree_in(&root, View::Worktree);
    let files = files(&a);
    assert!(
        files.contains(&".worktrees/1/a.md".to_string()),
        "{files:?}"
    );
    assert!(
        files.contains(&".worktrees/1/src/new.rs".to_string()),
        "{files:?}"
    );
    assert!(
        files.iter().all(|f| f.starts_with(".worktrees/1/")),
        "no file of the main checkout: {files:?}"
    );
    let rows: Vec<String> = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .map(|r| r.name.clone())
        .collect();
    assert!(
        rows.contains(&"a.md".to_string()),
        "the rows start in the worktree: {rows:?}"
    );
}

// FILES-27, FILES-33, FILES-35
#[test]
fn the_changed_view_lists_what_differs_from_main() {
    let root = repo("changed");
    let wt = root.join(".worktrees/1");
    write(wt.join("a.md"), "# a\n\nchanged\n");
    git(&wt, &["commit", "-q", "-am", "change a"]);
    fs::remove_file(wt.join("b.md")).unwrap();
    write(wt.join("n.txt"), "new\n");
    let mut a = tree_in(&root, View::WorktreeChanged);
    settle(&mut a);
    assert_eq!(
        files(&a),
        [
            ".worktrees/1/a.md",
            ".worktrees/1/b.md",
            ".worktrees/1/n.txt"
        ]
    );
    assert!(
        query::docs(&a)
            .tree_view()
            .deleted
            .contains(Path::new(".worktrees/1/b.md")),
        "b.md is deleted"
    );

    // A deleted file does not open.
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        ".worktrees/1/b.md",
    ))));
    key(&mut a, KeyCode::Enter);
    assert!(
        query::docs(&a)
            .library_view()
            .current
            .is_none_or(|p| !p.ends_with("b.md")),
        "{:?}",
        query::docs(&a).library_view().current
    );

    // A new change shows without a restart.
    write(wt.join("c.md"), "# c\n\nchanged too\n");
    a.tree(docs::Msg::tree_scan_again());
    a.tick();
    settle(&mut a);
    assert!(
        files(&a).contains(&".worktrees/1/c.md".to_string()),
        "{:?}",
        files(&a)
    );
}

// ADR 0009, FILES-32: a switch of the session does not wait for git. The view says that it reads
// the changes, and the rows come on a later tick.
#[tokio::test]
async fn the_changed_view_reads_git_off_the_ui_thread() {
    let root = repo("thread");
    write(root.join(".worktrees/1/a.md"), "# a\n\nchanged\n");
    let mut a = tree_in(&root, View::WorktreeChanged);
    a.switch_session(2);
    a.send(core_app::Msg::Resize {
        width: 120,
        height: 30,
    });
    // The key of agent session 1: the scan is a command that the runtime has not done yet.
    a.send_waiting(core_app::Msg::Key(KeyEvent::new(
        KeyCode::F(7),
        KeyModifiers::NONE,
    )));
    assert!(
        query::docs(&a).tree_view().scanning,
        "git runs away from the UI loop"
    );
    assert!(
        query::docs(&a).tree_view().files.is_empty(),
        "{:?}",
        query::docs(&a).tree_view().files
    );
    let mut term = ratatui::Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, clock::now()))).unwrap();
    let screen: String = term
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(screen.contains("Reading the changes"), "{screen}");
    settle(&mut a);
    assert_eq!(files(&a), [".worktrees/1/a.md"]);
}

// ADR 0009, FILES-27: when the answer of git comes, the selection goes to the open file, as it did
// when git ran on the UI thread.
#[test]
fn the_changed_view_selects_the_open_file_when_git_answers() {
    let root = repo("select");
    for f in ["a", "b", "c"] {
        write(
            root.join(format!(".worktrees/1/{f}.md")),
            &format!("# {f}\n\nchanged\n"),
        );
    }
    let mut a = tree_in(&root, View::Worktree);
    a.open_file(root.join(".worktrees/1/c.md"));
    key(&mut a, KeyCode::Char('v'));
    a.settle();
    assert_eq!(query::docs(&a).tree_view().view, View::WorktreeChanged);
    settle(&mut a);
    let t = query::docs(&a).tree_view();
    assert_eq!(
        t.rows.get(t.sel).map(|r| r.rel.clone()),
        Some(PathBuf::from(".worktrees/1/c.md"))
    );
}

// ADR 0009, FILES-27: a reveal while git reads selects the file in the rows of the answer, also when
// the view kept the rows of the last answer meanwhile.
#[test]
fn a_reveal_while_git_reads_selects_the_file_in_the_new_rows() {
    let root = repo("reveal");
    write(root.join(".worktrees/1/c.md"), "# c\n\nchanged\n");
    let mut a = tree_in(&root, View::WorktreeChanged);
    a.open_file(root.join(".worktrees/1/c.md"));
    settle(&mut a);
    a.toggle_tree();
    write(root.join(".worktrees/1/a.md"), "# a\n\nchanged\n");
    write(root.join(".worktrees/1/b.md"), "# b\n\nchanged\n");
    a.toggle_tree();
    settle(&mut a);
    let t = query::docs(&a).tree_view();
    assert_eq!(
        t.rows.get(t.sel).map(|r| r.rel.clone()),
        Some(PathBuf::from(".worktrees/1/c.md"))
    );
}

// ADR 0009: when git fails, the worktree changed view shows the error, not an empty list.
#[test]
fn a_git_error_shows_in_the_changed_view() {
    let root = repo("error");
    git(&root, &["branch", "-m", "main", "trunk"]);
    let mut a = tree_in(&root, View::WorktreeChanged);
    settle(&mut a);
    assert!(query::docs(&a).tree_view().files.is_empty());
    assert!(
        query::docs(&a)
            .tree_view()
            .error
            .is_some_and(|e| e.contains("main")),
        "{:?}",
        query::docs(&a).tree_view().error
    );
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(screen.contains("Cannot read the changes"), "{screen}");
    assert!(!screen.contains("No changes against main"), "{screen}");
}

// FILES-31, FILES-32. Async: the chat of the other session starts the agent.
#[tokio::test]
async fn the_worktree_views_follow_the_agent_session() {
    let root = repo("session");
    let mut a = tree_in(&root, View::Worktree);
    assert_eq!(
        query::docs(&a).tree_view().worktree.as_deref(),
        Some(Path::new(".worktrees/1"))
    );
    a.switch_session(2);
    a.settle();
    assert_eq!(
        query::docs(&a).tree_view().worktree,
        None,
        "agent session 3 has no worktree"
    );
    assert!(
        query::docs(&a).tree_view().files.is_empty(),
        "{:?}",
        query::docs(&a).tree_view().files
    );
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains("has no") && screen.contains("worktree yet"),
        "{screen}"
    );
    a.tree(docs::Msg::tree_show_view(View::Text));
    key(&mut a, KeyCode::Char('v'));
    a.settle();
    assert!(
        !query::docs(&a).tree_view().view.is_worktree(),
        "v skips the worktree views: {:?}",
        query::docs(&a).tree_view().view
    );
    a.switch_session(1);
    a.settle();
    assert_eq!(
        query::docs(&a).tree_view().worktree.as_deref(),
        Some(Path::new(".worktrees/1"))
    );
}

// FILES-34
#[test]
fn a_file_of_the_worktree_opens_with_the_worktree_in_its_head() {
    let root = repo("open");
    let mut a = tree_in(&root, View::Worktree);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        ".worktrees/1/a.md",
    ))));
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(".worktrees/1/a.md").as_path())
    );
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen[0].contains(" a.md") && !screen[0].contains("worktree 1"),
        "the top line has the path in the worktree: {}",
        screen[0]
    );
    let title = screen
        .iter()
        .find(|r| r.contains("worktree 1"))
        .expect("the worktree in the head of the note");
    assert!(
        title.trim_end().ends_with("worktree 1") && title.contains('a'),
        "at the right end of the title: {title}"
    );
    // The delta compares with the HEAD of the worktree, not of the main checkout.
    let head = Source::Head {
        root: root.clone(),
        rel: ".worktrees/1/a.md".into(),
    };
    assert_eq!(
        disk::read(&root.join(".locks"), &head).as_deref(),
        Some("# a\n")
    );
}

// FILES-37: the agent works on a slow question of the session of the worktree.
#[tokio::test]
async fn file_actions_in_a_worktree_ask_first_while_the_agent_works() {
    let root = repo("confirm");
    // KEYMAP-11 (review R2B-9): the popup names the first key of `yes` of the keymap.
    let mut a = tree_with_keys(&root, View::Worktree, "[question]\nyes = [\"f9\", \"y\"]\n");
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        ".worktrees/1/a.md",
    ))));

    // The agent is idle: the usual question.
    key(&mut a, KeyCode::Delete);
    assert!(query::docs(&a).library_view().prompt.is_some());
    key(&mut a, KeyCode::Esc);
    assert!(query::docs(&a).library_view().prompt.is_none());

    // The agent of the session answers: a popup asks first; a key other than y cancels.
    ask_slow_in(&mut a, 1);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(PathBuf::from(Path::new(
        ".worktrees/1/a.md",
    ))));
    key(&mut a, KeyCode::Delete);
    assert!(
        query::docs(&a).library_view().prompt.is_none() && query::docs(&a).library_view().confirm
    );
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(screen.contains("works in this worktree"), "{screen}");
    assert!(
        screen.contains("? f9 yes ·") && !screen.contains("y yes"),
        "the popup names the key of the keymap:\n{screen}"
    );
    key(&mut a, KeyCode::Char('n'));
    assert!(
        !query::docs(&a).library_view().confirm && query::docs(&a).library_view().prompt.is_none()
    );
    key(&mut a, KeyCode::F(2));
    key(&mut a, KeyCode::Char('y'));
    assert!(
        matches!(
            query::docs(&a).library_view().prompt,
            Some(FilePrompt::Rename(..))
        ),
        "after y, the question of the rename"
    );
}

// FILES-28, FILES-29, FILES-36
#[tokio::test]
async fn the_worktree_recap_refreshes_every_10_minutes_when_it_changed() {
    let root = repo("recap");
    let wt = root.join(".worktrees/1");
    write(wt.join("a.md"), "# a\n\nchanged\n");
    let mut a = tree_in(&root, View::WorktreeChanged);
    common::start_agent(&mut a);
    until(&mut a, "the agent is ready", |a| {
        query::agent(a).agent_ready()
    })
    .await;
    let recap = |a: &App| {
        query::state(a)
            .files
            .get(".worktrees/1")
            .and_then(|f| f.recap.as_ref())
            .map(|r| (r.text.clone(), r.of_hash.clone()))
    };

    // The first recap.
    until(&mut a, "the recap", |a| recap(a).is_some()).await;
    let (text, first) = recap(&a).unwrap();
    assert!(text.contains("1 file"), "{text}");
    let screen = draw(&mut a, 120, 30).join("\n");
    assert!(
        screen.contains("RECAP ·") && screen.contains("The worktree changes"),
        "the recap is at the bottom of the tree: {screen}"
    );

    // A new change: no recap before 10 minutes, a new one after. VIEW-11: the model asks for a
    // wake at the time of the next check, and the timer message of that wake starts the recap.
    let due = |a: &App| {
        wake::timers(a)
            .into_iter()
            .find(|(name, _)| *name == "worktree recap")
            .and_then(|(_, at)| at)
    };
    let tick = |a: &mut App, at: Instant| a.send_at(core_app::Msg::Tick, clock::at(at));
    write(wt.join("n.txt"), "new\n");
    let next = due(&a).expect("the worktree view waits for its next check");
    assert!(
        wake::next_wake(&a).is_some_and(|wake| wake <= next),
        "a wake at the check at the latest"
    );
    assert!(
        next > query::now(&a).instant + Duration::from_secs(9 * 60),
        "ten minutes after the last check: {:?}",
        next.saturating_duration_since(query::now(&a).instant)
    );
    tick(&mut a, next - Duration::from_secs(5 * 60));
    assert!(
        query::agent(&a).takes_worktree_recap(),
        "no recap at 5 minutes"
    );
    tick(&mut a, next);
    until(&mut a, "a new recap", |a| {
        recap(a).is_some_and(|(_, h)| h != first)
    })
    .await;
    assert!(recap(&a).unwrap().0.contains("2 files"), "{:?}", recap(&a));

    // No change: no recap.
    let next = due(&a).expect("the next check");
    tick(&mut a, next);
    assert!(
        query::agent(&a).takes_worktree_recap(),
        "no recap without a change"
    );
    assert!(
        query::agent(&a)
            .threads()
            .values()
            .all(|t| t.items().is_empty()),
        "the chat has no recap"
    );
}

// WORK-12, FILES-34: the recap of a file of a worktree without changes tells the last commit of the
// file in the branch of the worktree.
#[test]
fn the_last_commit_of_a_worktree_file_comes_from_the_worktree() {
    let root = repo("commit");
    let wt = root.join(".worktrees/1");
    write(wt.join("a.md"), "# a\n\nchanged\n");
    git(&wt, &["commit", "-q", "-am", "agent changes a"]);
    let commit = disk::last_commit(&root, ".worktrees/1/a.md", 8000).unwrap_or_default();
    assert!(commit.contains("agent changes a"), "{commit:?}");
    assert!(
        disk::last_commit(&root, "a.md", 8000).is_some_and(|c| c.contains("start")),
        "a file of the main checkout as before"
    );
}

// ----- The document of the session (docs/zendo/files/files-worktree-note.md) ------------------

/// `repo(name)`, where `a.md` says `body main` on `main`, `body one` in `.worktrees/1` and `body two`
/// in the worktree `.worktrees/2`. Agent session 4 has no worktree; agent session 1 works in the main
/// checkout.
fn two_worktrees(name: &str) -> PathBuf {
    let root = repo(name);
    write(root.join("a.md"), "# a\n\nbody main\n");
    git(&root, &["commit", "-q", "-am", "main body"]);
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/2", "-b", "agent2"],
    );
    write(root.join(".worktrees/1/a.md"), "# a\n\nbody one\n");
    write(root.join(".worktrees/2/a.md"), "# a\n\nbody two\n");
    root
}

fn screen(a: &mut App) -> String {
    draw(a, 120, 30).join("\n")
}

/// The file that the last question of agent session `n` attached, from the root.
fn attached(a: &App, n: usize) -> Option<String> {
    query::agent(a)
        .threads()
        .get(&session_key(n))?
        .files()
        .last()
        .cloned()
        .flatten()
}

/// Ask in the chat of the active session and wait until the agent answers.
async fn ask(a: &mut App) {
    a.focus_on(Focus::Claude);
    for c in "what is it".chars() {
        key(a, KeyCode::Char(c));
    }
    key(a, KeyCode::Enter);
    let k = info::key(a);
    until(a, "the end of the turn with an answer", |a| {
        query::agent(a).threads().get(&k).is_some_and(|t| {
            t.busy().is_none()
                && t.items()
                    .iter()
                    .any(|i| matches!(i, core_app::Item::Agent(_)))
        })
    })
    .await;
}

// FILES-38
#[tokio::test(flavor = "multi_thread")]
async fn a_question_names_the_document_of_its_session() {
    let root = two_worktrees("ask");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.open_file(root.join(".worktrees/1/a.md"));
    a.switch_session(2);
    a.settle();
    a.open_panel();
    select_open_document(&mut a);
    ask(&mut a).await;
    assert_eq!(attached(&a, 2).as_deref(), Some(".worktrees/2/a.md"));
    let _ = fs::remove_dir_all(&root);
}

// FILES-39, FILES-42
#[tokio::test]
async fn choosing_a_session_shows_its_version_of_the_document() {
    let root = two_worktrees("choose");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.open_file(root.join("a.md"));
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(".worktrees/1/a.md").as_path()),
        "a file opens in the version of the session"
    );
    a.focus_on(Focus::Note);
    assert!(screen(&mut a).contains("body one"));
    a.switch_session(2);
    a.settle();
    assert!(screen(&mut a).contains("body two"));
    a.switch_session(3);
    a.settle();
    assert!(
        screen(&mut a).contains("body main"),
        "no worktree: the main checkout"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-40, FILES-41, FILES-44
#[tokio::test(flavor = "multi_thread")]
async fn a_missing_document_says_so_and_comes_back() {
    let root = two_worktrees("missing");
    write(root.join(".worktrees/1/new.md"), "# new\n\nonly in one\n");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.open_file(root.join(".worktrees/1/new.md"));
    a.switch_session(2);
    a.settle();
    a.focus_on(Focus::Note);
    let s = screen(&mut a);
    assert!(
        s.contains("This document does not exist in this session.") && !s.contains("only in one"),
        "{s}"
    );
    ask(&mut a).await;
    assert_eq!(attached(&a, 2), None, "a question without a note file");
    a.switch_session(1);
    a.settle();
    assert!(
        screen(&mut a).contains("only in one"),
        "back in its session"
    );
    a.switch_session(2);
    a.settle();
    write(root.join(".worktrees/2/new.md"), "# new\n\nnow in two\n");
    a.look();
    assert!(
        screen(&mut a).contains("now in two"),
        "it shows as soon as it exists"
    );
    let _ = fs::remove_dir_all(&root);
}

// TOOLS-5: the choice of the open document stays when the session gets a checkout of its own and
// the note pane follows the document into it.
#[tokio::test(flavor = "multi_thread")]
async fn the_choice_of_the_document_stays_when_the_session_gets_a_checkout() {
    let root = two_worktrees("tools-checkout");
    let mut a = app(&root);
    a.switch_session(3);
    a.settle();
    a.open_file(root.join("a.md"));
    a.settle();
    a.open_panel();
    select_open_document(&mut a);
    git(
        &root,
        &["worktree", "add", "-q", ".worktrees/3", "-b", "agent3"],
    );
    a.look();
    let moved = root.join(".worktrees/3/a.md");
    until(&mut a, "the moved document shows", |a| {
        query::docs(a).library_view().current == Some(&moved)
    })
    .await;
    a.open_panel();
    assert!(
        draw(&mut a, 160, 40)
            .iter()
            .any(|r| r.contains("[x] open document")),
        "the choice stays"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-43
#[tokio::test]
async fn choosing_a_terminal_keeps_the_document() {
    let root = two_worktrees("terminal");
    let mut a = App::new(core_app::Config {
        programs: core_app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.switch_session(2);
    a.settle();
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    assert!(
        query::agent(&a).pane_slot().is_some(),
        "the terminal is in the chat pane"
    );
    assert_eq!(
        query::docs(&a).library_view().current.map(PathBuf::as_path),
        Some(root.join(".worktrees/2/a.md").as_path())
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-45, FILES-46, FILES-47, FILES-48
#[tokio::test]
async fn holding_m_and_u_shows_main_and_the_disk_until_the_key_goes_up() {
    use zendo::keys::{KeyEvent, KeyEventKind, KeyModifiers};
    let root = two_worktrees("peek");
    write(root.join("a.md"), "# a\n\nbody on disk\n");
    write(root.join(".worktrees/1/new.md"), "# new\n\nonly in one\n");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('m'));
    let s = screen(&mut a);
    assert!(
        s.contains("body main") && s.contains("main · a.md"),
        "m: the last commit of main\n{s}"
    );
    a.on_key(KeyEvent::new_with_kind(
        KeyCode::Char('m'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    ));
    assert!(
        screen(&mut a).contains("body one"),
        "the key went up: the version of the session"
    );
    key(&mut a, KeyCode::Char('u'));
    let s = screen(&mut a);
    assert!(
        s.contains("body on disk") && s.contains("disk · a.md"),
        "u: the main checkout on disk\n{s}"
    );
    // VIEW-11: no auto-repeat of the key comes: the model asks for a wake, and the wake ends it.
    let peek = |a: &App| {
        wake::timers(a)
            .into_iter()
            .find(|(name, _)| *name == "peek")
            .and_then(|(_, at)| at)
    };
    let ends = peek(&a).expect("the held key has an end");
    for _ in 0..20 {
        let Some(wake) = wake::next_wake(&a).filter(|_| peek(&a).is_some()) else {
            break;
        };
        assert!(
            wake <= ends,
            "a wake comes at the end of the held key at the latest"
        );
        let now = query::now(&a).instant;
        a.send_at(core_app::Msg::Tick, clock::at(wake.max(now)));
    }
    assert!(
        screen(&mut a).contains("body one"),
        "the auto-repeat stopped: the key is up"
    );
    a.open_file(root.join(".worktrees/1/new.md"));
    key(&mut a, KeyCode::Char('m'));
    assert!(screen(&mut a).contains("This document does not exist in main."));
    let _ = fs::remove_dir_all(&root);
}

// TICKET-5, FILES-46: the answer for a version comes after its key went up, or after the other
// key came down: the screen does not take it.
#[tokio::test]
async fn a_late_answer_for_a_held_key_is_dropped() {
    use zendo::core::app::{Cmd, Msg};
    use zendo::keys::{KeyEvent, KeyEventKind, KeyModifiers};
    let root = two_worktrees("peek-late");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.open_file(root.join("a.md"));
    a.focus_on(Focus::Note);
    let down = |c: char| Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    let asked = |commands: Vec<Cmd>| {
        let read = commands.into_iter().find_map(|c| match c {
            Cmd::Read { why, .. } => Some(why),
            _ => None,
        });
        read.expect("the key asks for a version")
    };
    let late = || Some("# a\n\nlate text\n".to_string());
    let why = asked(a.commands_of(down('m'), a.now()));
    a.commands_of(
        Msg::Key(KeyEvent::new_with_kind(
            KeyCode::Char('m'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        )),
        a.now(),
    );
    a.commands_of(Msg::WasRead { why, text: late() }, a.now());
    assert!(
        screen(&mut a).contains("body one"),
        "the key is up: the version of the session stays"
    );
    let why = asked(a.commands_of(down('m'), a.now()));
    asked(a.commands_of(down('u'), a.now()));
    a.commands_of(Msg::WasRead { why, text: late() }, a.now());
    assert!(
        !screen(&mut a).contains("late text"),
        "`u` is held: the answer for `m` is dropped"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-49
#[tokio::test]
async fn a_new_note_is_saved_in_the_checkout_of_the_session() {
    let root = two_worktrees("new-note");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    a.editor(docs::Msg::editor_write_new());
    for c in "idea\n\nwritten in one".chars() {
        key(
            &mut a,
            if c == '\n' {
                KeyCode::Enter
            } else {
                KeyCode::Char(c)
            },
        );
    }
    a.save();
    let saved = query::docs(&a).library_view().current.cloned().unwrap();
    assert!(
        saved.starts_with(root.join(".worktrees/1/docs/notes")) && saved.exists(),
        "{}",
        saved.display()
    );
    assert!(
        !root.join("docs/notes").exists(),
        "nothing in the main checkout"
    );
    a.editor(docs::Msg::editor_mode(Mode::Read));
    assert!(screen(&mut a).contains("written in one"));
    a.switch_session(3);
    a.settle();
    a.editor(docs::Msg::editor_write_new());
    for c in "other".chars() {
        key(&mut a, KeyCode::Char(c));
    }
    a.save();
    assert!(
        query::docs(&a)
            .library_view()
            .current
            .cloned()
            .unwrap()
            .starts_with(root.join("docs/notes")),
        "no worktree: the main checkout"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-49, NOTESREP-1: with the notes in a notes repo outside the repository, a new note goes
// there, also while the agent session has a worktree.
#[tokio::test]
async fn a_new_note_of_a_notes_repo_stays_in_the_notes_repo() {
    let root = two_worktrees("notes-repo");
    let notes = test_folder::own(env::temp_dir().join(format!(
        "zendo-worktree-notes-repo-dir-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&notes);
    fs::create_dir_all(&notes).unwrap();
    let mut a = App::new(core_app::Config {
        root: root.clone(),
        notes_dir: notes.clone(),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    })
    .unwrap();
    a.switch_session(1);
    a.settle();
    a.editor(docs::Msg::editor_write_new());
    for c in "kept".chars() {
        key(&mut a, KeyCode::Char(c));
    }
    a.save();
    let saved = query::docs(&a).library_view().current.cloned().unwrap();
    assert!(
        saved.starts_with(&notes) && saved.exists(),
        "{}",
        saved.display()
    );
    assert!(
        !root.join(".worktrees/1/docs").exists(),
        "nothing in the worktree"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

/// Open a file as the user does in the active session, and let zendo see it.
fn open_in(a: &mut App, root: &Path, rel: &str) {
    a.focus_on(Focus::Note);
    a.open_file(root.join(rel));
    a.tick();
}

fn current(a: &App, root: &Path) -> String {
    query::docs(a)
        .library_view()
        .current
        .map(PathBuf::as_path)
        .and_then(|p| p.strip_prefix(root).ok())
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}

// FILES-50, FILES-51
#[tokio::test]
async fn a_session_opens_its_last_document_again() {
    let root = two_worktrees("last-doc");
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    open_in(&mut a, &root, "a.md");
    a.switch_session(2);
    a.settle();
    open_in(&mut a, &root, "b.md");
    a.switch_session(1);
    a.settle();
    assert_eq!(
        current(&a, &root),
        ".worktrees/1/a.md",
        "back in session 2: its last document"
    );
    a.focus_on(Focus::Note);
    assert!(screen(&mut a).contains("body one"));
    a.switch_session(2);
    a.settle();
    assert_eq!(
        current(&a, &root),
        ".worktrees/2/b.md",
        "back in session 3: its last document"
    );
    a.switch_session(3);
    a.settle();
    assert_eq!(
        current(&a, &root),
        "b.md",
        "no last document: the open document stays"
    );
    fs::remove_file(root.join(".worktrees/1/a.md")).unwrap();
    a.switch_session(1);
    a.settle();
    assert_eq!(
        current(&a, &root),
        ".worktrees/1/a.md",
        "the last document is gone: its tab stays (TABS-19)"
    );
    a.look();
    a.tick();
    assert!(
        draw(&mut a, 120, 30)
            .iter()
            .any(|r| r.contains("does not exist in this session")),
        "the tab shows the note of FILES-40"
    );
    let _ = fs::remove_dir_all(&root);
}

// TABS-13
#[tokio::test]
async fn the_last_document_of_a_session_stays_after_a_restart() {
    let root = two_worktrees("last-doc-restart");
    let mut a = app(&root);
    a.switch_session(2);
    a.settle();
    open_in(&mut a, &root, "c.md");
    a.switch_session(3);
    a.settle();
    open_in(&mut a, &root, "b.md");
    drop(a);
    let mut a = app(&root);
    a.switch_session(2);
    a.settle();
    assert_eq!(current(&a, &root), ".worktrees/2/c.md");
    let _ = fs::remove_dir_all(&root);
}

// TABS-14
#[tokio::test]
async fn the_last_document_of_a_session_follows_a_rename() {
    let root = two_worktrees("last-doc-rename");
    let mut a = app(&root);
    a.switch_session(3);
    a.settle();
    open_in(&mut a, &root, "b.md");
    a.switch_session(4);
    a.settle();
    open_in(&mut a, &root, "c.md");
    file_act(&mut a, "b.md", 'r');
    for _ in 0.."b.md".len() {
        key(&mut a, KeyCode::Backspace);
    }
    for c in "beta.md".chars() {
        key(&mut a, KeyCode::Char(c));
    }
    key(&mut a, KeyCode::Enter);
    assert!(root.join("beta.md").exists());
    a.switch_session(3);
    a.settle();
    assert_eq!(current(&a, &root), "beta.md");
    let _ = fs::remove_dir_all(&root);
}

/// A long document in `.worktrees/1`: the view must scroll to show its end.
fn long_doc(root: &Path) {
    let body: String = (1..=200).map(|i| format!("line {i}\n\n")).collect();
    write(
        root.join(".worktrees/1/long.md"),
        &format!("# long\n\n{body}"),
    );
}

/// The place of the read cursor and the view: (scroll, row).
fn place(a: &App) -> (usize, usize) {
    (query::docs(a).read_scroll(), query::docs(a).read_cursor().0)
}

/// The place of the read cursor as the user sees it: its row on the screen and the text of its
/// row. An open at a place renders only the screen there, so the rows above it can be more or
/// fewer than the rows of the whole render (DOC-9).
fn seen(a: &App) -> (usize, String) {
    let (scroll, row) = place(a);
    (
        row - scroll,
        common::shown(a, read_place::Pass::Front).text[row].clone(),
    )
}

/// Down in read mode `n` times, with a frame before and after, as the user does.
fn scroll_down(a: &mut App, n: usize) {
    a.focus_on(Focus::Note);
    screen(a);
    for _ in 0..n {
        key(a, KeyCode::Down);
    }
    screen(a);
    a.tick();
}

// FILES-54
#[tokio::test]
async fn a_session_goes_back_to_the_place_in_its_last_document() {
    let root = two_worktrees("last-place");
    long_doc(&root);
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    open_in(&mut a, &root, ".worktrees/1/long.md");
    scroll_down(&mut a, 80);
    assert!(place(&a).0 > 0, "the view scrolled: {:?}", place(&a));
    let left = seen(&a);
    a.switch_session(2);
    a.settle();
    open_in(&mut a, &root, "b.md");
    assert_eq!(place(&a), (0, 0), "another document starts at the top");
    a.switch_session(1);
    a.settle();
    screen(&mut a);
    assert_eq!(seen(&a), left, "back where the user left it");
    // TABS-11, TABS-25: the user leaves session 1 in write mode, and finds it in write mode.
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(docs_mode(query::docs(&a)), Mode::Write);
    a.switch_session(2);
    a.settle();
    assert_eq!(
        docs_mode(query::docs(&a)),
        Mode::Read,
        "session 2 reads b.md"
    );
    a.switch_session(1);
    a.settle();
    assert_eq!(
        docs_mode(query::docs(&a)),
        Mode::Write,
        "back in write mode"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-54, DOC-9 (D22-5): the last document of a session opens again at the place where the user
// left it far down, and its open renders the blocks of the screen there, not the ones of the top
// too.
#[tokio::test]
async fn a_session_document_opens_again_with_only_its_place_rendered() {
    let root = two_worktrees("last-place-renders");
    let body: String = (1..=2000).map(|i| format!("line {i}\n\n")).collect();
    write(
        root.join(".worktrees/1/long.md"),
        &format!("# long\n\n{body}"),
    );
    let mut a = app(&root);
    a.switch_session(1);
    a.settle();
    open_in(&mut a, &root, ".worktrees/1/long.md");
    a.focus_on(Focus::Note);
    screen(&mut a);
    key(&mut a, KeyCode::Char('G'));
    screen(&mut a);
    a.tick();
    let left = seen(&a);
    a.switch_session(2);
    a.settle();
    open_in(&mut a, &root, "b.md");
    a.switch_session(1);
    a.settle();
    let shown = screen(&mut a);
    assert_eq!(seen(&a), left, "back where the user left it: {shown}");
    let made = query::docs(&a).renders();
    assert!(
        made <= 36,
        "the blocks of the screen at the place and its margin: {made}"
    );
    let _ = fs::remove_dir_all(&root);
}

// TABS-13, FILES-55
#[tokio::test]
async fn zendo_starts_on_the_last_document_of_the_active_session() {
    let root = two_worktrees("last-start");
    long_doc(&root);
    let mut a = app(&root);
    a.switch_session(2);
    a.settle();
    open_in(&mut a, &root, "c.md");
    a.switch_session(1);
    a.settle();
    open_in(&mut a, &root, ".worktrees/1/long.md");
    scroll_down(&mut a, 80);
    let left = seen(&a);
    a.quit();
    assert!(a.settle_quit());
    drop(a);
    let mut a = app(&root);
    assert_eq!(current(&a, &root), ".worktrees/1/long.md");
    a.focus_on(Focus::Note);
    screen(&mut a);
    assert_eq!(seen(&a), left);
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-23, FILES-81: agent session 0 has the changed view of the main checkout against
// `origin/main`: commits that origin does not have, and changes that are not committed.
#[test]
fn session_0_shows_the_changes_against_origin_main() {
    let root = repo("session-0-changed");
    let start = git(&root, &["rev-parse", "HEAD"]);
    git(
        &root,
        &["update-ref", "refs/remotes/origin/main", start.trim()],
    );
    write(root.join("b.md"), "# b\n\ncommitted\n");
    git(&root, &["commit", "-q", "-am", "local"]);
    write(root.join("c.md"), "# c\n\nnot committed\n");
    common::saved(&root, |s| s.session = 0);
    let mut a = app(&root);
    a.toggle_tree();
    a.tree(docs::Msg::tree_show_view(View::WorktreeChanged));
    settle(&mut a);
    let rows: Vec<String> = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .map(|r| r.rel.display().to_string())
        .collect();
    assert_eq!(rows, vec!["b.md", "c.md"], "{rows:?}");
    let _ = fs::remove_dir_all(&root);
}

// FILES-82: agent session 0 shows `W` in the strip, but the worktree view cannot be chosen: a click
// and `v` pass it.
#[test]
fn session_0_cannot_choose_the_worktree_view() {
    let root = repo("session-0-no-w");
    common::saved(&root, |s| s.session = 0);
    let mut a = app(&root);
    a.toggle_tree();
    let screen = draw(&mut a, 120, 30);
    assert!(
        screen.iter().any(|l| l.starts_with('W')),
        "W shows: {}",
        screen.join("\n")
    );
    assert!(
        !a.screen()
            .view_buttons()
            .iter()
            .any(|(_, v)| *v == View::Worktree),
        "W takes no click"
    );
    a.tree(docs::Msg::tree_show_view(View::Text));
    a.focus_on(Focus::Tree);
    key(&mut a, KeyCode::Char('v'));
    assert_eq!(
        query::docs(&a).tree_view().view,
        View::WorktreeChanged,
        "v passes W"
    );
    let _ = fs::remove_dir_all(&root);
}
