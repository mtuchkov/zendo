use super::{Instant, Kind, Made, Path, PathBuf, Rc, Row, Scan, Structure, Tree, View, Want, worktree};
use crate::runtime::tree_git::{answer, perform};

fn repo(name: &str) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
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
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "# x\n").unwrap();
    }
    std::fs::write(d.join(".gitignore"), "build/\nnode_modules/\n").unwrap();
    d
}

// FILES-11: `/` in the file tree filters the files by name.
#[test]
fn find_filters_files_by_name() {
    let root = repo("find");
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.scan_wait(&root);
    t.find = Some("DES".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(rows, vec!["svc/orders/docs/design.md"]);
    t.find = Some("notes".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(rows, vec!["docs/notes/a.md", "docs/notes/b.md"], "a folder name matches too");
    t.find = Some("docs a".into());
    let rows: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(rows[0], "docs/notes/a.md", "a match in the file name comes first: {rows:?}");
    t.find = Some(Default::default());
    assert!(t.rows().iter().any(|r| r.kind != Kind::File), "an empty filter shows the tree");
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-1: the tree lists the markdown files of the repository, without the files that git
// ignores and the files in hidden folders.
#[test]
fn docs_filter_and_gitignore() {
    let root = repo("filter");
    let mut t = Tree::default();
    t.scan_wait(&root);
    let files: Vec<String> = t.files().iter().map(|p| p.display().to_string()).collect();
    assert_eq!(files, vec!["docs/adr/0001-x.md", "docs/notes/a.md", "docs/notes/b.md", "svc/orders/docs/design.md"]);
    t.view = View::Text;
    t.scan_wait(&root);
    assert!(t.files().iter().any(|p| p == Path::new("README.md")));
    assert!(!t.files().iter().any(|p| p.starts_with("build") || p.starts_with("node_modules")));
    assert!(!t.files().iter().any(|p| p.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.'))), "no file of a hidden folder: {:?}", t.files());
}

// FILES-2: the structure view shows the main materials in the order of the file.
#[test]
fn structure_view_lists_main_materials_in_file_order() {
    let root = repo("structure");
    std::fs::write(
        root.join("project-structure.toml"),
        "[[entry]]\npath = \"svc/orders/docs\"\nlabel = \"Orders\"\nmain = true\n\n[[entry]]\npath = \"README.md\"\nmain = true\n\n[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n\n[[entry]]\npath = \"docs/notes\"\nabout = \"not main\"\n",
    )
    .unwrap();
    let mut t = Tree { structure: Some(Structure::load(&root).unwrap().unwrap()), view: View::Structure, ..Tree::default() };
    t.scan_wait(&root);
    let names: Vec<String> = t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["Orders", "README.md", "Decisions"]);
    t.reveal(Path::new("docs/adr/0001-x.md"));
    let names: Vec<String> = t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["Orders", "README.md", "Decisions", "  0001-x.md"]);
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
        assert_eq!(View::from_name(gone), None, "the {gone} view is gone (FILES-4)");
    }
}

// FILES-5, FILES-6, FILES-56: the folders start closed; a folder that holds only one folder is
// one row; reveal opens the folders above a file.
#[test]
fn rows_join_single_folders_and_collapse() {
    let root = repo("rows");
    let mut t = Tree::default();
    t.scan_wait(&root);
    let names = |t: &Tree| -> Vec<String> { t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect() };
    assert_eq!(names(&t), vec!["docs", "svc/orders/docs"], "every folder starts closed");
    t.reveal(Path::new("docs/notes/b.md"));
    assert_eq!(names(&t), vec!["docs", "  adr", "  notes", "    a.md", "    b.md", "svc/orders/docs"]);
    assert_eq!(t.rows()[t.sel].rel, Path::new("docs/notes/b.md"));
    t.toggle(Path::new("docs"));
    assert_eq!(names(&t), vec!["docs", "svc/orders/docs"]);
    t.toggle(Path::new("svc/orders/docs"));
    assert_eq!(names(&t), vec!["docs", "svc/orders/docs", "  design.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-57: expand all opens every folder and main material; collapse all closes them.
#[test]
fn expand_all_and_collapse_all() {
    let root = repo("all-folders");
    std::fs::write(root.join("project-structure.toml"), "[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n").unwrap();
    let mut t = Tree::default();
    t.scan_wait(&root);
    t.expand_all();
    let names: Vec<String> = t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["docs", "  adr", "    0001-x.md", "  notes", "    a.md", "    b.md", "svc/orders/docs", "  design.md"]);
    t.sel = 5;
    t.collapse_all();
    assert_eq!(t.rows().len(), 2, "every folder closes");
    assert_eq!((t.sel, t.scroll), (0, 0), "the selection goes to the top");
    t.structure = Some(Structure::load(&root).unwrap().unwrap());
    t.view = View::Structure;
    t.scan_wait(&root);
    t.expand_all();
    let names: Vec<String> = t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["Decisions", "  0001-x.md"], "a main material opens too");
    t.collapse_all();
    assert_eq!(t.rows().len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-17: the text view shows every folder, also an empty one or one without a text file.
#[test]
fn the_text_view_shows_every_folder() {
    let root = repo("folders");
    std::fs::create_dir_all(root.join("docs/empty")).unwrap();
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.scan_wait(&root);
    t.expand_all();
    let rows: Vec<String> = t.rows().iter().map(|r| r.rel.display().to_string()).collect();
    assert!(rows.iter().any(|r| r == "docs/empty"), "{rows:?}");
    t.view = View::Docs;
    t.scan_wait(&root);
    t.expand_all();
    assert!(!t.rows().iter().any(|r| r.rel.ends_with("empty")));
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-20: the text view shows every text file: code and config too, and no binary file.
#[test]
fn the_text_view_shows_every_text_file() {
    let root = repo("text");
    std::fs::write(root.join("svc/orders/Cargo.toml"), "[package]\nname = \"orders\"\n").unwrap();
    std::fs::write(root.join("svc/orders/logo.png"), [0x89u8, b'P', b'N', b'G', 0, 0, 1]).unwrap();
    std::fs::write(root.join("Makefile"), "all:\n\techo hi\n").unwrap();
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.scan_wait(&root);
    let files: Vec<String> = t.files().iter().map(|p| p.display().to_string()).collect();
    for f in ["README.md", "Makefile", "svc/orders/Cargo.toml", "svc/orders/src/main.rs"] {
        assert!(files.iter().any(|x| x == f), "{f}: {files:?}");
    }
    assert!(!files.iter().any(|x| x.ends_with("logo.png")), "no binary file: {files:?}");
    assert!(!files.iter().any(|x| x.starts_with("build")), "git ignores it: {files:?}");
    assert_eq!(t.filter_label(), "text files");
    let _ = std::fs::remove_dir_all(&root);
}

// STRUCT-15: one entry with more locations is one main material; the tree shows the files of all
// of them as one flat list.
#[test]
fn an_entry_with_more_paths_shows_its_files_as_one_flat_list() {
    let root = repo("group");
    std::fs::write(
        root.join(crate::docs::structure::FILE),
        "[[entry]]\npath = [\"docs/adr\", \"svc/*/docs\", \"README.md\"]\nlabel = \"Decisions\"\nmain = true\n",
    )
    .unwrap();
    let mut t = Tree { structure: Some(Structure::load(&root).unwrap().unwrap()), view: View::Structure, ..Tree::default() };
    t.scan_wait(&root);
    let names: Vec<String> = t.rows().iter().map(|r| r.name.clone()).collect();
    assert_eq!(names, vec!["Decisions"], "one row: {names:?}");
    t.reveal(Path::new("svc/orders/docs/design.md"));
    let names: Vec<String> = t.rows().iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["Decisions", "  README.md", "  docs/adr/0001-x.md", "  svc/orders/docs/design.md"]);
    assert_eq!(t.rows()[t.sel].rel, Path::new("svc/orders/docs/design.md"));
    t.toggle(Path::new("docs/adr"));
    assert_eq!(t.rows().len(), 1, "the row closes the list");
    let _ = std::fs::remove_dir_all(&root);
}

/// A notes folder outside the repository, as in a notes repo, with one note.
fn notes_folder(name: &str) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-notes-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("2026-11-13-idea.md"), "# Idea\n").unwrap();
    std::fs::write(d.join(".zendo-location.toml"), "root = \"x\"\n").unwrap();
    d
}

// FILES-25: while the notes repo is on, the structure view, or the docs view without main
// materials, shows the notes of the notes repo as a `notes` folder at the top.
#[test]
fn the_tree_shows_the_notes_of_the_notes_repo() {
    let root = repo("notes-repo");
    let notes = notes_folder("structure");
    std::fs::write(root.join("project-structure.toml"), "[[entry]]\npath = \"docs/adr\"\nlabel = \"Decisions\"\nmain = true\n").unwrap();
    let mut t = Tree { structure: Some(Structure::load(&root).unwrap().unwrap()), view: View::Structure, notes: Some(notes.clone()), ..Tree::default() };
    t.scan_wait(&root);
    assert_eq!(t.rows().len(), 2, "the notes folder starts closed");
    t.toggle(&notes);
    let rows = t.rows();
    let names: Vec<String> = rows.iter().map(|r| format!("{}{}", "  ".repeat(r.depth), r.name)).collect();
    assert_eq!(names, vec!["notes", "  2026-11-13-idea.md", "Decisions"]);
    assert_eq!(rows[0].rel, notes);
    assert_eq!(root.join(&rows[1].rel), notes.join("2026-11-13-idea.md"), "opening the row opens the file in the notes repo");
    t.toggle(&notes);
    assert_eq!(t.rows().len(), 2, "the notes folder closes");
    t.reveal(&notes.join("2026-11-13-idea.md"));
    assert_eq!(t.rows()[t.sel].rel, notes.join("2026-11-13-idea.md"), "reveal opens the notes folder");
    t.next_view();
    t.scan_wait(&root);
    assert!(!t.rows().iter().any(|r| r.rel.starts_with(&notes)), "the docs view has main materials elsewhere");

    // Without main materials, the docs view shows the notes first.
    let _ = std::fs::remove_file(root.join("project-structure.toml"));
    let mut t = Tree { notes: Some(notes.clone()), ..Tree::default() };
    t.scan_wait(&root);
    t.toggle(&notes);
    let rows = t.rows();
    assert_eq!((rows[0].name.as_str(), rows[1].rel.clone()), ("notes", notes.join("2026-11-13-idea.md")));
    t.view = View::Text;
    assert!(!t.rows().iter().any(|r| r.rel.starts_with(&notes)), "only the structure or the docs view");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&notes);
}

// FILES-4, FILES-31: the two worktree views come after text, and only while the session has a
// worktree; the notes view comes last.
#[test]
fn the_worktree_views_follow_text_only_with_a_worktree() {
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.next_view();
    assert_eq!(t.view, View::Notes, "no worktree: v skips both worktree views");
    t.view = View::Text;
    t.worktree = Some(PathBuf::from(".worktrees/1"));
    t.next_view();
    assert_eq!(t.view, View::Worktree);
    t.next_view();
    assert_eq!(t.view, View::WorktreeChanged);
    t.next_view();
    assert_eq!(t.view, View::Notes);
    t.next_view();
    assert_eq!(t.view, View::Docs);
    for v in [View::Worktree, View::WorktreeChanged, View::Notes] {
        assert_eq!(View::from_name(v.name()), Some(v), "the view is kept by its name (FILES-10)");
    }
}

// FILES-34: the top line shows the path in the worktree; the head of the note names the worktree.
#[test]
fn a_worktree_path_names_its_worktree() {
    assert_eq!(worktree::in_worktree(".worktrees/3/src/main.rs"), "src/main.rs");
    assert_eq!(worktree::in_worktree("docs/zendo/files/files.md"), "docs/zendo/files/files.md");
    assert_eq!(worktree::split(".worktrees/12/a/b.md"), Some((".worktrees/12", "a/b.md")));
    assert_eq!(worktree::split(".worktrees/12"), None);
}

// FILES-79, ADR 0009, TICKET-1: the text view asks for a walk and does not wait for it; the tree
// takes the files when the answer comes, and only for the view that still shows.
#[test]
fn the_text_view_walks_off_the_ui_thread() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-text-walk-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(root.join("b.bin"), [0u8, 1, 2]).unwrap();
    let mut t = Tree { view: View::Text, ..Default::default() };
    let scan = t.scan(&root).expect("a scan to do");
    assert!(t.walking(), "the walk runs away from the tree");
    assert!(t.files().is_empty(), "the scan does not wait for the walk");
    assert_eq!(t.scan(&root), None, "the same scan runs already");
    assert!(t.scanned(perform(scan.clone()), Instant::now()));
    assert_eq!(t.files(), vec![PathBuf::from("src/a.rs")], "text files only");
    assert!(!t.walking() && !t.stale());
    // The view changed while a walk ran: its answer is for a scan that the tree waits for no more.
    t.scanned = None;
    let old = t.scan(&root).expect("a scan to do");
    t.view = View::Docs;
    let docs = t.scan(&root).expect("the scan of the new view");
    assert!(!t.scanned(perform(old), Instant::now()), "an old answer is discarded");
    assert!(t.scanned(perform(docs), Instant::now()));
    assert!(t.files().is_empty(), "the docs view has no markdown file here");
    let _ = std::fs::remove_dir_all(&root);
}

// SESSIONS-23: agent session 0 has no worktree; agent session 1 has `.worktrees/1`.
#[test]
fn session_0_has_no_worktree() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-session-1-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    crate::repo::tests::make_repo(&root);
    for (n, git_dir) in [(1, "../../.git"), (2, "../../.git"), (3, "nowhere")] {
        std::fs::create_dir_all(root.join(format!(".worktrees/{n}"))).unwrap();
        std::fs::write(root.join(format!(".worktrees/{n}/.git")), format!("gitdir: {git_dir}\n")).unwrap();
    }
    assert_eq!(worktree::of(&root, 3), None, "ZENDO-8: a `.git` file that names no git directory makes no worktree");
    assert_eq!(worktree::of(&root, 0), None, "session 0: the main checkout");
    assert_eq!(worktree::of(&root, 1), Some(PathBuf::from(".worktrees/1")));
    assert_eq!(worktree::of(&root, 2), Some(PathBuf::from(".worktrees/2")));
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-87: a file that zendo moved twice pairs its first and its last place; a move back to the
// first place is no move (the review of W1, W1-2).
#[test]
fn the_moves_of_zendo_follow_a_file() {
    let mut t = Tree::default();
    let p = |s: &str| PathBuf::from(s);
    t.moved_here(p("b.md"), p("c.md"));
    t.moved_here(p("c.md"), p("d.md"));
    assert_eq!(t.own_moves(), [(p("b.md"), p("d.md"))]);
    t.moved_here(p("d.md"), p("b.md"));
    assert!(t.own_moves().is_empty(), "back at its first place");
}

// FILES-87: a move of zendo goes from the state when git no longer lists its places; not on an error
// of git, not in the view of the main checkout for a worktree, and not on the first answer after the
// move (the review of W1, W1-10).
#[test]
fn a_move_of_zendo_goes_only_when_git_no_longer_lists_it() {
    let p = |s: &str| PathBuf::from(s);
    let (wt, mv) = (p(".worktrees/1"), (p(".worktrees/1/b.md"), p(".worktrees/1/c.md")));
    let mut t = Tree::default();
    t.moved_here(mv.0.clone(), mv.1.clone());
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert_eq!(t.own_moves(), std::slice::from_ref(&mv), "a scan that started before the move");
    t.take_changes(wt.clone(), Err("git failed".into()));
    assert_eq!(t.own_moves(), std::slice::from_ref(&mv), "an error of git");
    t.take_changes(p(""), Ok(Vec::new()));
    assert_eq!(t.own_moves(), std::slice::from_ref(&mv), "the main checkout does not list the worktrees");
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert!(t.own_moves().is_empty(), "git lists neither place");
    // The answers for worktree 1 leave the moves of the main checkout and of worktree 2.
    let (main, other) = ((p("docs/a.md"), p("docs/b.md")), (p(".worktrees/2/x.md"), p(".worktrees/2/y.md")));
    t.set_own_moves(vec![main.clone(), other.clone(), mv]);
    t.take_changes(wt.clone(), Ok(Vec::new()));
    t.take_changes(wt, Ok(Vec::new()));
    assert_eq!(t.own_moves(), [main, other], "the moves of other folders stay");
}

// FILES-87: a move stays fresh until an answer for its own folder: an answer for the main checkout
// or for another worktree does not count (the review of W1, W1-10).
#[test]
fn a_move_stays_fresh_until_an_answer_for_its_folder() {
    let p = |s: &str| PathBuf::from(s);
    let (wt, mv) = (p(".worktrees/1"), (p(".worktrees/1/b.md"), p(".worktrees/1/c.md")));
    let mut t = Tree::default();
    t.moved_here(mv.0.clone(), mv.1.clone());
    t.take_changes(p(""), Ok(Vec::new()));
    t.take_changes(p(".worktrees/2"), Ok(Vec::new()));
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert_eq!(t.own_moves(), std::slice::from_ref(&mv), "the first answer for its folder keeps it");
    t.take_changes(wt, Ok(Vec::new()));
    assert!(t.own_moves().is_empty(), "the next one does not");
}

// WRITE-24: no view of the tree lists a backup `name~~` of zendo: not in the repository, not in a
// worktree, not in the notes folder; the `name~` of another editor is a file of the user, and the
// text view lists it.
#[test]
fn the_tree_shows_no_backup_of_zendo() {
    let root = repo("backups");
    for f in ["docs/notes/a.md~~", "svc/orders/src/main.rs~~", ".worktrees/1/docs/w.md", ".worktrees/1/docs/w.md~~"] {
        std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        std::fs::write(root.join(f), "# x\n").unwrap();
    }
    std::fs::write(root.join("docs/notes/a.md~"), "# emacs\n").unwrap();
    let wt = Some(PathBuf::from(".worktrees/1"));
    let wants = [
        Want::Under { under: root.clone(), text: true },
        Want::Under { under: root.join("docs"), text: false },
        Want::Text { worktree: None },
        Want::Text { worktree: wt.clone() },
        Want::Worktree { worktree: wt },
    ];
    for want in wants {
        let found = perform(Scan { root: root.clone(), want: want.clone(), notes: Some(root.join("docs/notes")), named: Vec::new() });
        let all: Vec<String> = found.files.iter().chain(&found.notes_files).map(|p| p.display().to_string()).collect();
        assert!(!all.iter().any(|f| f.ends_with("~~")), "{want:?}: {all:?}");
        assert!(!all.is_empty(), "{want:?} lists files");
    }
    let text = perform(Scan { root: root.clone(), want: Want::Text { worktree: None }, notes: None, named: Vec::new() });
    assert!(text.files.contains(&PathBuf::from("docs/notes/a.md~")), "{:?}", text.files);
    let _ = std::fs::remove_dir_all(&root);
}

// BUDGET-1, MODEL-3: the frames share the rows that `update` made while nothing that they are made
// of changes.
#[test]
fn the_rows_stay_while_nothing_changes() {
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.listing.set(vec!["a/b.rs".into(), "c.md".into()], vec!["a".into()]);
    t.settle();
    let first = t.rows();
    assert!(Rc::ptr_eq(&first, &t.rows()), "the same rows");
    t.expand_all();
    t.settle();
    let open = t.rows();
    assert!(!Rc::ptr_eq(&first, &open) && open.len() == 3, "all folders open: {open:?}");
    assert!(Rc::ptr_eq(&open, &t.rows()), "the same rows again");
}

/// A change of the tree, with what it changes.
type Change = (&'static str, fn(&mut Tree));

// BUDGET-1, FILES-4, FILES-5, FILES-11, FILES-25, FILES-26, FILES-67: after a change of each
// thing that the rows are made of, the rows are the ones that a new make gives.
#[test]
fn each_change_shows_in_the_rows() {
    let mut t = Tree { view: View::Text, ..Default::default() };
    let same = |t: &Tree, what: &str| assert_eq!(*t.rows(), *t.make_rows(), "after a change of {what}");
    let changes: [Change; 17] = [
        ("the files", |t| t.listing.set(vec!["docs/a.md".into(), "wt/x.md".into(), "b.rs".into()], vec!["docs".into(), "wt".into()])),
        ("the open folders", |t| _ = t.opened.insert("docs".into())),
        ("the filter", |t| t.find = Some("b".into())),
        ("the [.*] of the filter", |t| t.find_regex = true),
        ("the end of the filter", |t| t.find = None),
        ("the structure", |t| t.structure = Some(toml::from_str("[[entry]]\npath = \"docs\"\nmain = true\n").unwrap())),
        ("the view", |t| t.view = View::Structure),
        ("the named files", |t| _ = t.named_files.insert("docs".into())),
        ("the notes folder", |t| t.notes = Some("/n".into())),
        ("the open notes folder", |t| _ = t.opened.insert("/n".into())),
        ("the notes files", |t| t.notes_files = vec!["x.md".into()]),
        ("the worktree view", |t| t.view = View::Worktree),
        ("the worktree", |t| t.worktree = Some("wt".into())),
        ("the changed view", |t| (t.view, t.worktree) = (View::WorktreeChanged, None)),
        ("the main checkout", |t| t.main_checkout = true),
        ("the notes view", |t| t.view = View::Notes),
        ("the rows of the notes view", |t| t.notes_view = vec![Row { rel: "n.md".into(), name: "n".into(), depth: 0, kind: Kind::File, section: false }]),
    ];
    for (what, change) in changes {
        t.settle();
        change(&mut t);
        same(&t, what);
        t.settle();
        same(&t, what);
    }
}

// BUDGET-1: the scan makes what the text and the worktree views need of the files, so that the
// tree makes nothing of them on the UI thread; the answer that a source compares holds none of it.
#[test]
fn the_scan_makes_what_the_view_needs() {
    let root = repo("made");
    for (view, worktree) in [(View::Text, None), (View::Worktree, Some(PathBuf::from("svc")))] {
        let mut t = Tree { view, worktree, ..Default::default() };
        t.scan_wait(&root);
        assert!(!t.listing.files().is_empty(), "{view:?}");
        let made = t.listing.made().clone();
        assert_ne!(made, Made::default(), "{view:?}");
        t.listing.make(t.need());
        assert_eq!(*t.listing.made(), made, "{view:?}: the scan made all that the view needs");
        let scan = Scan { root: root.clone(), want: t.want(&root), notes: None, named: Vec::new() };
        assert_eq!(answer(scan).made, Made::default(), "{view:?}: no made in the answer");
    }
}

// BUDGET-1: the structure view without main materials shows the docs tree: it needs the tree of
// the files and the folders.
#[test]
fn a_structure_without_main_materials_needs_the_full_tree() {
    let t = Tree { view: View::Structure, structure: Some(toml::from_str("[[entry]]\npath = \"docs\"\n").unwrap()), ..Default::default() };
    assert!(t.need().full && !t.need().bare);
    let t = Tree { view: View::Structure, structure: Some(toml::from_str("[[entry]]\npath = \"docs\"\nmain = true\n").unwrap()), ..Default::default() };
    assert!(t.need().bare && !t.need().full);
}

// BUDGET-1: a reveal of a file whose folders are open already makes no new rows.
#[test]
fn a_reveal_in_open_folders_keeps_the_rows() {
    let mut t = Tree { view: View::Text, ..Default::default() };
    t.listing.set(vec!["a/b.rs".into(), "a/c/d.rs".into()], vec!["a".into(), "a/c".into()]);
    t.expand_all();
    t.settle();
    let open = t.rows();
    t.reveal(Path::new("a/c/d.rs"));
    t.settle();
    assert!(Rc::ptr_eq(&open, &t.rows()), "the same rows");
    t.toggle(Path::new("a/c"));
    t.settle();
    assert!(!Rc::ptr_eq(&open, &t.rows()), "a closed folder makes new rows");
}
