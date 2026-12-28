//! The words of the questions of a delete and of an undo (FILES-127, FILES-133, FILES-135,
//! FILES-139 to FILES-142).
use super::{ask, keys, prompt_keys, words};

use crate::core::shared::file_prompt::FilePrompt;
use crate::core::shared::{FolderCount, Keep, Undo};
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo_test_support::testing;

// FILES-127: the second question names the folder, its files and folders, and the files that
// the tree does not show; while the runtime counts, it says so.
#[test]
fn the_second_question_names_the_count() {
    let count = |files, folders, hidden| FolderCount {
        files,
        folders,
        hidden,
        print: 0,
    };
    assert_eq!(
        ask("zendo", Some(&count(12, 3, 4)), false),
        (
            "DELETE ALL",
            "zendo/ holds 12 files and 3 folders, 4 not shown in the tree: delete all? ".into()
        )
    );
    assert_eq!(
        ask("zendo", Some(&count(1, 0, 0)), false).1,
        "zendo/ holds 1 file: delete all? "
    );
    assert_eq!(
        ask("zendo", Some(&count(0, 1, 0)), false).1,
        "zendo/ holds 0 files and 1 folder: delete all? "
    );
    assert_eq!(
        ask("zendo", None, false),
        ("DELETE", "counting what zendo/ holds… ".into())
    );
}

// FILES-130: when the folder changed since the question, the question says it while it counts the
// folder again and with the new count, in place of a flash that the question hides.
#[test]
fn the_question_says_that_the_folder_changed() {
    let count = FolderCount {
        files: 2,
        ..FolderCount::default()
    };
    assert_eq!(
        ask("zendo", None, true),
        (
            "DELETE",
            "zendo/ changed since the question: counting again… ".into()
        )
    );
    assert_eq!(
        ask("zendo", Some(&count), true).1,
        "zendo/ changed since the question and holds 2 files: delete all? "
    );
}

// FILES-133: the key of yes shows only when it counts; no shows at once.
#[test]
fn the_key_of_yes_shows_at_its_time() {
    let now = testing::now();
    let ready = now + Duration::from_secs(2);
    assert_eq!(keys("y", "n", Some(ready), now), "n");
    assert_eq!(keys("y", "n", None, now), "n");
    assert_eq!(keys("y", "n", Some(ready), ready), "y / n");
}

/// The words of the question `prompt` in the repository `/r`.
fn said(prompt: FilePrompt) -> String {
    let (_, words) = words(&prompt, Path::new("/r")).expect("a question with no field");
    format!(
        "{words}{}",
        prompt_keys(&prompt, ("y", "n"), testing::now())
    )
}

// FILES-139 to FILES-142: the question of a delete says why the trash cannot keep the item, before
// the user answers; the key of yes waits while the runtime looks.
#[test]
fn the_question_of_a_delete_says_why_it_cannot_be_undone() {
    let delete = |keep| FilePrompt::Delete {
        rel: "docs/a.md".into(),
        keep,
    };
    assert_eq!(said(delete(None)), "delete a.md? n");
    assert_eq!(said(delete(Some(Keep::Trash))), "delete a.md? y / n");
    assert_eq!(
        said(delete(Some(Keep::Outside))),
        "delete a.md? it is outside the folder you trusted: this delete cannot be undone. y / n"
    );
    assert_eq!(
        said(delete(Some(Keep::OtherDisk))),
        "delete a.md? it cannot be kept for undo on this disk: this delete cannot be undone. y / n"
    );
    assert_eq!(
        said(delete(Some(Keep::TooLarge))),
        "delete a.md? it is too large to keep (over 256 MB): this delete cannot be undone. y / n"
    );
    let folder = FilePrompt::DeleteFolder {
        rel: "docs".into(),
        keep: Some(Keep::Outside),
    };
    assert!(said(folder).starts_with("delete the folder docs/? it is outside"));
    let all = FilePrompt::DeleteAll {
        rel: "docs".into(),
        count: Some(FolderCount {
            files: 1,
            ..FolderCount::default()
        }),
        ready: None,
        keep: Keep::TooLarge,
        changed: false,
    };
    assert_eq!(
        said(all),
        "docs/ holds 1 file: delete all? it is too large to keep (over 256 MB): this delete \
         cannot be undone. n"
    );
}

// FILES-135: the question of an undo names what goes back.
#[test]
fn the_question_of_an_undo_names_what_goes_back() {
    let undo = |undo| said(FilePrompt::Undo(undo));
    let p = PathBuf::from;
    let deleted = Undo::Deleted {
        path: p("/r/docs/a.md"),
        trashed: p("/r/.zendo/trash/1-1-2/docs/a.md"),
    };
    assert_eq!(undo(deleted), "restore a.md? y / n");
    let moved = |renamed| Undo::Moved {
        old: p("/r/docs/a.md"),
        target: p("/r/b.md"),
        renamed,
    };
    assert_eq!(undo(moved(true)), "rename b.md back to a.md? y / n");
    assert_eq!(undo(moved(false)), "move b.md back to docs/? y / n");
    let made = Undo::Made {
        path: p("/r/n.md"),
        body: String::new(),
    };
    assert_eq!(undo(made), "remove the new n.md? y / n");
    let folder = Undo::MadeFolder { path: p("/r/new") };
    assert_eq!(undo(folder), "remove the new new/? y / n");
}

// FILES-133, FILES-139, PANES-48: the key hints of a question of a delete name the keys of the
// keymap for yes and for no, not a fixed `n`.
#[test]
fn the_keys_of_no_come_from_the_keymap() {
    let now = testing::now();
    let ready = now + Duration::from_secs(2);
    assert_eq!(keys("y", "x", Some(ready), now), "x");
    assert_eq!(keys("y", "x", Some(ready), ready), "y / x");
    let waits = FilePrompt::Delete {
        rel: "a.md".into(),
        keep: None,
    };
    assert_eq!(prompt_keys(&waits, ("y", "x"), now), "x");
    let kept = FilePrompt::Delete {
        rel: "a.md".into(),
        keep: Some(Keep::Trash),
    };
    assert_eq!(prompt_keys(&kept, ("y", "x"), now), "y / x");
}
