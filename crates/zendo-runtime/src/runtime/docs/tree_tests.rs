use super::tree_git::{answer, perform};
use crate::core::shared::structure::Structure;
use crate::core::shared::tree::{Kind, Made, Scan, Tree, View, Want};
use crate::docs::structure::load;
use crate::docs::tree::worktree as worktree_disk;
use crate::testing::made_by_the_scan;
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A tree with the setting of `set`: the other fields are private.
fn tree(set: impl FnOnce(&mut Tree)) -> Tree {
    let mut t = Tree::default();
    set(&mut t);
    t
}

/// Scan, and wait for the walk, on the calling thread.
fn scan_wait(t: &mut Tree, root: &Path) {
    if let Some(scan) = t.scan(root) {
        t.scanned(perform(scan), Instant::now());
    }
}

fn repo(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-tree-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    for f in [
        "README.md",
        "docs/notes/a.md",
        "docs/notes/b.md",
        "docs/adr/0001-x.md",
        "svc/orders/docs/design.md",
        "svc/orders/src/main.rs",
        "build/docs/generated.md",
        "node_modules/pkg/docs/readme.md",
        "docs/.drafts/hidden.md",
        ".obsidian/docs/hidden.md",
    ] {
        let p = d.join(f);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, "# x\n").unwrap();
    }
    fs::write(d.join(".gitignore"), "build/\nnode_modules/\n").unwrap();
    d
}

// FILES-11: `/` in the file tree filters the files by name.
#[test]
fn find_filters_files_by_name() {
    let root = repo("find");
    let mut t = tree(|t| {
        t.view = View::Text;
    });
    scan_wait(&mut t, &root);
    t.find = Some("DES".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(rows, vec!["svc/orders/docs/design.md"]);
    t.find = Some("notes".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(
        rows,
        vec!["docs/notes/a.md", "docs/notes/b.md"],
        "a folder name matches too"
    );
    t.find = Some("docs a".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(
        rows[0], "docs/notes/a.md",
        "a match in the file name comes first: {rows:?}"
    );
    t.find = Some(Default::default());
    assert!(
        t.rows().iter().any(|r| r.kind != Kind::File),
        "an empty filter shows the tree"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-1: the tree lists the markdown files of the repository, without the files that git
// ignores and the files in hidden folders.
#[test]
fn docs_filter_and_gitignore() {
    let root = repo("filter");
    let mut t = Tree::default();
    scan_wait(&mut t, &root);
    let files: Vec<String> = t.files().iter().map(|p| p.display().to_string()).collect();
    assert_eq!(
        files,
        vec![
            "docs/adr/0001-x.md",
            "docs/notes/a.md",
            "docs/notes/b.md",
            "svc/orders/docs/design.md"
        ]
    );
    t.view = View::Text;
    scan_wait(&mut t, &root);
    assert!(t.files().iter().any(|p| p == Path::new("README.md")));
    assert!(
        !t.files()
            .iter()
            .any(|p| p.starts_with("build") || p.starts_with("node_modules"))
    );
    assert!(
        !t.files().iter().any(|p| p
            .components()
            .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))),
        "no file of a hidden folder: {:?}",
        t.files()
    );
}

// FILES-2: the structure view shows the main materials in the order of the file.
#[test]
fn structure_view_lists_main_materials_in_file_order() {
    let root = repo("structure");
    fs::write(
        root.join("project-structure.toml"),
        "[[entry]]\npath = \"svc/orders/docs\"\nlabel = \"Orders\"\nmain = true\n\n[[entry]]\npath = \"README.md\"\nmain = true\n\n[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n\n[[entry]]\npath = \"docs/notes\"\nabout = \"not main\"\n",
    )
    .unwrap();
    let mut t = tree(|t| {
        t.structure = Some(load(&root).unwrap().unwrap());
        t.view = View::Structure;
    });
    scan_wait(&mut t, &root);
    let names: Vec<String> = t
        .rows()
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(names, vec!["Orders", "README.md", "Decisions"]);
    t.reveal(Path::new("docs/adr/0001-x.md"));
    let names: Vec<String> = t
        .rows()
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(
        names,
        vec!["Orders", "README.md", "Decisions", "  0001-x.md"]
    );
    assert_eq!(t.rows()[t.sel].rel, Path::new("docs/adr/0001-x.md"));
    t.toggle(Path::new("docs/adr"));
    assert_eq!(t.rows().len(), 3);
    t.next_view();
    assert_eq!(t.view, View::Docs);
    t.next_view();
    assert_eq!(t.view, View::Text);
    t.next_view();
    assert_eq!(t.view, View::Notes, "FILES-4: notes after text");
    t.next_view();
    assert_eq!(t.view, View::Structure);
    for gone in ["all", "folders"] {
        assert_eq!(
            View::from_name(gone),
            None,
            "the {gone} view is gone (FILES-4)"
        );
    }
}

// FILES-5, FILES-6, FILES-56: the folders start closed; a folder that holds only one folder is
// one row; reveal opens the folders above a file.
#[test]
fn rows_join_single_folders_and_collapse() {
    let root = repo("rows");
    let mut t = Tree::default();
    scan_wait(&mut t, &root);
    let names = |t: &Tree| -> Vec<String> {
        t.rows()
            .iter()
            .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
            .collect()
    };
    assert_eq!(
        names(&t),
        vec!["docs", "svc/orders/docs"],
        "every folder starts closed"
    );
    t.reveal(Path::new("docs/notes/b.md"));
    assert_eq!(
        names(&t),
        vec![
            "docs",
            "  adr",
            "  notes",
            "    a.md",
            "    b.md",
            "svc/orders/docs"
        ]
    );
    assert_eq!(t.rows()[t.sel].rel, Path::new("docs/notes/b.md"));
    t.toggle(Path::new("docs"));
    assert_eq!(names(&t), vec!["docs", "svc/orders/docs"]);
    t.toggle(Path::new("svc/orders/docs"));
    assert_eq!(names(&t), vec!["docs", "svc/orders/docs", "  design.md"]);
    let _ = fs::remove_dir_all(&root);
}

// FILES-57: expand all opens every folder and main material; collapse all closes them.
#[test]
fn expand_all_and_collapse_all() {
    let root = repo("all-folders");
    fs::write(
        root.join("project-structure.toml"),
        "[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n",
    )
    .unwrap();
    let mut t = Tree::default();
    scan_wait(&mut t, &root);
    t.expand_all();
    let names: Vec<String> = t
        .rows()
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(
        names,
        vec![
            "docs",
            "  adr",
            "    0001-x.md",
            "  notes",
            "    a.md",
            "    b.md",
            "svc/orders/docs",
            "  design.md"
        ]
    );
    t.sel = 5;
    t.collapse_all();
    assert_eq!(t.rows().len(), 2, "every folder closes");
    assert_eq!((t.sel, t.scroll), (0, 0), "the selection goes to the top");
    t.structure = Some(load(&root).unwrap().unwrap());
    t.view = View::Structure;
    scan_wait(&mut t, &root);
    t.expand_all();
    let names: Vec<String> = t
        .rows()
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(
        names,
        vec!["Decisions", "  0001-x.md"],
        "a main material opens too"
    );
    t.collapse_all();
    assert_eq!(t.rows().len(), 1);
    let _ = fs::remove_dir_all(&root);
}

// FILES-17: the text view shows every folder, also an empty one or one without a text file.
#[test]
fn the_text_view_shows_every_folder() {
    let root = repo("folders");
    fs::create_dir_all(root.join("docs/empty")).unwrap();
    let mut t = tree(|t| {
        t.view = View::Text;
    });
    scan_wait(&mut t, &root);
    t.expand_all();
    let rows: Vec<String> = t
        .rows()
        .iter()
        .map(|r| r.rel.display().to_string())
        .collect();
    assert!(rows.iter().any(|r| r == "docs/empty"), "{rows:?}");
    t.view = View::Docs;
    scan_wait(&mut t, &root);
    t.expand_all();
    assert!(!t.rows().iter().any(|r| r.rel.ends_with("empty")));
    let _ = fs::remove_dir_all(&root);
}

// FILES-20: the text view shows every text file: code and config too, and no binary file.
#[test]
fn the_text_view_shows_every_text_file() {
    let root = repo("text");
    fs::write(
        root.join("svc/orders/Cargo.toml"),
        "[package]\nname = \"orders\"\n",
    )
    .unwrap();
    fs::write(
        root.join("svc/orders/logo.png"),
        [0x89u8, b'P', b'N', b'G', 0, 0, 1],
    )
    .unwrap();
    fs::write(root.join("Makefile"), "all:\n\techo hi\n").unwrap();
    let mut t = tree(|t| {
        t.view = View::Text;
    });
    scan_wait(&mut t, &root);
    let files: Vec<String> = t.files().iter().map(|p| p.display().to_string()).collect();
    for f in [
        "README.md",
        "Makefile",
        "svc/orders/Cargo.toml",
        "svc/orders/src/main.rs",
    ] {
        assert!(files.iter().any(|x| x == f), "{f}: {files:?}");
    }
    assert!(
        !files.iter().any(|x| x.ends_with("logo.png")),
        "no binary file: {files:?}"
    );
    assert!(
        !files.iter().any(|x| x.starts_with("build")),
        "git ignores it: {files:?}"
    );
    assert_eq!(t.filter_label(), "text files");
    let _ = fs::remove_dir_all(&root);
}

// STRUCT-15: one entry with more locations is one main material; the tree shows the files of all
// of them as one flat list.
#[test]
fn an_entry_with_more_paths_shows_its_files_as_one_flat_list() {
    let root = repo("group");
    fs::write(
        root.join(Structure::FILE),
        "[[entry]]\npath = [\"docs/adr\", \"svc/*/docs\", \"README.md\"]\nlabel = \"Decisions\"\nmain = true\n",
    )
    .unwrap();
    let mut t = tree(|t| {
        t.structure = Some(load(&root).unwrap().unwrap());
        t.view = View::Structure;
    });
    scan_wait(&mut t, &root);
    let names: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(names, vec!["Decisions"], "one row: {names:?}");
    t.reveal(Path::new("svc/orders/docs/design.md"));
    let names: Vec<String> = t
        .rows()
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(
        names,
        vec![
            "Decisions",
            "  README.md",
            "  docs/adr/0001-x.md",
            "  svc/orders/docs/design.md"
        ]
    );
    assert_eq!(t.rows()[t.sel].rel, Path::new("svc/orders/docs/design.md"));
    t.toggle(Path::new("docs/adr"));
    assert_eq!(t.rows().len(), 1, "the row closes the list");
    let _ = fs::remove_dir_all(&root);
}

/// A notes folder outside the repository, as in a notes repo, with one note.
fn notes_folder(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-notes-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("2026-11-13-idea.md"), "# Idea\n").unwrap();
    fs::write(d.join(".zendo-location.toml"), "root = \"x\"\n").unwrap();
    d
}

// FILES-25: while the notes repo is on, the structure view, or the docs view without main
// materials, shows the notes of the notes repo as a `notes` folder at the top.
#[test]
fn the_tree_shows_the_notes_of_the_notes_repo() {
    let root = repo("notes-repo");
    let notes = notes_folder("structure");
    fs::write(
        root.join("project-structure.toml"),
        "[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n",
    )
    .unwrap();
    let mut t = tree(|t| {
        t.structure = Some(load(&root).unwrap().unwrap());
        t.view = View::Structure;
        t.notes = Some(notes.clone());
    });
    scan_wait(&mut t, &root);
    assert_eq!(t.rows().len(), 2, "the notes folder starts closed");
    t.toggle(&notes);
    let rows = t.rows();
    let names: Vec<String> = rows
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.name))
        .collect();
    assert_eq!(names, vec!["notes", "  2026-11-13-idea.md", "Decisions"]);
    assert_eq!(rows[0].rel, notes);
    assert_eq!(
        root.join(&rows[1].rel),
        notes.join("2026-11-13-idea.md"),
        "opening the row opens the file in the notes repo"
    );
    t.toggle(&notes);
    assert_eq!(t.rows().len(), 2, "the notes folder closes");
    t.reveal(&notes.join("2026-11-13-idea.md"));
    assert_eq!(
        t.rows()[t.sel].rel,
        notes.join("2026-11-13-idea.md"),
        "reveal opens the notes folder"
    );
    t.next_view();
    scan_wait(&mut t, &root);
    assert!(
        !t.rows().iter().any(|r| r.rel.starts_with(&notes)),
        "the docs view has main materials elsewhere"
    );

    // Without main materials, the docs view shows the notes first.
    let _ = fs::remove_file(root.join("project-structure.toml"));
    let mut t = tree(|t| {
        t.notes = Some(notes.clone());
    });
    scan_wait(&mut t, &root);
    t.toggle(&notes);
    let rows = t.rows();
    assert_eq!(
        (rows[0].name.as_str(), rows[1].rel.clone()),
        ("notes", notes.join("2026-11-13-idea.md"))
    );
    t.view = View::Text;
    assert!(
        !t.rows().iter().any(|r| r.rel.starts_with(&notes)),
        "only the structure or the docs view"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

// FILES-79, ADR 0009, TICKET-1: the text view asks for a walk and does not wait for it; the tree
// takes the files when the answer comes, and only for the view that still shows.
#[test]
fn the_text_view_walks_off_the_ui_thread() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-text-walk-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
    fs::write(root.join("b.bin"), [0u8, 1, 2]).unwrap();
    let mut t = tree(|t| {
        t.view = View::Text;
    });
    let scan = t.scan(&root).expect("a scan to do");
    assert!(t.walking(), "the walk runs away from the tree");
    assert!(t.files().is_empty(), "the scan does not wait for the walk");
    assert_eq!(t.scan(&root), None, "the same scan runs already");
    assert!(t.scanned(perform(scan.clone()), Instant::now()));
    assert_eq!(
        t.files(),
        vec![PathBuf::from("src/a.rs")],
        "text files only"
    );
    assert!(!t.walking() && !t.stale());
    // The view changed while a walk ran: its answer is for a scan that the tree waits for no more.
    t.scanned = None;
    let old = t.scan(&root).expect("a scan to do");
    t.view = View::Docs;
    let docs = t.scan(&root).expect("the scan of the new view");
    assert!(
        !t.scanned(perform(old), Instant::now()),
        "an old answer is discarded"
    );
    assert!(t.scanned(perform(docs), Instant::now()));
    assert!(
        t.files().is_empty(),
        "the docs view has no markdown file here"
    );
    let _ = fs::remove_dir_all(&root);
}

// SESSIONS-23: agent session 0 has no worktree; agent session 1 has `.worktrees/1`.
#[test]
fn session_0_has_no_worktree() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-session-1-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    test_folder::make_repo(&root);
    for (n, git_dir) in [(1, "../../.git"), (2, "../../.git"), (3, "nowhere")] {
        fs::create_dir_all(root.join(format!(".worktrees/{n}"))).unwrap();
        fs::write(
            root.join(format!(".worktrees/{n}/.git")),
            format!("gitdir: {git_dir}\n"),
        )
        .unwrap();
    }
    assert_eq!(
        worktree_disk::of(&root, 3),
        None,
        "ZENDO-8: a `.git` file that names no git directory makes no worktree"
    );
    assert_eq!(
        worktree_disk::of(&root, 0),
        None,
        "session 0: the main checkout"
    );
    assert_eq!(
        worktree_disk::of(&root, 1),
        Some(PathBuf::from(".worktrees/1"))
    );
    assert_eq!(
        worktree_disk::of(&root, 2),
        Some(PathBuf::from(".worktrees/2"))
    );
    let _ = fs::remove_dir_all(&root);
}

// WRITE-24: no view of the tree lists a backup `name~~` of zendo: not in the repository, not in a
// worktree, not in the notes folder; the `name~` of another editor is a file of the user, and the
// text view lists it.
#[test]
fn the_tree_shows_no_backup_of_zendo() {
    let root = repo("backups");
    for f in [
        "docs/notes/a.md~~",
        "svc/orders/src/main.rs~~",
        ".worktrees/1/docs/w.md",
        ".worktrees/1/docs/w.md~~",
    ] {
        fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        fs::write(root.join(f), "# x\n").unwrap();
    }
    fs::write(root.join("docs/notes/a.md~"), "# emacs\n").unwrap();
    let wt = Some(PathBuf::from(".worktrees/1"));
    let wants = [
        Want::Under {
            under: root.clone(),
            text: true,
        },
        Want::Under {
            under: root.join("docs"),
            text: false,
        },
        Want::Text { worktree: None },
        Want::Text {
            worktree: wt.clone(),
        },
        Want::Worktree { worktree: wt },
    ];
    for want in wants {
        let found = perform(Scan {
            root: root.clone(),
            want: want.clone(),
            notes: Some(root.join("docs/notes")),
            named: Vec::new(),
        });
        let all: Vec<String> = found
            .files
            .iter()
            .chain(&found.notes_files)
            .map(|p| p.display().to_string())
            .collect();
        assert!(!all.iter().any(|f| f.ends_with("~~")), "{want:?}: {all:?}");
        assert!(!all.is_empty(), "{want:?} lists files");
    }
    let text = perform(Scan {
        root: root.clone(),
        want: Want::Text { worktree: None },
        notes: None,
        named: Vec::new(),
    });
    assert!(
        text.files.contains(&PathBuf::from("docs/notes/a.md~")),
        "{:?}",
        text.files
    );
    let _ = fs::remove_dir_all(&root);
}

/// BUDGET-1: the scan makes what the text and the worktree views need of the files, so that the
// tree makes nothing of them on the UI thread; the answer that a source compares holds none of it.
#[test]
fn the_scan_makes_what_the_view_needs() {
    let root = repo("made");
    for (view, worktree) in [
        (View::Text, None),
        (View::Worktree, Some(PathBuf::from("svc"))),
    ] {
        let mut t = tree(|t| {
            t.view = view;
            t.worktree = worktree;
        });
        scan_wait(&mut t, &root);
        let made = made_by_the_scan(&mut t);
        assert!(
            made.has_files,
            "{view:?}: the scan listed no file: {made:?}"
        );
        assert!(
            made.made_something,
            "{view:?}: the scan made nothing: {made:?}"
        );
        assert!(
            made.unchanged_by_make,
            "{view:?}: the tree made more on its own: {made:?}"
        );
        let scan = Scan {
            root: root.clone(),
            want: t.want(&root),
            notes: None,
            named: Vec::new(),
        };
        assert_eq!(
            answer(scan).made,
            Made::default(),
            "{view:?}: no made in the answer"
        );
    }
}
