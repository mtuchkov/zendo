//! The reads of the disk and of git for the core, with real files and the program `git`
//! (ADR 0049, Tests: a test that starts a program is in the root `tests/`).
use std::path::{Path, PathBuf};
use std::{env, fs, io, process};
use zendo::core::shared::disk::{Opened, Source};
use zendo::docs::disk::{open_chip, read, recap_input, repo_files};
use zendo_test_support::test_folder;

fn hash(text: &str) -> String {
    text.len().to_string()
}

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
