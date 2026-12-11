use super::*;
use proptest::prelude::*;

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

fn names(rows: &[Row]) -> Vec<String> {
    rows.iter().map(|r| r.rel.display().to_string()).collect()
}

// BUDGET-1: the frames of the tree do not build the folder tree again; it is made once for each
// change of the files or the folders.
#[test]
fn the_folder_tree_is_built_once_for_each_change() {
    let mut l = Listing::default();
    *l.files_mut() = paths(&["a/b.rs", "a/c.rs", "d.md"]);
    *l.dirs_mut() = paths(&["a", "e"]);
    let opened = BTreeSet::from([PathBuf::from("a")]);
    let first = names(&l.full().rows(&opened, Path::new(""), 0));
    assert_eq!(first, ["a", "a/b.rs", "a/c.rs", "e", "d.md"]);
    for _ in 0..3 {
        assert_eq!(names(&l.full().rows(&opened, Path::new(""), 0)), first);
    }
    assert_eq!(l.built(), 1, "one build for four frames");
    l.files_mut().push("f.md".into());
    assert!(names(&l.full().rows(&opened, Path::new(""), 0)).contains(&"f.md".to_string()), "a change of the files shows");
    l.dirs_mut().push("g".into());
    assert!(names(&l.full().rows(&opened, Path::new(""), 0)).contains(&"g".to_string()), "a change of the folders shows");
    assert_eq!(l.built(), 3);
}

// BUDGET-1, FILES-11: the file name filter reads the lower-case paths of one build.
#[test]
fn the_lower_case_paths_are_made_once_for_each_change() {
    let mut l = Listing::default();
    *l.files_mut() = paths(&["Docs/Design.md", "src/main.rs"]);
    for _ in 0..3 {
        assert_eq!(l.lower(), [("docs/design.md".to_string(), "design.md".to_string()), ("src/main.rs".to_string(), "main.rs".to_string())]);
    }
    assert_eq!(l.built(), 1);
    l.files_mut().clear();
    assert!(l.lower().is_empty(), "a change of the files shows");
    assert_eq!(l.built(), 2);
}

// BUDGET-1, FILES-11, FILES-67: the frames of one file name filter share its rows; another text,
// another `[.*]` or another list of files makes them again.
#[test]
fn the_rows_of_a_filter_are_made_once_for_each_filter() {
    let mut l = Listing::default();
    *l.files_mut() = paths(&["a.md"]);
    let made = std::cell::Cell::new(0);
    let make = || {
        made.set(made.get() + 1);
        Node::new(&paths(&["a.md"]), &[]).rows(&BTreeSet::new(), Path::new(""), 0)
    };
    let first = l.found("a", false, make);
    assert!(Rc::ptr_eq(&first, &l.found("a", false, make)), "the same rows");
    assert_eq!(made.get(), 1);
    l.found("a", true, make);
    l.found("b", true, make);
    assert_eq!(made.get(), 3, "another [.*] and another text");
    l.files_mut().push("b.md".into());
    l.found("b", true, make);
    assert_eq!(made.get(), 4, "a change of the files");
}

fn part() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["a", "b", "c", "d.md", "e.rs"]).prop_map(String::from)
}

fn path() -> impl Strategy<Value = PathBuf> {
    prop::collection::vec(part(), 1..5).prop_map(|parts| parts.iter().collect())
}

proptest! {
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
