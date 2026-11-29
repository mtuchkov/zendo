//! The reads of the disk and of git for the core, with real files.
use super::*;

/// A repository of its own for a test, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("zendo-disk-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    root
}

fn git(root: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(root).output().unwrap().status.success();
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
    std::fs::write(root.join("a.md"), "# a\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "start"]);
    std::fs::write(root.join("a.md"), "# a\n\nnew\n").unwrap();
    let (head, main) = (Source::Head { root: root.clone(), rel: "a.md".into() }, Source::Main { root: root.clone(), doc: "a.md".into() });
    assert_eq!(read(&Source::File(root.join("a.md"))).as_deref(), Some("# a\n\nnew\n"));
    assert_eq!((read(&head).as_deref(), read(&main).as_deref()), (Some("# a\n"), Some("# a\n")));
    assert_eq!(read(&Source::File(root.join("no.md"))), None);
    assert_eq!(read(&Source::Head { root: root.clone(), rel: "no.md".into() }), None);
    let _ = std::fs::remove_dir_all(&root);
}

// WORK-2, WORK-9, WORK-12: the input of a recap is of the first file that needs one. An automatic recap
// passes a file without text and a file whose recap is of its text; a recap that the user
// asked for takes the file as it is.
#[test]
fn the_input_of_a_recap_is_of_the_first_file_that_needs_one() {
    let root = repo("recap");
    for (name, text) in [("docs/empty.md", "\n"), ("docs/fresh.md", "# Fresh\n"), ("docs/old.md", "# Old\n\nmore\n")] {
        std::fs::write(root.join(name), text).unwrap();
    }
    git(&root, &["add", "docs/old.md"]);
    git(&root, &["commit", "-q", "-m", "start of old"]);
    std::fs::write(root.join("docs/old.md"), "# Old\n\nmore text\n").unwrap();
    let candidates = vec![
        ("docs/gone.md".to_string(), None),
        ("docs/empty.md".to_string(), None),
        ("docs/fresh.md".to_string(), Some(hash("# Fresh\n"))),
        ("docs/old.md".to_string(), Some(hash("# Old\n"))),
    ];
    let input = recap_input(&root, &candidates, true, hash).expect("the file that changed");
    assert_eq!((input.rel.as_str(), input.text.as_str(), input.head.as_deref()), ("docs/old.md", "# Old\n\nmore text\n", Some("# Old\n\nmore\n")));
    assert!(input.commit.is_some_and(|c| c.contains("start of old")));
    assert_eq!(recap_input(&root, &candidates[..3], true, hash), None, "no file needs a recap");
    let asked = recap_input(&root, &candidates[1..], false, hash).expect("the user asked");
    assert_eq!((asked.rel.as_str(), asked.head, asked.commit), ("docs/empty.md", None, None), "not in git");
    let _ = std::fs::remove_dir_all(&root);
}
