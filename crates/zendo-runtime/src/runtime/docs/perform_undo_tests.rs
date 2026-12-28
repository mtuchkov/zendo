//! The disk for the undo list of the file tree (FILES-138).
use super::{fits, id_of};
use crate::core::shared::{TreeEntry, Undo};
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

// FILES-138: the undo of a delete: a taken place keeps the action; a file at its place with the
// identity of the entry is back already; an item that the trash does not hold any more, or that
// changed in it, cannot be undone.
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
    assert_eq!(fits(&e), Ok(()));
    fs::write(&path, "# new\n").unwrap();
    assert_eq!(fits(&e), Err(("a.md is there".into(), true)));
    fs::remove_file(&path).unwrap();
    fs::rename(&trashed, &path).unwrap();
    assert_eq!(fits(&e), Err(("a.md is back already".into(), false)));
    fs::rename(&path, &trashed).unwrap();
    fs::write(&trashed, "# other text\n").unwrap();
    assert_eq!(fits(&e), Err(("a.md changed in the trash".into(), false)));
    fs::remove_file(&trashed).unwrap();
    let why = "the trash does not hold a.md any more";
    assert_eq!(fits(&e), Err((why.into(), false)));
}

// FILES-138: a moved file that changed or went, a new file that changed, and a new folder that
// holds a file cannot be undone; a move into a taken place keeps the action.
#[test]
fn a_changed_item_cannot_be_undone() {
    let root = folder("undo-fits-changed");
    let (old, new) = (root.join("docs/a.md"), root.join("b.md"));
    fs::write(&new, "# A\n").unwrap();
    let moved = Undo::Moved {
        old: old.clone(),
        target: new.clone(),
        renamed: false,
    };
    let e = entry(moved, &new);
    fs::write(&old, "x").unwrap();
    assert_eq!(fits(&e), Err(("a.md is there".into(), true)));
    fs::remove_file(&old).unwrap();
    fs::write(&new, "# A changed\n").unwrap();
    assert_eq!(fits(&e), Err(("b.md changed since the move".into(), false)));
    let made = Undo::Made {
        path: new.clone(),
        body: String::new(),
    };
    let other = root.join("other.md");
    fs::write(&other, "o").unwrap();
    let e = entry(made, &other);
    assert_eq!(
        fits(&e),
        Err(("b.md changed since it was made".into(), false))
    );
    let dir = root.join("new");
    fs::create_dir_all(&dir).unwrap();
    let e = entry(Undo::MadeFolder { path: dir.clone() }, &dir);
    assert_eq!(fits(&e), Ok(()));
    fs::write(dir.join("c.md"), "c").unwrap();
    assert_eq!(
        fits(&e),
        Err(("the folder new/ holds files now".into(), false))
    );
}
