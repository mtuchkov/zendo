use super::*;
use proptest::prelude::*;

/// A folder of its own for a test, empty: what an interrupted run left goes first.
fn folder(name: &str) -> PathBuf {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-walk-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(".gitignore"), "build/\n").unwrap();
    dir
}

fn text_scan(root: &Path) -> Scan {
    Scan { root: root.to_path_buf(), want: Want::Text { worktree: None }, notes: None, named: Vec::new() }
}

/// A change of the disk, as another program makes it.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// A file in a folder: the folder of a list, a name, an extension.
    AddFile(usize, String, &'static str),
    RemoveFile(usize),
    /// A folder with a file in it, in a folder of the list.
    AddDir(usize, String),
    RemoveDir(usize),
    RenameDir(usize, String),
}

fn op() -> impl Strategy<Value = Op> {
    let name = prop::sample::select(vec!["a", "b", "c", "build", ".hidden"]).prop_map(String::from);
    let ext = prop::sample::select(vec!["md", "rs", "bin~~"]);
    prop_oneof![
        (0usize..8, name.clone(), ext).prop_map(|(at, n, e)| Op::AddFile(at, n, e)),
        (0usize..8).prop_map(Op::RemoveFile),
        (0usize..8, name.clone()).prop_map(|(at, n)| Op::AddDir(at, n)),
        (0usize..8).prop_map(Op::RemoveDir),
        (0usize..8, name).prop_map(|(at, n)| Op::RenameDir(at, n)),
    ]
}

/// Makes the change `op` under `root`; the paths that it touched, for the events of a watch.
fn apply(root: &Path, op: &Op) -> Vec<PathBuf> {
    let (mut dirs, mut files) = (vec![root.to_path_buf()], Vec::new());
    everything(root, &mut dirs, &mut files);
    files.retain(|f| f.file_name().is_some_and(|n| n != ".gitignore"));
    let pick = |list: &[PathBuf], at: usize| (!list.is_empty()).then(|| list[at % list.len()].clone());
    match op {
        Op::AddFile(at, name, ext) => {
            let path = pick(&dirs, *at).unwrap().join(format!("{name}.{ext}"));
            std::fs::write(&path, "text\n").map(|()| vec![path]).unwrap_or_default()
        }
        Op::RemoveFile(at) => pick(&files, *at).map(|f| std::fs::remove_file(&f).map(|()| vec![f]).unwrap_or_default()).unwrap_or_default(),
        Op::AddDir(at, name) => {
            let dir = pick(&dirs, *at).unwrap().join(name);
            let made = std::fs::create_dir_all(dir.join("in")).and_then(|()| std::fs::write(dir.join("in/x.md"), "x\n"));
            made.map(|()| vec![dir]).unwrap_or_default()
        }
        Op::RemoveDir(at) => pick(&dirs[1..], *at).map(|d| std::fs::remove_dir_all(&d).map(|()| vec![d]).unwrap_or_default()).unwrap_or_default(),
        Op::RenameDir(at, name) => pick(&dirs[1..], *at)
            .map(|d| {
                let to = d.with_file_name(format!("{name}2"));
                std::fs::rename(&d, &to).map(|()| vec![d, to]).unwrap_or_default()
            })
            .unwrap_or_default(),
    }
}

/// Every folder and file under `dir`, in path order, as the disk has them.
fn everything(dir: &Path, dirs: &mut Vec<PathBuf>, files: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            dirs.push(path.clone());
            everything(&path, dirs, files);
        } else {
            files.push(path);
        }
    }
}

/// Makes the changes `ops` one by one, and after each one walks again only the folders that hold
/// the changed paths, as the watch of the tree does: the walk and a walk of all, or none when they
/// agree after each change.
fn walks_apart(name: &str, ops: &[Op]) -> Option<(Op, Walked, Walked)> {
    let root = folder(name);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    std::fs::write(root.join("docs/notes/a.md"), "a\n").unwrap();
    std::fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    let walk = Walk::of(&text_scan(&root)).unwrap();
    let mut walked = walk.all();
    for op in ops {
        let paths = apply(&root, op);
        let touched: BTreeSet<PathBuf> = paths.iter().filter_map(|p| p.strip_prefix(&root).ok()).map(Path::to_path_buf).collect();
        for path in &paths {
            let Some(parent) = path.parent().and_then(|p| p.strip_prefix(&root).ok()) else { continue };
            let known = walked.known_but(&touched);
            if known.contains(parent) {
                walked.patch(walk.folder(parent, &known));
            }
        }
        let all = walk.all();
        if walked != all {
            return Some((op.clone(), walked, all));
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    None
}

proptest! {
    // A fixed seed, as the other properties: each run checks the same cases (AGENTS.md, Tests: a
    // test does not depend on chance). `PROPTEST_SEED` tries others.
    #![proptest_config(ProptestConfig {
        cases: 24,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // FILES-101, FILES-103: after each change, the walk of the folders that hold the changed paths
    // alone gives what a walk of the whole folder gives: new folders with their files, folders that
    // went, renamed folders, and folders that git ignores or that are hidden stay out.
    #[test]
    fn a_walk_of_the_changed_folders_is_a_walk_of_all(ops in prop::collection::vec(op(), 1..8)) {
        prop_assert_eq!(walks_apart("patch", &ops), None);
    }
}

// FILES-101, FILES-103: the case that the property found on main: a folder renamed onto an empty
// folder of the same name, which a walk of its parent did not walk again.
#[test]
fn the_case_of_a_rename_onto_an_empty_folder_agrees() {
    let ops = [Op::RemoveDir(1), Op::RenameDir(0, "build".into()), Op::AddDir(0, "build".into()), Op::RenameDir(3, "build".into())];
    assert_eq!(walks_apart("found", &ops), None);
}

// FILES-101, FILES-103: the cases that the property found before the fix of the rename (#159): a
// folder that lost its subfolder and gets it again, whose own path is the path of the change, and
// which a walk of its parent knew and did not walk whole.
#[test]
fn the_cases_of_a_folder_that_gets_its_subfolder_again_agree() {
    let found = [
        vec![Op::AddDir(4, "c".into()), Op::RemoveDir(2), Op::AddDir(1, "c".into())],
        vec![Op::RenameDir(5, "a".into()), Op::AddDir(7, "b".into()), Op::RemoveDir(3), Op::AddDir(1, "b".into())],
    ];
    for (i, ops) in found.iter().enumerate() {
        assert_eq!(walks_apart(&format!("again-{i}"), ops), None, "{ops:?}");
    }
}

// FILES-1, FILES-17, FILES-26: each view walks its folder with its files: markdown for the docs
// view, every text file and folder for the text view, the text files of the worktree without
// folders for the worktree views.
#[test]
fn each_view_walks_its_files() {
    let root = folder("views");
    for (path, text) in [("docs/a.md", "a\n"), ("src/main.rs", "fn main() {}\n"), ("build/out.md", "x\n"), ("wt/b.md", "b\n"), ("wt/c.rs", "c\n"), ("empty/.keep", "")] {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), text).unwrap();
    }
    let names = |paths: &[PathBuf]| paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>();
    let scan = |want| Scan { root: root.clone(), want, notes: None, named: Vec::new() };
    let docs = Walk::of(&scan(Want::Under { under: root.clone(), text: false })).unwrap();
    assert_eq!(names(&docs.all().files), ["docs/a.md", "wt/b.md"]);
    assert!(docs.dirs(&docs.all()).is_empty(), "the docs view has no folders");
    let text = Walk::of(&scan(Want::Text { worktree: None })).unwrap();
    assert_eq!(names(&text.all().files), ["docs/a.md", "src/main.rs", "wt/b.md", "wt/c.rs"]);
    assert_eq!(names(&text.dirs(&text.all())), ["docs", "empty", "src", "wt"]);
    let worktree = Walk::of(&scan(Want::Worktree { worktree: Some("wt".into()) })).unwrap();
    assert_eq!(names(&worktree.all().files), ["wt/b.md", "wt/c.rs"]);
    assert_eq!(names(&worktree.all().folders), ["wt"]);
    assert!(Walk::of(&scan(Want::Worktree { worktree: None })).is_none());
}

// FILES-101, FILES-103: a folder that another takes the place of, by a rename onto an empty folder
// or by a delete and a new folder of the same name, is walked whole: its new files show, its old
// ones go.
#[test]
fn a_folder_in_the_place_of_another_is_walked_whole() {
    let root = folder("replaced");
    for (path, text) in [("a/in/x.md", "x\n"), ("c/old.md", "old\n")] {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), text).unwrap();
    }
    std::fs::create_dir_all(root.join("b")).unwrap();
    let walk = Walk::of(&text_scan(&root)).unwrap();
    let mut walked = walk.all();
    let again = |walked: &mut Walked, touched: &[&str]| {
        let touched: BTreeSet<PathBuf> = touched.iter().map(PathBuf::from).collect();
        let known = walked.known_but(&touched);
        walked.patch(walk.folder(Path::new(""), &known));
    };

    std::fs::rename(root.join("a"), root.join("b")).unwrap();
    again(&mut walked, &["a", "b"]);
    assert_eq!(walked, walk.all(), "a rename onto an empty folder");

    std::fs::remove_dir_all(root.join("c")).unwrap();
    std::fs::create_dir_all(root.join("c/new")).unwrap();
    std::fs::write(root.join("c/new/y.md"), "y\n").unwrap();
    again(&mut walked, &["c"]);
    assert_eq!(walked, walk.all(), "a folder made again with other files");
    let _ = std::fs::remove_dir_all(&root);
}
