use super::repo_root;
use std::path::Path;

fn scratch(name: &str) -> std::path::PathBuf {
    let d = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-root-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("a/b")).unwrap();
    d
}

/// The limits of a test: no folder above `d` is read, so a `.git` in a folder that other programs
/// share does not change the result (ZENDO-9).
fn below(d: &Path) -> zendo::repo::Limits {
    zendo::repo::Limits { ceilings: vec![d.to_path_buf()], across_filesystems: false }
}

/// Make `dir` a git repository as git sees one: a `.git` with `HEAD`, `objects` and `refs` (ZENDO-8).
fn make_repo(dir: &Path) {
    std::fs::create_dir_all(dir.join(".git/objects")).unwrap();
    std::fs::create_dir_all(dir.join(".git/refs")).unwrap();
    std::fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
}

// README, ZENDO-9: in a repo, zendo uses the repo root.
#[test]
fn repo_root_finds_the_nearest_git_folder() {
    let d = scratch("git");
    make_repo(&d.join("a"));
    assert_eq!(repo_root(&d.join("a/b"), Some(Path::new("/home/u")), &below(&d)), d.join("a"));
    let _ = std::fs::remove_dir_all(&d);
}

// README, ZENDO-8, ZENDO-9: outside a repo, zendo uses the home folder as a scratchpad. A folder
// above with an empty `.git` is no repository.
#[test]
fn repo_root_outside_a_repo_is_the_home_folder() {
    let d = scratch("nogit");
    let start = d.join("a/b");
    std::fs::create_dir(d.join("a/.git")).unwrap();
    assert_eq!(repo_root(&start, Some(Path::new("/home/u")), &below(&d)), Path::new("/home/u"));
    assert_eq!(repo_root(&start, None, &below(&d)), start, "without a home folder: the start folder");
    let _ = std::fs::remove_dir_all(&d);
}

// ENV-7: the start has a message for the problems of the keys, for each problem of the agent
// environment, and for the notes outside the notes repo; zendo shows them one after another.
#[test]
fn the_start_has_a_message_for_each_problem() {
    let said = super::start_notices(2, &["/r/.envrc: zendo skipped line 5".to_string()], 3);
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(said[0].contains("[keys] 2 problem(s)") && said[1].contains("skipped line 5") && said[2].contains("3 note(s)"), "{said:?}");
    assert!(super::start_notices(0, &[], 0).is_empty());
}

// WRITE-17, A3R-92: the program reads the keymap at its start under its own folder of locks, the
// folder of the locks of its writes; no empty folder stands for it.
#[test]
fn the_program_starts_with_its_folder_of_locks() {
    let machine = super::machine((Vec::new(), std::path::PathBuf::new(), String::new()), None, false);
    assert_eq!(machine.locks, zendo::atomic::user_locks());
}

// CMD-29: run-dev.sh sets ZENDO_DEV=1; an unset or empty ZENDO_DEV is an installed build.
#[test]
fn zendo_dev_marks_a_dev_build() {
    assert!(super::is_dev(Some("1".into())));
    assert!(!super::is_dev(None));
    assert!(!super::is_dev(Some("".into())));
}
