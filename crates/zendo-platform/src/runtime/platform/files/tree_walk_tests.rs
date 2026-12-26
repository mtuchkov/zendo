use super::{BTreeMap, BTreeSet, Path, PathBuf, Scan, SystemTime, Walk, Walked, Want};
use proptest::prelude::{ProptestConfig, Strategy, prop, prop_assert_eq, prop_oneof, proptest};
use proptest::test_runner::RngSeed;
use std::fs::Permissions;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A folder of its own for a test, empty: what an interrupted run left goes first.
fn folder(name: &str) -> PathBuf {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-walk-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(".gitignore"), "build/\n").unwrap();
    dir
}

fn text_scan(root: &Path) -> Scan {
    Scan {
        root: root.to_path_buf(),
        want: Want::Text { worktree: None },
        notes: None,
        named: Vec::new(),
    }
}

/// A change of the disk, as another program makes it.
#[derive(Clone, Debug)]
enum Op {
    /// A file in a folder: the folder of a list, a name, an extension.
    AddFile(usize, String, &'static str),
    RemoveFile(usize),
    /// A folder with a folder of a name with a file in it, in a folder of the list.
    AddDir(usize, String, &'static str),
    RemoveDir(usize),
    RenameDir(usize, String),
}

fn op() -> impl Strategy<Value = Op> {
    let name = prop::sample::select(vec!["a", "b", "c", "build", ".hidden"]).prop_map(String::from);
    let ext = prop::sample::select(vec!["md", "rs", "bin~~"]);
    prop_oneof![
        (0usize..8, name.clone(), ext).prop_map(|(at, n, e)| Op::AddFile(at, n, e)),
        (0usize..8).prop_map(Op::RemoveFile),
        (
            0usize..8,
            name.clone(),
            prop::sample::select(vec!["in", "out"])
        )
            .prop_map(|(at, n, inner)| Op::AddDir(at, n, inner)),
        (0usize..8).prop_map(Op::RemoveDir),
        (0usize..8, name).prop_map(|(at, n)| Op::RenameDir(at, n)),
    ]
}

/// Which folder on the disk a path is: a folder made again gets another one.
type Disk = (u64, u64, Option<SystemTime>);

fn disk(path: &Path) -> Option<Disk> {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(path)
        .ok()
        .filter(|m| m.is_dir())
        .map(|m| (m.dev(), m.ino(), m.created().ok()))
}

/// The watches at the start of a burst, as inotify has them: one for each folder of the walk, on
/// the folder of the disk, with the path that it had then.
struct Watches(BTreeMap<Disk, PathBuf>);

impl Watches {
    fn of(root: &Path, walked: &Walked) -> Watches {
        Watches(
            walked
                .folders
                .iter()
                .map(|f| root.join(f))
                .filter_map(|f| Some((disk(&f)?, f)))
                .collect(),
        )
    }

    /// The paths of `paths` that the watches tell: a change in a folder with a watch that still has
    /// its path. A folder made in the burst has no watch yet, and a folder moved away tells its
    /// changes under its old path, or not at all.
    fn told(&self, paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
        let watched = |d: &Path| disk(d).and_then(|k| self.0.get(&k)).is_some_and(|w| w == d);
        paths
            .into_iter()
            .filter(|p| p.parent().is_some_and(watched))
            .collect()
    }
}

/// Makes the change `op` under `root`; the paths that the watches `watches` tell of it.
fn apply(root: &Path, op: &Op, watches: &Watches) -> Vec<PathBuf> {
    let (mut dirs, mut files) = (vec![root.to_path_buf()], Vec::new());
    everything(root, &mut dirs, &mut files);
    files.retain(|f| f.file_name().is_some_and(|n| n != ".gitignore"));
    let pick =
        |list: &[PathBuf], at: usize| (!list.is_empty()).then(|| list[at % list.len()].clone());
    match op {
        Op::AddFile(at, name, ext) => {
            let path = pick(&dirs, *at).unwrap().join(format!("{name}.{ext}"));
            // A new text of a file that is there changes no list: the source hears nothing.
            let new = !path.exists();
            watches.told((fs::write(&path, "text\n").is_ok() && new).then_some(path))
        }
        Op::RemoveFile(at) => {
            let Some(file) = pick(&files, *at) else {
                return Vec::new();
            };
            let told = watches.told([file.clone()]);
            fs::remove_file(&file).map(|()| told).unwrap_or_default()
        }
        Op::AddDir(at, name, inner) => {
            let dir = pick(&dirs, *at).unwrap().join(name);
            let made: Vec<PathBuf> = [dir.clone(), dir.join(inner), dir.join(inner).join("x.md")]
                .into_iter()
                .filter(|p| !p.exists())
                .collect();
            let done = fs::create_dir_all(dir.join(inner))
                .and_then(|()| fs::write(dir.join(inner).join("x.md"), "x\n"));
            done.map(|()| watches.told(made)).unwrap_or_default()
        }
        // `rm -r`: each folder with a watch tells what went from it, and the folder of the top one.
        Op::RemoveDir(at) => {
            let Some(dir) = pick(&dirs[1..], *at) else {
                return Vec::new();
            };
            let (mut inside, mut files) = (vec![dir.clone()], Vec::new());
            everything(&dir, &mut inside, &mut files);
            let told = watches.told(inside.into_iter().chain(files));
            fs::remove_dir_all(&dir).map(|()| told).unwrap_or_default()
        }
        Op::RenameDir(at, name) => {
            let Some(dir) = pick(&dirs[1..], *at) else {
                return Vec::new();
            };
            let to = dir.with_file_name(format!("{name}2"));
            let told = watches.told([dir.clone(), to.clone()]);
            if to != dir && fs::rename(&dir, &to).is_ok() {
                told
            } else {
                Vec::new()
            }
        }
    }
}

/// Every folder and file under `dir`, in path order, as the disk has them.
fn everything(dir: &Path, dirs: &mut Vec<PathBuf>, files: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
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

/// A folder with `docs/notes/a.md` and `main.rs`, for the changes of a test.
fn start(name: &str) -> PathBuf {
    let root = folder(name);
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    fs::write(root.join("docs/notes/a.md"), "a\n").unwrap();
    fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    root
}

/// Makes the changes of each burst of `bursts` under `root`, and walks again the folders of the
/// paths that the watches tell, as the source of the tree does: the first burst after which the
/// walk is not a walk of all.
fn walks_agree(root: &Path, bursts: &[Vec<Op>]) -> Result<(), String> {
    let walk = Walk::of(&text_scan(root)).unwrap();
    let mut walked = walk.all();
    for burst in bursts {
        let watches = Watches::of(root, &walked);
        let told: BTreeSet<PathBuf> = burst
            .iter()
            .flat_map(|op| apply(root, op, &watches))
            .collect();
        let folders = walked.folders_of(root, &told);
        walk.again(&mut walked, &folders);
        let all = walk.all();
        if walked != all {
            return Err(format!(
                "after {burst:?}, told {told:?}:\n{walked:?}\nand not\n{all:?}"
            ));
        }
    }
    Ok(())
}

proptest! {
    // A fixed seed keeps `cargo test` the same at each run; `PROPTEST_SEED=<n>` tries other changes.
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // FILES-101, FILES-103: after each burst of changes, the walk of the folders of the paths that
    // the watches tell gives what a walk of the whole folder gives: new folders with their files,
    // folders that went, renamed folders, folders made again in their place, and folders that git
    // ignores or that are hidden stay out.
    #[test]
    fn a_walk_of_the_changed_folders_is_a_walk_of_all(bursts in prop::collection::vec(prop::collection::vec(op(), 1..4), 1..6)) {
        prop_assert_eq!(walks_agree(&start("patch"), &bursts), Ok(()));
    }
}

// FILES-103: the case that the property test found, with the paths that the watches tell: a
// folder `c/in` made, removed and made again, one change at a time and in one burst.
#[test]
fn a_folder_made_again_in_a_new_folder_shows() {
    let c = || Op::AddDir(0, "c".to_string(), "in");
    assert_eq!(
        walks_agree(
            &start("found"),
            &[vec![c()], vec![Op::RemoveDir(1)], vec![c()]]
        ),
        Ok(())
    );
    assert_eq!(
        walks_agree(&start("found"), &[vec![c(), Op::RemoveDir(1), c()]]),
        Ok(())
    );
}

// FILES-101, FILES-103: the case that the property test found on main, one change at a time: a
// folder renamed onto an empty folder of the same name, which a walk of its parent did not walk
// again.
#[test]
fn the_case_of_a_rename_onto_an_empty_folder_agrees() {
    let bursts = [
        vec![Op::RemoveDir(1)],
        vec![Op::RenameDir(0, "build".into())],
        vec![Op::AddDir(0, "build".into(), "in")],
        vec![Op::RenameDir(3, "build".into())],
    ];
    assert_eq!(walks_agree(&start("onto"), &bursts), Ok(()));
}

// FILES-101, FILES-103: the cases that the property found on main before the fix of the rename
// (#159): a folder that lost its subfolder and gets it again, whose own path is the path of the
// change, and which a walk of its parent knew and did not walk whole; one change at a time.
#[test]
fn the_cases_of_a_folder_that_gets_its_subfolder_again_agree() {
    let found = [
        vec![
            Op::AddDir(4, "c".into(), "in"),
            Op::RemoveDir(2),
            Op::AddDir(1, "c".into(), "in"),
        ],
        vec![
            Op::RenameDir(5, "a".into()),
            Op::AddDir(7, "b".into(), "in"),
            Op::RemoveDir(3),
            Op::AddDir(1, "b".into(), "in"),
        ],
    ];
    for (i, ops) in found.iter().enumerate() {
        let bursts: Vec<Vec<Op>> = ops.iter().map(|op| vec![op.clone()]).collect();
        assert_eq!(
            walks_agree(&start(&format!("again-{i}")), &bursts),
            Ok(()),
            "{ops:?}"
        );
    }
}

/// The walk of the text view of a folder with `c/in/x.md`, `docs/notes/a.md` and `main.rs`, and
/// what it found.
fn walked_with_c(name: &str) -> (PathBuf, Walk, Walked) {
    let root = folder(name);
    for path in ["c/in/x.md", "docs/notes/a.md", "main.rs"] {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), "text\n").unwrap();
    }
    let walk = Walk::of(&text_scan(&root)).unwrap();
    let walked = walk.all();
    (root, walk, walked)
}

/// Walks again the folders of the paths `told` that the watches tell: the folders walked whole.
fn again(root: &Path, walk: &Walk, walked: &mut Walked, told: &[&str]) -> Vec<PathBuf> {
    let told: BTreeSet<PathBuf> = told.iter().map(|p| root.join(p)).collect();
    let folders = walked.folders_of(root, &told);
    walk.again(walked, &folders).1
}

fn strings(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().map(|p| p.display().to_string()).collect()
}

// FILES-101, FILES-103: `mv c c_old && mkdir -p c/in && echo > c/in/y.md`: the watch of the root
// tells `c` and `c_old` alone. `c` is another folder on the disk now: it is walked whole, and what
// the walk knew under it goes.
#[test]
fn a_folder_moved_away_and_made_again_is_walked_whole() {
    let (root, walk, mut walked) = walked_with_c("moved");
    fs::rename(root.join("c"), root.join("c_old")).unwrap();
    fs::create_dir_all(root.join("c/in")).unwrap();
    fs::write(root.join("c/in/y.md"), "y\n").unwrap();
    assert_eq!(
        again(&root, &walk, &mut walked, &["c", "c_old"]),
        [PathBuf::from("c"), PathBuf::from("c_old")]
    );
    assert_eq!(
        strings(&walked.files),
        ["c/in/y.md", "c_old/in/x.md", "docs/notes/a.md", "main.rs"]
    );
    assert_eq!(walked, walk.all());
}

// FILES-101, FILES-103: `rm -r c && mkdir -p c/in && echo > c/in/z.md`, where the tree knows `c/in`
// empty: the watches tell `c` and `c/in`, and the file of the new `c/in` shows.
#[test]
fn a_known_empty_folder_made_again_shows_its_files() {
    let (root, walk, _) = walked_with_c("empty");
    fs::remove_file(root.join("c/in/x.md")).unwrap();
    let mut walked = walk.all();
    fs::remove_dir_all(root.join("c")).unwrap();
    fs::create_dir_all(root.join("c/in")).unwrap();
    fs::write(root.join("c/in/z.md"), "z\n").unwrap();
    assert_eq!(
        again(&root, &walk, &mut walked, &["c", "c/in"]),
        [PathBuf::from("c")]
    );
    assert_eq!(
        strings(&walked.files),
        ["c/in/z.md", "docs/notes/a.md", "main.rs"]
    );
    assert_eq!(walked, walk.all());
}

// FILES-103: `chmod` and `touch` of `c` leave it the same folder on the disk: the walk of its
// folder does not go into it, and its folders keep their watches.
#[test]
fn a_touched_folder_is_not_walked_whole() {
    use std::os::unix::fs::PermissionsExt;
    let (root, walk, mut walked) = walked_with_c("touched");
    fs::set_permissions(root.join("c"), Permissions::from_mode(0o700)).unwrap();
    fs::File::open(root.join("c"))
        .unwrap()
        .set_modified(SystemTime::now())
        .unwrap();
    assert_eq!(
        again(&root, &walk, &mut walked, &["c"]),
        Vec::<PathBuf>::new()
    );
    assert_eq!(walked, walk.all());
}

// FILES-1, FILES-17, FILES-26: each view walks its folder with its files: markdown for the docs
// view, every text file and folder for the text view, the text files of the worktree without
// folders for the worktree views.
#[test]
fn each_view_walks_its_files() {
    let root = folder("views");
    for (path, text) in [
        ("docs/a.md", "a\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("build/out.md", "x\n"),
        ("wt/b.md", "b\n"),
        ("wt/c.rs", "c\n"),
        ("empty/.keep", ""),
    ] {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), text).unwrap();
    }
    let names = |paths: &[PathBuf]| {
        paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
    };
    let scan = |want| Scan {
        root: root.clone(),
        want,
        notes: None,
        named: Vec::new(),
    };
    let docs = Walk::of(&scan(Want::Under {
        under: root.clone(),
        text: false,
    }))
    .unwrap();
    assert_eq!(names(&docs.all().files), ["docs/a.md", "wt/b.md"]);
    assert!(
        docs.dirs(&docs.all()).is_empty(),
        "the docs view has no folders"
    );
    let text = Walk::of(&scan(Want::Text { worktree: None })).unwrap();
    assert_eq!(
        names(&text.all().files),
        ["docs/a.md", "src/main.rs", "wt/b.md", "wt/c.rs"]
    );
    assert_eq!(
        names(&text.dirs(&text.all())),
        ["docs", "empty", "src", "wt"]
    );
    let worktree = Walk::of(&scan(Want::Worktree {
        worktree: Some("wt".into()),
    }))
    .unwrap();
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
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), text).unwrap();
    }
    fs::create_dir_all(root.join("b")).unwrap();
    let walk = Walk::of(&text_scan(&root)).unwrap();
    let mut walked = walk.all();

    fs::rename(root.join("a"), root.join("b")).unwrap();
    again(&root, &walk, &mut walked, &["a", "b"]);
    assert_eq!(walked, walk.all(), "a rename onto an empty folder");

    fs::remove_dir_all(root.join("c")).unwrap();
    fs::create_dir_all(root.join("c/new")).unwrap();
    fs::write(root.join("c/new/y.md"), "y\n").unwrap();
    again(&root, &walk, &mut walked, &["c"]);
    assert_eq!(walked, walk.all(), "a folder made again with other files");
    let _ = fs::remove_dir_all(&root);
}
