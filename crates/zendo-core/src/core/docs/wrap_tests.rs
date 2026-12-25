//! The news and the commands of the children of the docs group, wrapped by the group (COMP-5).
use std::path::PathBuf;

use crate::core::docs::navigation::{find, library, tree};
use crate::core::docs::storage::{conflicts, writes};
use crate::core::docs::{Cmd, News};
use crate::core::shared::writes_io;
use crate::core::shared::{Latest, Ticket};
use crate::core::shared::{editor_io as editor, large_read as large};
use crate::core::shared::{tabs_io as tabs, work_io as work};
use crate::text::shared::Shared;

fn ticket() -> Ticket {
    Latest::new(()).start().0
}

fn path() -> PathBuf {
    PathBuf::from("a.md")
}

// COMP-5: the news of each child that the group wraps becomes the news of the group for that
// child.
#[test]
fn the_news_of_each_child_becomes_the_news_of_the_group() {
    let saved = large::News::Saved {
        doc: 1,
        ticket: ticket(),
        path: path(),
        answer: Err("full".to_string()),
    };
    let whose = tabs::News::Whose {
        session: 0,
        ticket: ticket(),
        files: Default::default(),
        facts: Vec::new(),
        rules: Vec::new(),
    };
    let structure = tree::News::Structure(Box::default());
    let failed = library::News::LoadFailed {
        ticket: ticket(),
        error: "gone".to_string(),
    };
    assert!(matches!(
        News::from(editor::News::Spare("room".to_string())),
        News::Editor(editor::News::Spare(_))
    ));
    assert!(matches!(
        News::from(saved),
        News::Large(large::News::Saved { doc: 1, .. })
    ));
    assert!(matches!(
        News::from(whose),
        News::Tabs(tabs::News::Whose { session: 0, .. })
    ));
    assert!(matches!(
        News::from(writes::News::Ended {
            path: path(),
            done: 2
        }),
        News::Writes(writes::News::Ended { done: 2, .. })
    ));
    assert!(matches!(
        News::from(work::News::DiffFailed(3)),
        News::Work(work::News::DiffFailed(3))
    ));
    assert!(matches!(
        News::from(find::News::Titles(Vec::new())),
        News::Find(find::News::Titles(_))
    ));
    assert!(matches!(
        News::from(structure),
        News::Tree(tree::News::Structure(_))
    ));
    assert!(matches!(
        News::from(failed),
        News::Library(library::News::LoadFailed { .. })
    ));
    assert!(matches!(
        News::from(conflicts::News::Explained {
            ticket: 4,
            answer: Ok(String::new())
        }),
        News::Conflicts(conflicts::News::Explained { ticket: 4, .. })
    ));
}

// COMP-5: the command of each child that the group wraps becomes the command of the group for
// that child.
#[test]
fn the_command_of_each_child_becomes_the_command_of_the_group() {
    let read = work::Cmd::Read {
        rel: "a.md".to_string(),
        ticket: ticket(),
        root: path(),
        rev: None,
    };
    let folders = library::Cmd::ListFolders {
        root: path(),
        parent: String::new(),
    };
    assert!(matches!(
        Cmd::from(conflicts::Cmd::Look { path: path() }),
        Cmd::Conflicts(conflicts::Cmd::Look { .. })
    ));
    let write = writes_io::Cmd::Write {
        path: path(),
        body: Shared::new("text".to_string()),
        base: None,
        queued: false,
        new: true,
    };
    assert!(matches!(
        Cmd::from(write),
        Cmd::Writes(writes_io::Cmd::Write { new: true, .. })
    ));
    assert!(matches!(Cmd::from(read), Cmd::Work(work::Cmd::Read { .. })));
    assert!(matches!(
        Cmd::from(editor::Cmd::Spare { bytes: 4 }),
        Cmd::Editor(editor::Cmd::Spare { bytes: 4 })
    ));
    assert!(matches!(
        Cmd::from(find::Cmd::Titles { paths: Vec::new() }),
        Cmd::Find(find::Cmd::Titles { .. })
    ));
    assert!(matches!(
        Cmd::from(tree::Cmd::LoadStructure { root: path() }),
        Cmd::Tree(tree::Cmd::LoadStructure { .. })
    ));
    assert!(matches!(
        Cmd::from(folders),
        Cmd::Library(library::Cmd::ListFolders { .. })
    ));
}
