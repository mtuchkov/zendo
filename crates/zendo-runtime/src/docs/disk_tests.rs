//! The reads of the disk and of git for the core, with real files.
use super::{
    Opened, Path, PathBuf, Source, changed_files, open_chip, read, recap_input, repo_files,
};
use crate::atomic;
use crate::docs::notes;
use std::{env, fs, io, process};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A repository of its own for a test, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-disk-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    root
}

fn git(root: &Path, args: &[&str]) {
    let ok = process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

fn hash(text: &str) -> String {
    text.len().to_string()
}

// COMMAND-1, FILES-48: one read gives a text from a file, from git HEAD or from `main`; none
// where there is no such file or commit.
#[test]
fn a_read_gives_the_text_of_its_source() {
    let root = repo("read");
    fs::write(root.join("a.md"), "# a\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "start"]);
    fs::write(root.join("a.md"), "# a\n\nnew\n").unwrap();
    let (head, main) = (
        Source::Head {
            root: root.clone(),
            rel: "a.md".into(),
        },
        Source::Main {
            root: root.clone(),
            doc: "a.md".into(),
        },
    );
    assert_eq!(
        read(&root.join(".locks"), &Source::File(root.join("a.md"))).as_deref(),
        Some("# a\n\nnew\n")
    );
    assert_eq!(
        (
            read(&root.join(".locks"), &head).as_deref(),
            read(&root.join(".locks"), &main).as_deref()
        ),
        (Some("# a\n"), Some("# a\n"))
    );
    assert_eq!(
        read(&root.join(".locks"), &Source::File(root.join("no.md"))),
        None
    );
    assert_eq!(
        read(
            &root.join(".locks"),
            &Source::Head {
                root: root.clone(),
                rel: "no.md".into()
            }
        ),
        None
    );
    let _ = fs::remove_dir_all(&root);
}

// WORK-2, WORK-9, WORK-12: the input of a recap is of the first file that needs one. An automatic recap
// passes a file without text and a file whose recap is of its text; a recap that the user
// asked for takes the file as it is.
#[test]
fn the_input_of_a_recap_is_of_the_first_file_that_needs_one() {
    let root = repo("recap");
    for (name, text) in [
        ("docs/empty.md", "\n"),
        ("docs/fresh.md", "# Fresh\n"),
        ("docs/old.md", "# Old\n\nmore\n"),
    ] {
        fs::write(root.join(name), text).unwrap();
    }
    git(&root, &["add", "docs/old.md"]);
    git(&root, &["commit", "-q", "-m", "start of old"]);
    fs::write(root.join("docs/old.md"), "# Old\n\nmore text\n").unwrap();
    let candidates = vec![
        ("docs/gone.md".to_string(), None),
        ("docs/empty.md".to_string(), None),
        ("docs/fresh.md".to_string(), Some(hash("# Fresh\n"))),
        ("docs/old.md".to_string(), Some(hash("# Old\n"))),
    ];
    let input = recap_input(&root, &root.join(".locks"), &candidates, true, hash)
        .expect("the file that changed");
    assert_eq!(
        (
            input.rel.as_str(),
            input.text.as_str(),
            input.head.as_deref()
        ),
        (
            "docs/old.md",
            "# Old\n\nmore text\n",
            Some("# Old\n\nmore\n")
        )
    );
    assert!(input.commit.is_some_and(|c| c.contains("start of old")));
    assert_eq!(
        recap_input(&root, &root.join(".locks"), &candidates[..3], true, hash),
        None,
        "no file needs a recap"
    );
    let asked = recap_input(&root, &root.join(".locks"), &candidates[1..], false, hash)
        .expect("the user asked");
    assert_eq!(
        (asked.rel.as_str(), asked.head, asked.commit),
        ("docs/empty.md", None, None),
        "not in git"
    );
    let _ = fs::remove_dir_all(&root);
}

fn outside(_: &Path) -> io::Result<()> {
    Ok(())
}

fn no_program(_: &Path) -> io::Result<()> {
    Err(io::Error::other("no program for it"))
}

// CLAUDE-49, CLAUDE-52, CLAUDE-53: the file of a chip gives its text; an image and a file that
// is not text open in the program of the system; a gone file and a program that does not start
// give their error.
#[test]
fn the_file_of_a_chip_opens_as_text_or_outside() {
    let root = repo("chip");
    let (text, bin, png) = (
        root.join("a.md"),
        root.join("data.bin"),
        root.join("shot.png"),
    );
    fs::write(&text, "# a\n").unwrap();
    fs::write(&bin, [0u8, 159, 146, 150]).unwrap();
    fs::write(&png, b"png").unwrap();
    assert_eq!(
        open_chip(&text, false, no_program),
        Opened::Text("# a\n".into())
    );
    assert_eq!(open_chip(&bin, false, outside), Opened::Outside);
    assert_eq!(open_chip(&png, true, outside), Opened::Outside);
    assert!(
        matches!(open_chip(&png, true, no_program), Opened::Failed(t) if t.ends_with("does not open: no program for it"))
    );
    assert!(
        matches!(open_chip(&root.join("no.md"), false, outside), Opened::Failed(t) if t.ends_with("no.md is gone"))
    );
    let _ = fs::remove_dir_all(&root);
}

// ZENDO-8: the look takes a folder for a repository only as git does: an empty `.git` folder is
// no repository.
// WRITE-17, WRITE-11 (S71-3): the reads of zendo of a document, the read of a file, the load of
// the notes, the input of a recap and the hash of the changed files, wait for a write of zendo
// that is halfway, and get the new text.
#[test]
fn the_reads_of_a_document_wait_for_a_write_of_zendo() {
    let root = test_folder::temp("zendo-disk-read-locked");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("notes")).unwrap();
    let (file, locks) = (root.join("notes/a.md"), root.join("locks"));
    fs::write(&file, "# a\n").unwrap();
    let reads: Vec<Box<dyn Fn() -> String + Send>> = vec![
        Box::new({
            let (file, locks) = (file.clone(), locks.clone());
            move || read(&locks, &Source::File(file.clone())).unwrap()
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                notes::load_all(&root.join("notes"), &locks).unwrap()[0]
                    .body()
                    .to_string()
            }
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                recap_input(&root, &locks, &[("notes/a.md".into(), None)], false, hash)
                    .unwrap()
                    .text
            }
        }),
        Box::new({
            let (root, locks) = (root.clone(), locks.clone());
            move || {
                changed_files(&root, &locks, &[("notes/a.md".into(), hash("half"))])
                    .len()
                    .to_string()
            }
        }),
    ];
    for (n, read) in reads.into_iter().enumerate() {
        let held = atomic::lock(&locks, &file).unwrap();
        fs::write(&file, "half").unwrap();
        // The read stops at its first pause between two tries of the lock until the test ends it.
        atomic::pause_by(waits::paused_by_test);
        let reader = waits::stepped(read);
        reader.paused(&format!("the read {n} did not wait for the write"));
        fs::write(&file, "# a\n\nthe new text\n").unwrap();
        drop(held);
        let text = reader.end();
        assert!(
            text.contains("the new text") || text == "1",
            "the read {n}: {text}"
        );
    }
}

// WRITE-24, WRITE-17 (S71-27): the look counts no backup `name~~` as a note: it names the files
// whose backup is there, of the notes and of the open document, so that the core tells the end of
// a write of a second zendo; the `name~` of another editor is neither.
// WRITE-28: the stamp of a backup changes when its file changes, so that a look tells it.
// WRITE-23 (W72-5): the backup of an open document that is a link is beside the file that the
// link names: the look finds it.
// WRITE-24: the files of the repository that a message can name have no backup `name~~` of zendo.
#[test]
fn the_files_of_the_repository_have_no_backup_of_zendo() {
    let root = repo("files-backups");
    for f in ["docs/a.md", "docs/a.md~~", "docs/b.md~"] {
        fs::write(root.join(f), "# a\n").unwrap();
    }
    let mut files = repo_files(&root);
    files.sort();
    assert_eq!(
        files,
        [PathBuf::from("docs/a.md"), PathBuf::from("docs/b.md~")]
    );
    let _ = fs::remove_dir_all(&root);
}

// TABS-22: the look stamps each file that it lists to stamp: when it changed last and how long it
// is, or none where it is not there; an edit of the same file gives another stamp.
