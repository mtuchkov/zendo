//! The undo of the file actions of the tree in the library alone (COMP-4): the question that waits
//! for the trash, the history of the workspace, the question of an undo and its operation.
use crate::core::docs::fake_disk;
use crate::core::docs::navigation::library::{FilePrompt, Library, Msg, Out};
use crate::core::shared::library_io::Cmd;
use crate::core::shared::{
    At, FileOp, Keep, Refusal, Trashed, TreeChange, TreeEntry, Undo, UndoFact,
};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers, Keymap, QuestionAct};
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

/// A library of the repository `/zendo-undo-<name>` with no documents.
fn library(name: &str) -> (PathBuf, Library) {
    let root = PathBuf::from(format!("/zendo-undo-{name}"));
    fake_disk::remove_dir_all(&root);
    fake_disk::create_dir_all(root.join("docs")).unwrap();
    let f = Library::blank(root.clone(), root.join("docs"), now());
    (root, f)
}

fn now() -> At {
    At {
        instant: testing::now(),
        local: testing::clock().1,
    }
}

/// The key `c` on the open question.
fn key(f: &mut Library, root: &Path, c: char) -> Vec<Out> {
    let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
    let act = Keymap::defaults().get::<QuestionAct>(&key);
    let msg = Msg::Prompt {
        key,
        act,
        root: root.to_path_buf(),
    };
    f.update(msg, now())
}

/// The runtime did `op`, with the text `body` of a new file.
fn done(f: &mut Library, op: FileOp, body: Option<&str>) -> Vec<Out> {
    let result = Ok(body.map(str::to_string));
    f.update(Msg::Done { op, result }, now())
}

/// The delete of `docs/a.md` that the user asks for, with what the runtime finds of the trash.
fn asked_delete(f: &mut Library, root: &Path, keep: Keep) -> Vec<Out> {
    let act = Msg::FileAct {
        rel: Some("docs/a.md".into()),
        what: 'd',
        works: false,
        at: String::new(),
    };
    let check = Cmd::CheckKeep {
        root: root.to_path_buf(),
        path: root.join("docs/a.md"),
    };
    assert_eq!(f.update(act, now()), [Out::Do(check)]);
    let asks = |keep| FilePrompt::Delete {
        rel: "docs/a.md".into(),
        keep,
    };
    assert_eq!(f.prompt(), Some(&asks(None)));
    let path = root.join("docs/a.md");
    assert!(f.update(Msg::KeepChecked { path, keep }, now()).is_empty());
    assert_eq!(f.prompt(), Some(&asks(Some(keep))));
    key(f, root, 'y')
}

// COMP-4, FILES-137, FILES-139: the delete of a file that the trash keeps goes into a new folder
// of `.zendo/trash`, whose name ends with the depth of the path, with the file at its path; a file
// that the trash cannot keep is deleted for good.
#[test]
fn a_delete_goes_into_the_trash_after_the_keep_check() {
    let (root, mut f) = library("keep");
    let out = asked_delete(&mut f, &root, Keep::Trash);
    let [
        Out::File(FileOp::Delete {
            path,
            trash: Some(to),
        }),
    ] = out.as_slice()
    else {
        panic!("a delete into the trash: {out:?}");
    };
    assert_eq!(path, &root.join("docs/a.md"));
    assert_eq!(to.slot.parent(), Some(root.join(".zendo/trash").as_path()));
    let name = to.slot.file_name().unwrap().to_string_lossy();
    assert!(name.ends_with("-1-2"), "{name}");
    assert_eq!(to.item, to.slot.join("docs/a.md"));
    let out = asked_delete(&mut f, &root, Keep::Outside);
    let path = root.join("docs/a.md");
    assert_eq!(out, [Out::File(FileOp::Delete { path, trash: None })]);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-139: a `y` before the runtime found whether the trash keeps the file goes on when
// the trash keeps it; else the question shows why and waits for a new `y`.
#[test]
fn an_early_yes_counts_only_for_an_item_that_the_trash_keeps() {
    let (root, mut f) = library("early");
    let path = root.join("docs/a.md");
    let ask = |f: &mut Library| {
        let act = Msg::FileAct {
            rel: Some("docs/a.md".into()),
            what: 'd',
            works: false,
            at: String::new(),
        };
        f.update(act, now());
        assert!(key(f, &root, 'y').is_empty(), "the yes waits");
    };
    let found = |keep| Msg::KeepChecked {
        path: path.clone(),
        keep,
    };
    ask(&mut f);
    let out = f.update(found(Keep::Trash), now());
    assert!(
        matches!(
            out.as_slice(),
            [Out::File(FileOp::Delete { trash: Some(_), .. })]
        ),
        "{out:?}"
    );
    ask(&mut f);
    assert!(f.update(found(Keep::Outside), now()).is_empty());
    let asks = FilePrompt::Delete {
        rel: "docs/a.md".into(),
        keep: Some(Keep::Outside),
    };
    assert_eq!(f.prompt(), Some(&asks), "the question shows why");
    fake_disk::remove_dir_all(&root);
}

/// The entry of the list for `undo`, as the history of the documents gives it.
fn entry(undo: Undo) -> TreeEntry {
    TreeEntry {
        undo,
        id: None,
        dropped: false,
    }
}

/// `tree.undo` with `newest`, then `y` on its question: the check of the disk that the library
/// asks for.
fn undo_yes(f: &mut Library, root: &Path, newest: TreeEntry) -> Vec<Out> {
    let undo = newest.undo.clone();
    assert!(
        f.update(
            Msg::Undo {
                newest: Some(newest.clone())
            },
            now()
        )
        .is_empty()
    );
    assert_eq!(f.prompt(), Some(&FilePrompt::Undo(undo)));
    let out = key(f, root, 'y');
    assert_eq!(out, [Out::Do(Cmd::CheckUndo { entry: newest })]);
    out
}

// COMP-4, FILES-136: a delete into the trash, a rename, a move and a new file or folder go into the
// undo list with the identity of their item, which the runtime reads first; a delete into the
// trash also asks for the cleaning of the trash; a delete for good goes into no list.
#[test]
fn each_action_goes_into_the_list_with_its_identity() {
    let (root, mut f) = library("list");
    let to = Trashed {
        slot: root.join(".zendo/trash/9-1-2"),
        item: root.join(".zendo/trash/9-1-2/docs/a.md"),
    };
    let path = root.join("docs/a.md");
    let delete = FileOp::Delete {
        path: path.clone(),
        trash: Some(to.clone()),
    };
    let deleted = Undo::Deleted {
        path: path.clone(),
        trashed: to.item.clone(),
    };
    let out = done(&mut f, delete, None);
    let identify = Out::Do(Cmd::Identify {
        undo: deleted.clone(),
        ws: 0,
    });
    let clean = Out::Do(Cmd::CleanTrash {
        trash: root.join(".zendo/trash"),
    });
    assert_eq!(out[1..], [identify, clean]);
    let came = Msg::Identified {
        undo: deleted.clone(),
        id: None,
        ws: 0,
    };
    let did = Out::Tree(TreeChange::Did {
        ws: 0,
        entry: entry(deleted),
    });
    assert_eq!(f.update(came, now()), [did]);
    let forgood = FileOp::Delete { path, trash: None };
    assert_eq!(done(&mut f, forgood, None).len(), 1, "only the delete");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-135, FILES-136: `tree.undo` asks about the newest action of the list; the runtime
// checks the disk after `y`; a fitting disk gives the restore, whose answer takes the action out
// of the list; an empty list says so.
#[test]
fn an_undo_restores_the_newest_delete() {
    let (root, mut f) = library("restore");
    let none = f.update(Msg::Undo { newest: None }, now());
    assert_eq!(none, [Out::Flash("nothing to undo".into())]);
    let path = root.join("docs/a.md");
    let trashed = root.join(".zendo/trash/9-1-2/docs/a.md");
    let newest = entry(Undo::Deleted {
        path: path.clone(),
        trashed: trashed.clone(),
    });
    undo_yes(&mut f, &root, newest.clone());
    let restore = FileOp::Restore {
        trashed,
        path: path.clone(),
    };
    let fits = Msg::UndoChecked {
        entry: newest.clone(),
        fact: UndoFact::Fits,
    };
    assert_eq!(f.update(fits, now()), [Out::File(restore.clone())]);
    let gone = Out::Tree(TreeChange::Remove(newest));
    assert_eq!(done(&mut f, restore, None), [Out::Restored(path), gone]);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-138: the disk does not fit the action: the undo says why; a taken place keeps the
// action in the list, each other cause takes it out. A refused operation of an undo keeps the
// action only for a taken place.
#[test]
fn a_lasting_cause_takes_the_action_out() {
    let (root, mut f) = library("lasting");
    let made = entry(Undo::MadeFolder {
        path: root.join("new"),
    });
    undo_yes(&mut f, &root, made.clone());
    let taken = Msg::UndoChecked {
        entry: made.clone(),
        fact: UndoFact::Taken,
    };
    assert_eq!(
        f.update(taken, now()),
        [Out::Flash("undo failed: new/ is there".into())]
    );
    undo_yes(&mut f, &root, made.clone());
    let full = Msg::UndoChecked {
        entry: made.clone(),
        fact: UndoFact::Full,
    };
    let out = f.update(full, now());
    assert_eq!(out[1..], [Out::Tree(TreeChange::Remove(made.clone()))]);
    undo_yes(&mut f, &root, made.clone());
    let fits = Msg::UndoChecked {
        entry: made.clone(),
        fact: UndoFact::Fits,
    };
    let op = FileOp::UnmakeFolder {
        path: root.join("new"),
    };
    assert_eq!(f.update(fits, now()), [Out::File(op.clone())]);
    let refused = Msg::Done {
        op,
        result: Err(Refusal::Failed("the folder new/ holds files now".into())),
    };
    let out = f.update(refused, now());
    assert!(
        out.contains(&Out::Tree(TreeChange::Remove(made))),
        "{out:?}"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-144, FILES-138: a delete whose item the trash dropped says so at `tree.undo`, with
// no question, and leaves the list; the cleaning tells the list the folders that it dropped.
#[test]
fn a_dropped_delete_says_so_and_goes() {
    let (root, mut f) = library("dropped");
    let slot = root.join(".zendo/trash/9-1-2");
    let cleaned = f.update(Msg::TrashCleaned(Ok(vec![slot.clone()])), now());
    assert_eq!(cleaned, [Out::Tree(TreeChange::Dropped(vec![slot]))]);
    let mut dropped = entry(Undo::Deleted {
        path: root.join("docs/a.md"),
        trashed: root.join(".zendo/trash/9-1-2/docs/a.md"),
    });
    dropped.dropped = true;
    let out = f.update(
        Msg::Undo {
            newest: Some(dropped.clone()),
        },
        now(),
    );
    let said = "the trash dropped a.md to stay under 1 GB: this delete cannot be undone";
    assert_eq!(
        out,
        [
            Out::Flash(said.into()),
            Out::Tree(TreeChange::Remove(dropped))
        ]
    );
    assert_eq!(f.prompt(), None);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-135: the operations of the undo of a rename, a move and a new file.
#[test]
fn a_rename_a_move_and_a_new_file_go_back() {
    let (root, mut f) = library("back");
    let (old, new) = (root.join("docs/a.md"), root.join("docs/b.md"));
    let mut op_of = |undo: Undo| {
        let e = entry(undo);
        undo_yes(&mut f, &root, e.clone());
        let out = f.update(
            Msg::UndoChecked {
                entry: e,
                fact: UndoFact::Fits,
            },
            now(),
        );
        let [Out::File(op)] = out.as_slice() else {
            panic!("{out:?}");
        };
        op.clone()
    };
    let renamed = Undo::Moved {
        old: old.clone(),
        target: new.clone(),
        renamed: true,
    };
    let back = FileOp::Move {
        old: new.clone(),
        target: old.clone(),
        done: Some("renamed back"),
    };
    assert_eq!(op_of(renamed), back);
    let made = Undo::Made {
        path: new.clone(),
        body: "# B\n".into(),
    };
    let unmake = FileOp::Unmake {
        path: new,
        body: "# B\n".into(),
    };
    assert_eq!(op_of(made), unmake);
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-136: a tree action goes into the list of the workspace where the user asked for
// it, also when its answer and the identity of its item come after a switch to another workspace.
#[test]
fn an_action_answered_after_a_switch_stays_with_its_workspace() {
    let (root, mut f) = library("switch");
    f.update(Msg::Session(1), now());
    let act = Msg::NewFile {
        folder: true,
        works: false,
        at: String::new(),
    };
    f.update(act, now());
    for c in "new".chars() {
        let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        f.update(Msg::FieldKey { act: None, key }, now());
    }
    let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let act = Keymap::defaults().get::<QuestionAct>(&key);
    let enter = Msg::Prompt {
        key,
        act,
        root: root.clone(),
    };
    let out = f.update(enter, now());
    let [Out::File(made)] = out.as_slice() else {
        panic!("the new folder: {out:?}");
    };
    f.update(Msg::Session(2), now());
    let out = done(&mut f, made.clone(), None);
    let ws = out.iter().find_map(|o| match o {
        Out::Do(Cmd::Identify { ws, .. }) => Some(*ws),
        _ => None,
    });
    assert_eq!(ws, Some(1), "{out:?}");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-138: the words of each fact of the disk, and whether the action stays: only while
// its place is taken.
#[test]
fn each_fact_of_the_disk_has_its_words() {
    use super::refusal_words;
    let p = PathBuf::from;
    let deleted = Undo::Deleted {
        path: p("/r/docs/a.md"),
        trashed: p("/r/.zendo/trash/1-1-2/docs/a.md"),
    };
    let moved = Undo::Moved {
        old: p("/r/docs/a.md"),
        target: p("/r/b.md"),
        renamed: false,
    };
    let folder = Undo::MadeFolder { path: p("/r/new") };
    let said = |undo: &Undo, fact| refusal_words(undo, fact);
    let gone = |why: &str| Some((why.to_string(), false));
    assert_eq!(said(&deleted, UndoFact::Fits), None);
    assert_eq!(
        said(&deleted, UndoFact::Taken),
        Some(("a.md is there".into(), true))
    );
    assert_eq!(
        said(&moved, UndoFact::Taken),
        Some(("a.md is there".into(), true))
    );
    assert_eq!(said(&deleted, UndoFact::Back), gone("a.md is back already"));
    let not_held = "the trash does not hold a.md any more";
    assert_eq!(said(&deleted, UndoFact::NotThere), gone(not_held));
    assert_eq!(
        said(&deleted, UndoFact::Changed),
        gone("a.md changed in the trash")
    );
    assert_eq!(said(&moved, UndoFact::NotThere), gone("b.md is not there"));
    assert_eq!(
        said(&moved, UndoFact::Changed),
        gone("b.md changed since the move")
    );
    let full = "the folder new/ holds files now";
    assert_eq!(said(&folder, UndoFact::Full), gone(full));
    assert_eq!(
        said(&folder, UndoFact::Changed),
        gone("new/ changed since it was made")
    );
}

// COMP-4, TICKET-1, FILES-138: only the check that the library waits for counts: a second answer
// for the same action, or an answer with no question, changes nothing.
#[test]
fn only_the_check_that_waits_counts() {
    let (root, mut f) = library("checking");
    let made = entry(Undo::MadeFolder {
        path: root.join("new"),
    });
    let fits = || Msg::UndoChecked {
        entry: made.clone(),
        fact: UndoFact::Fits,
    };
    assert!(f.update(fits(), now()).is_empty(), "no check waits");
    undo_yes(&mut f, &root, made.clone());
    assert_eq!(f.update(fits(), now()).len(), 1, "the operation");
    assert!(f.update(fits(), now()).is_empty(), "a second answer");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-136: each answer takes its ask out, also a refusal, and the newest ask counts: an
// action asked again after a refusal goes into the list of the workspace of the second ask.
#[test]
fn each_answer_takes_its_ask() {
    let (root, mut f) = library("asks");
    let op = FileOp::MakeFolder {
        path: root.join("new"),
    };
    f.update(Msg::Session(1), now());
    f.asked_in_workspace(&[Out::File(op.clone())]);
    let refused = Msg::Done {
        op: op.clone(),
        result: Err(Refusal::Exists),
    };
    f.update(refused, now());
    f.update(Msg::Session(2), now());
    f.asked_in_workspace(&[Out::File(op.clone())]);
    f.update(Msg::Session(3), now());
    let out = done(&mut f, op, None);
    let ws = out.iter().find_map(|o| match o {
        Out::Do(Cmd::Identify { ws, .. }) => Some(*ws),
        _ => None,
    });
    assert_eq!(ws, Some(2), "{out:?}");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-136: a refusal takes its ask out: a later answer of the same operation with no
// new ask goes to the workspace of now, not to the one of the refused ask.
#[test]
fn a_refusal_takes_its_ask() {
    let (root, mut f) = library("refused-ask");
    let op = FileOp::MakeFolder {
        path: root.join("new"),
    };
    f.update(Msg::Session(1), now());
    f.asked_in_workspace(&[Out::File(op.clone())]);
    let refused = Msg::Done {
        op: op.clone(),
        result: Err(Refusal::Exists),
    };
    f.update(refused, now());
    f.update(Msg::Session(3), now());
    let out = done(&mut f, op, None);
    let ws = out.iter().find_map(|o| match o {
        Out::Do(Cmd::Identify { ws, .. }) => Some(*ws),
        _ => None,
    });
    assert_eq!(ws, Some(3), "{out:?}");
    fake_disk::remove_dir_all(&root);
}
