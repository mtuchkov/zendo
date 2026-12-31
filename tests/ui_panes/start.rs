//! The start of zendo: the saved state, the documents and the facts of the disk come as messages,
//! in an order that the start does not choose (CORE-7).

use crate::common;
use zendo::core::app::query;

use common::{app, draw, repo};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

const A: &str = "docs/notes/2026-11-20-a.md";
const B: &str = "docs/notes/2026-11-19-b.md";

/// The file at `path` changed an hour ago: a note written now is newer, also where the clock of
/// the file system is coarse.
fn older(path: &Path) {
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    fs::File::options()
        .append(true)
        .open(path)
        .unwrap()
        .set_modified(hour_ago)
        .unwrap();
}

// FILES-55, TABS-26: the file of the active tab is gone at the start: the tab stays and says that
// its file is not there, in place of the newest note.
#[tokio::test]
async fn the_start_keeps_the_tab_of_a_last_document_that_is_gone() {
    let root = repo("start-last-gone", &[(B, "# B\n\nolder\n")]);
    older(&root.join(B));
    fs::write(root.join(A), "# A\n\nnewest\n").unwrap();
    let mut a = app(&root);
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(A)),
        "the newest note at the first start"
    );
    a.open_file(root.join(B));
    a.tick();
    draw(&mut a, 120, 30);
    a.tick();
    a.quit();
    assert!(a.settle_quit());
    assert!(
        query::state(&a)
            .session_tabs
            .values()
            .any(|tabs| tabs.docs.iter().any(|doc| doc.path == B)),
        "the session keeps its tab"
    );
    drop(a);
    fs::remove_file(root.join(B)).unwrap();
    let mut a = app(&root);
    for _ in 0..3 {
        a.look();
        a.tick();
    }
    let screen = draw(&mut a, 120, 30).join("\n");
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(B)),
        "the tab of the gone file is open\n{screen}"
    );
    assert!(
        screen.contains("This file is not there.") && !screen.contains("newest"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-55, TABS-19: the active session has a worktree, and the document of its tab, which an
// older zendo kept as its last document, is not in the worktree: the tab stays and shows the note
// of FILES-40, in each order of the answers.
#[tokio::test]
async fn the_start_in_a_worktree_session_keeps_the_tab_of_a_document_that_is_not_there() {
    let wt_a = format!(".worktrees/1/{A}");
    let root = repo(
        "start-worktree-gone",
        &[
            (B, "# B\n\nolder\n"),
            (".worktrees/1/.git", "gitdir: ../../.git\n"),
            (&wt_a, "# A\n\nnewest of the worktree\n"),
        ],
    );
    older(&root.join(B));
    fs::write(root.join(A), "# A\n\nnewest\n").unwrap();
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo/db.json"), format!(r#"{{"session": 1, "session_docs": {{"1": {{"path": "{B}", "scroll": 0, "row": 0, "col": 0}}}}}}"#)).unwrap();
    let mut a = app(&root);
    for _ in 0..3 {
        a.look();
        a.tick();
    }
    let screen = draw(&mut a, 120, 30).join("\n");
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(format!(".worktrees/1/{B}"))),
        "the document of the tab in the worktree"
    );
    assert!(
        screen.contains("does not exist in this session"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}
