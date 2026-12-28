//! The disk for the undo list of the file tree, as facts that the library words (FILES-138).
use super::{fits, id_of};
use crate::core::shared::{TreeEntry, Undo, UndoFact};
use std::fs;
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

fn folder(name: &str) -> PathBuf {
    let root = test_folder::temp(name);
    fs::create_dir_all(root.join("docs")).unwrap();
    root
}

fn entry(undo: Undo, item: &Path) -> TreeEntry {
    TreeEntry {
        id: id_of(item),
        undo,
        dropped: false,
    }
}

// FILES-138: the undo of a delete: a taken place, a file at its place with the identity of the
// entry, an item that changed in the trash (also only its text, same inode), and an item that the
// trash does not hold any more.
#[test]
fn the_undo_of_a_delete_fits_only_the_disk_of_its_entry() {
    let root = folder("undo-fits-delete");
    let (path, trashed) = (root.join("docs/a.md"), root.join("t/docs/a.md"));
    fs::create_dir_all(trashed.parent().unwrap()).unwrap();
    fs::write(&trashed, "# A\n").unwrap();
    let delete = Undo::Deleted {
        path: path.clone(),
        trashed: trashed.clone(),
    };
    let e = entry(delete, &trashed);
    assert_eq!(fits(&e), UndoFact::Fits);
    fs::write(&path, "# new\n").unwrap();
    assert_eq!(fits(&e), UndoFact::Taken);
    fs::remove_file(&path).unwrap();
    fs::rename(&trashed, &path).unwrap();
    assert_eq!(fits(&e), UndoFact::Back);
    fs::rename(&path, &trashed).unwrap();
    fs::write(&trashed, "# other text\n").unwrap();
    assert_eq!(
        fits(&e),
        UndoFact::Changed,
        "size and time count in the trash"
    );
    fs::remove_file(&trashed).unwrap();
    assert_eq!(fits(&e), UndoFact::NotThere);
}

// FILES-138: a renamed, moved or new file goes back while it is the same file on the disk, also
// with another text; another file at its place, or none, does not; a move into a taken place
// keeps the action; a new folder that holds a file is full.
#[test]
fn a_moved_or_new_item_counts_by_its_identity() {
    let root = folder("undo-fits-moved");
    let (old, new) = (root.join("docs/a.md"), root.join("b.md"));
    fs::write(&new, "# A\n").unwrap();
    let moved = Undo::Moved {
        old: old.clone(),
        target: new.clone(),
        renamed: false,
    };
    let e = entry(moved, &new);
    fs::write(&new, "# A, edited after the move\n").unwrap();
    assert_eq!(fits(&e), UndoFact::Fits, "the same file with another text");
    fs::write(&old, "x").unwrap();
    assert_eq!(fits(&e), UndoFact::Taken);
    fs::remove_file(&old).unwrap();
    fs::remove_file(&new).unwrap();
    fs::write(&new, "# another file\n").unwrap();
    let other = root.join("other.md");
    fs::write(&other, "o").unwrap();
    let made = Undo::Made {
        path: new.clone(),
        body: String::new(),
    };
    assert_eq!(fits(&entry(made, &other)), UndoFact::Changed);
    fs::remove_file(&new).unwrap();
    assert_eq!(fits(&e), UndoFact::NotThere);
    let dir = root.join("new");
    fs::create_dir_all(&dir).unwrap();
    let e = entry(Undo::MadeFolder { path: dir.clone() }, &dir);
    assert_eq!(fits(&e), UndoFact::Fits);
    fs::write(dir.join("c.md"), "c").unwrap();
    assert_eq!(fits(&e), UndoFact::Full);
}
