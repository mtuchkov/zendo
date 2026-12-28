//! The trash of zendo on the disk: whether it keeps an item, and its cleaning (FILES-136,
//! FILES-139 to FILES-142, FILES-144).
use super::{DEVICE, clean, keep, keep_on};
use crate::core::shared::{Keep, trash};
use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

/// A repository of the test `name` with `docs/a.md`, and the trust of its root.
fn repo(name: &str) -> (PathBuf, Vec<PathBuf>) {
    let root = test_folder::temp(name);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let trusted = vec![root.clone()];
    (root, trusted)
}

/// A file of `len` bytes that holds no blocks on the disk.
fn sparse(path: &Path, len: u64) {
    fs::File::create(path).unwrap().set_len(len).unwrap();
}

// FILES-137, FILES-140: the trash keeps a file of the trusted folder; a file that a link reaches
// outside it is outside, and a link itself, which goes as a link, is kept.
#[test]
fn the_trash_keeps_what_the_trust_covers() {
    let (root, trusted) = repo("trash-trust");
    assert_eq!(keep(&trusted, &root, &root.join("docs/a.md")), Keep::Trash);
    let outside = test_folder::temp("trash-trust-outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("b.md"), "# B\n").unwrap();
    symlink(&outside, root.join("out")).unwrap();
    assert_eq!(keep(&trusted, &root, &root.join("out/b.md")), Keep::Outside);
    assert_eq!(keep(&trusted, &root, &root.join("out")), Keep::Trash);
    assert_eq!(keep(&[], &root, &root.join("docs/a.md")), Keep::Outside);
}

/// The disk of each path, with `docs/far` on another disk.
fn far_disk(path: &Path, meta: &fs::Metadata) -> u64 {
    meta.dev() + u64::from(path.ends_with("docs/far"))
}

// FILES-141: an item on another disk than the trash is not kept.
#[test]
fn an_item_on_another_disk_is_not_kept() {
    let (root, trusted) = repo("trash-disk");
    fs::create_dir_all(root.join("docs/far")).unwrap();
    let far = keep_on(&trusted, &root, &root.join("docs/far"), far_disk);
    assert_eq!(far, Keep::OtherDisk);
    let near = keep_on(&trusted, &root, &root.join("docs/a.md"), DEVICE);
    assert_eq!(near, Keep::Trash);
}

// FILES-142: an item over 256 MB is too large: a file, and a folder whose files hold more in all;
// an item of exactly 256 MB is kept.
#[test]
fn an_item_over_the_limit_is_too_large() {
    let (root, trusted) = repo("trash-large");
    sparse(&root.join("docs/big.bin"), trash::ITEM + 1);
    assert_eq!(
        keep(&trusted, &root, &root.join("docs/big.bin")),
        Keep::TooLarge
    );
    sparse(&root.join("docs/fit.bin"), trash::ITEM - 4096);
    let folder = root.join("many");
    fs::create_dir_all(&folder).unwrap();
    for n in 0..3 {
        sparse(&folder.join(format!("{n}.bin")), trash::ITEM / 2);
    }
    assert_eq!(keep(&trusted, &root, &folder), Keep::TooLarge);
    assert_eq!(
        keep(&trusted, &root, &root.join("docs/fit.bin")),
        Keep::Trash
    );
}

/// An item of the trash of `root` from `secs`, the `n`th, at `rel`, of `len` bytes, in its folder.
fn trashed(root: &Path, (secs, n): (i64, u64), rel: &str, len: u64) -> PathBuf {
    let depth = Path::new(rel).components().count();
    let slot = root.join(format!(".zendo/trash/{secs}-{n}-{depth}"));
    let item = slot.join(rel);
    fs::create_dir_all(item.parent().unwrap()).unwrap();
    sparse(&item, len);
    slot
}

/// A quarter of the trash, less the folders that hold the item: four of them fit.
const FOURTH: u64 = trash::ITEM - 65_536;

// FILES-144: the cleaning removes the oldest items while the trash holds more than 1 GB, and no
// item for its age alone; it leaves a folder of another name, and gives the folders that it
// dropped.
#[test]
fn the_cleaning_keeps_1_gb_and_the_newest() {
    let (root, _) = repo("trash-clean");
    let day = 24 * 60 * 60;
    let now = 1000 * day;
    let old = trashed(&root, (now - 300 * day, 1), "docs/old.md", 10);
    let first = trashed(&root, (now - 3 * day, 1), "docs/first.md", trash::ITEM);
    let rest: Vec<PathBuf> = (2..5)
        .map(|n| trashed(&root, (now - 2 * day, n), &format!("d/{n}.md"), FOURTH))
        .collect();
    let foreign = root.join(".zendo/trash/mine/x.md");
    fs::create_dir_all(foreign.parent().unwrap()).unwrap();
    fs::write(&foreign, "x").unwrap();
    let trash = root.join(".zendo/trash");
    assert_eq!(clean(&trash).unwrap(), Vec::<PathBuf>::new(), "1 GB fits");
    let last = trashed(&root, (now, 9), "docs/last.md", FOURTH);
    assert_eq!(clean(&trash).unwrap(), [old.clone(), first.clone()]);
    assert!(!old.exists() && !first.exists(), "the oldest go");
    assert!(rest.iter().all(|slot| slot.exists()) && last.exists());
    assert!(foreign.exists(), "a folder of another name stays");
    assert!(clean(&root.join("no-trash")).unwrap().is_empty());
}

// FILES-149: after a delete into the trash, git does not see the trash: the rules of git, as the
// walk of the `ignore` crate reads them, leave out each file under `.zendo/trash`, and the
// `.gitignore` of the repository stays as it was.
#[test]
fn git_does_not_see_the_trash() {
    use crate::core::shared::{FileOp, Trashed};
    let (root, _) = repo("trash-git");
    test_folder::make_repo(&root);
    fs::write(root.join(".gitignore"), "target/\n").unwrap();
    let slot = root.join(".zendo/trash/1-1-2");
    let delete = FileOp::Delete {
        path: root.join("docs/a.md"),
        trash: Some(Trashed {
            item: slot.join("docs/a.md"),
            slot,
        }),
    };
    let locks = root.join(".zendo/locks");
    let done = super::super::perform_files::file_op_when(Ok(()), &locks, &delete);
    assert_eq!(done, Ok(None));
    let seen: Vec<PathBuf> = ignore::WalkBuilder::new(&root)
        .hidden(false)
        .require_git(false)
        .build()
        .flatten()
        .map(|entry| entry.into_path())
        .filter(|path| path.starts_with(root.join(".zendo/trash")))
        .collect();
    assert!(
        seen.iter().all(|p| p == &root.join(".zendo/trash")),
        "{seen:?}"
    );
    assert_eq!(
        fs::read_to_string(root.join(".gitignore")).unwrap(),
        "target/\n"
    );
}

// FILES-145: a delete that the question offered to keep, whose item the trash cannot keep at the
// answer, is refused, and nothing is deleted.
#[test]
fn a_delete_that_cannot_be_kept_any_more_deletes_nothing() {
    use super::refused;
    use crate::core::app::Refusal;
    use crate::core::shared::{FileOp, Trashed};
    let (root, trusted) = repo("trash-refused");
    let outside = test_folder::temp("trash-refused-outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("b.md"), "# B\n").unwrap();
    symlink(&outside, root.join("out")).unwrap();
    let delete = |path: PathBuf| FileOp::Delete {
        trash: Some(Trashed {
            slot: root.join(".zendo/trash/1-1-2"),
            item: root.join(".zendo/trash/1-1-2/out/b.md"),
        }),
        path,
    };
    let why = "b.md cannot be kept for undo: it is outside the folder you trusted; nothing was \
               deleted";
    let op = delete(root.join("out/b.md"));
    assert_eq!(
        refused(&trusted, &root, &op),
        Some(Refusal::Failed(why.into()))
    );
    assert!(outside.join("b.md").is_file());
    assert_eq!(
        refused(&trusted, &root, &delete(root.join("docs/a.md"))),
        None
    );
}
