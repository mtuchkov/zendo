use super::{BTreeSet, Listing, Made, Need, Node, Path, PathBuf, Row};
use proptest::prelude::{ProptestConfig, Strategy, prop, prop_assert_eq, proptest};
use proptest::test_runner::RngSeed;
use std::env;

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

fn names(rows: &[Row]) -> Vec<String> {
    rows.iter().map(|r| r.rel.display().to_string()).collect()
}

// BUDGET-1: `make` makes the folder trees and the lower-case paths once for each change of the
// files or the folders; a change drops them.
#[test]
fn what_is_made_stays_until_a_change() {
    let mut l = Listing::default();
    l.set(paths(&["a/b.rs", "a/c.rs", "D.md"]), paths(&["a", "e"]));
    let all = Need {
        full: true,
        bare: true,
        lower: true,
    };
    l.make(all);
    let made = l.made().clone();
    assert!(made.full.is_some() && made.bare.is_some() && made.lower.is_some());
    let opened = BTreeSet::from([PathBuf::from("a")]);
    assert_eq!(
        names(&l.full().rows(&opened, Path::new(""), 0)),
        ["a", "a/b.rs", "a/c.rs", "e", "D.md"]
    );
    assert_eq!(l.lower()[2], ("d.md".to_string(), "d.md".to_string()));
    l.make(all);
    assert_eq!(*l.made(), made, "made once");
    l.files_mut().push("f.md".into());
    assert_eq!(*l.made(), Made::default(), "a change of the files drops it");
    assert!(
        names(&l.full().rows(&opened, Path::new(""), 0)).contains(&"f.md".to_string()),
        "a read before the next make sees the change"
    );
    l.make(all);
    l.dirs_mut().push("g".into());
    assert_eq!(
        *l.made(),
        Made::default(),
        "a change of the folders drops it"
    );
    assert!(names(&l.full().rows(&opened, Path::new(""), 0)).contains(&"g".to_string()));
}

// BUDGET-1: the folder tree and the lower-case paths that the scan made are taken as they are:
// the tree makes nothing of them itself.
#[test]
fn what_the_scan_made_is_not_made_again() {
    let (files, dirs) = (paths(&["a/b.rs", "c.md"]), paths(&["a", "e"]));
    let mut l = Listing::default();
    l.set_made(files.clone(), dirs.clone(), Made::text(&files, &dirs));
    assert_eq!(
        names(&l.full().rows(&BTreeSet::new(), Path::new(""), 0)),
        ["a", "e", "c.md"]
    );
    assert_eq!(l.lower().len(), 2);
    let made = l.made().clone();
    l.make(Need {
        full: true,
        bare: false,
        lower: true,
    });
    assert_eq!(*l.made(), made, "the scan made both");
    let mut w = Listing::default();
    w.set_made(files.clone(), Vec::new(), Made::worktree(&files));
    assert_eq!(
        w.bare()
            .at(Path::new("a"))
            .map(|n| names(&n.rows(&BTreeSet::new(), Path::new("a"), 0))),
        Some(vec!["a/b.rs".to_string()])
    );
    let made = w.made().clone();
    w.make(Need {
        full: false,
        bare: true,
        lower: true,
    });
    assert_eq!(*w.made(), made, "the scan made both");
}

// BUDGET-1: each change of the files counts, so that the rows of the tree see it.
#[test]
fn each_change_of_the_files_counts() {
    let mut l = Listing::default();
    let first = l.rev();
    l.files_mut().push("a.md".into());
    l.dirs_mut().push("b".into());
    l.set(Vec::new(), Vec::new());
    assert_eq!(l.rev(), first + 3);
}

// FILES-1: a path with no name is no file of the list, and makes no row and no panic.
#[test]
fn an_empty_path_makes_no_row() {
    let rows = Node::new(&paths(&["", "a.md"]), &[]).rows(&BTreeSet::new(), Path::new(""), 0);
    assert_eq!(names(&rows), ["a.md"]);
}

fn part() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["a", "b", "c", "d.md", "e.rs"]).prop_map(String::from)
}

fn path() -> impl Strategy<Value = PathBuf> {
    prop::collection::vec(part(), 1..5).prop_map(|parts| parts.iter().collect())
}

proptest! {
    // A fixed seed, as the other properties: each run checks the same cases (AGENTS.md, Defects
    // that the agent finds). `PROPTEST_SEED` tries others.
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // FILES-26, FILES-56: the rows of a folder from the tree of all files are the rows of a tree
    // made of the files under that folder alone, as the worktree views and the open main
    // materials showed them before the tree was kept.
    #[test]
    fn the_rows_of_a_folder_are_the_rows_of_its_own_files(
        files in prop::collection::btree_set(path(), 0..40),
        under in prop::collection::vec(part(), 0..3),
        opened in prop::collection::btree_set(path(), 0..20),
        depth in 0usize..3,
    ) {
        let files: Vec<PathBuf> = files.into_iter().collect();
        let at: PathBuf = under.iter().collect();
        let own: Vec<PathBuf> = files.iter().filter(|f| **f != at).filter_map(|f| f.strip_prefix(&at).ok().map(Path::to_path_buf)).collect();
        let opened: BTreeSet<PathBuf> = opened.into_iter().map(|p| at.join(p)).collect();
        let want = names(&Node::new(&own, &[]).rows(&opened, &at, depth));
        let mut l = Listing::default();
        *l.files_mut() = files;
        let got = l.bare().at(&at).map(|n| names(&n.rows(&opened, &at, depth))).unwrap_or_default();
        prop_assert_eq!(got, want);
    }
}
