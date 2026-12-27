//! The file tree alone, with no other component (COMP-4).
use super::{Cmd, FileTree, FilterKey, Msg, News, Note, Open, Out, PathBuf, Picked};
use crate::core::docs::fake_disk;
use crate::core::shared::disk::StructureNow;
use crate::core::shared::structure::Structure;
use crate::core::shared::tree::View;
use crate::core::shared::tree::{self, Made, Scanned, Want};
use crate::keys;
use crate::keys::{KeyEvent, KeyModifiers};
use crate::keys::{ListAct, PaneAct, TreeAct};
use crate::text::field::Typed;
use std::path::Path;
use std::time::Duration;
use zendo_test_support::testing;

/// The files and the folders under `dir`, relative to `root`, without the hidden ones, as the walk
/// of the runtime lists them for a repository with no ignore file. `runtime::docs::tree_tests`
/// scans the same fixtures with the walk of the runtime and checks the same lists, so the two stay
/// equal.
fn walked(root: &Path, dir: &Path, found: &mut (Vec<PathBuf>, Vec<PathBuf>)) {
    let mut entries = fake_disk::read_dir(dir).unwrap();
    entries.sort();
    for path in entries {
        let rel = path.strip_prefix(root).unwrap().to_path_buf();
        if rel
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        {
            continue;
        }
        if fake_disk::is_dir(&path) {
            found.1.push(rel);
            walked(root, &path, found);
        } else {
            found.0.push(rel);
        }
    }
}

/// Scan the tree and give it the answer at once, from the folder, with no runtime (FILES-79).
fn scan_wait(f: &mut FileTree, root: &Path) {
    let Some(scan) = f.tree.scan(root) else {
        return;
    };
    let mut found = (Vec::new(), Vec::new());
    walked(root, root, &mut found);
    let (files, dirs) = found;
    let text = matches!(scan.want, Want::Text { .. });
    let files: Vec<PathBuf> = files
        .into_iter()
        .filter(|f| text || f.extension().is_some_and(|x| x == "md"))
        .collect();
    let made = if text {
        Made::text(&files, &dirs)
    } else {
        Made::default()
    };
    let answer = Scanned {
        scan,
        files,
        dirs,
        notes_files: Vec::new(),
        named_files: Vec::new(),
        changes: None,
        made,
        against: None,
    };
    f.tree.scanned(answer, testing::now());
}

/// A message of the tree, at the time of now.
fn up(f: &mut FileTree, msg: Msg) -> Vec<Out> {
    f.update(msg, testing::now())
}

// COMP-4, FILES-73: a view that the user picks, or the next one, is the name that the
// state keeps; a key that only moves in the tree is used, another one goes back to the parent.
#[test]
fn the_tree_changes_by_its_messages() {
    let mut f = FileTree::default();
    assert!(
        matches!(&up(&mut f, Msg::ShowView(View::Notes))[..], [Out::View(name), Out::Shown] if *name == View::Notes.name())
    );
    assert!(
        matches!(&up(&mut f, Msg::NextView)[..], [Out::View(name)] if *name != View::Notes.name())
    );
    assert!(
        up(&mut f, Msg::Key(TreeAct::Down)).is_empty(),
        "a move in the tree"
    );
    assert!(matches!(
        &up(&mut f, Msg::Key(TreeAct::Close))[..],
        [Out::Unused]
    ));
    assert!(up(&mut f, Msg::Activate).is_empty(), "no row");
}

// COMP-4, FILES-11: the name filter of the tree opens with its key and closes by its message.
#[test]
fn the_name_filter_closes_by_its_message() {
    let mut f = FileTree::default();
    up(&mut f, Msg::Key(TreeAct::Search));
    assert!(f.tree.find.is_some());
    up(&mut f, Msg::CloseFilter);
    assert!(f.tree.find.is_none());
}

// FILES-93: a new base asks for the scan of the changes against it at once, so that the view reads
// them and shows no list of the old base before the next tick.
#[test]
fn a_new_base_asks_for_its_scan_at_once() {
    let mut f = FileTree::default();
    up(
        &mut f,
        Msg::Scan {
            root: "/r".into(),
            notes: None,
            worktree: Some(".worktrees/1".into()),
            main: false,
        },
    );
    up(&mut f, Msg::ShowView(View::WorktreeChanged));
    let out = up(
        &mut f,
        Msg::SetBase {
            dir: ".worktrees/1".into(),
            name: "refs/heads/topic".into(),
        },
    );
    let want = tree::Want::Changes {
        worktree: ".worktrees/1".into(),
        base: Some("refs/heads/topic".into()),
    };
    assert!(
        matches!(&out[..], [Out::BaseSet { worktree: true }, Out::Do(Cmd::ScanTree(scan))] if scan.want == want),
        "{out:?}"
    );
    assert!(f.tree.scanning());
    assert_eq!(f.tree.shown_base(), Some("topic"));
}

/// A repository with two notes in `docs/` of the disk in memory, scanned in the text view; an
/// earlier test on the thread leaves nothing.
fn repo(name: &str) -> (PathBuf, FileTree) {
    let root = PathBuf::from(format!("/zendo-tree-msg-{name}"));
    fake_disk::remove_dir_all(&root);
    fake_disk::create_dir_all(root.join("docs")).unwrap();
    fake_disk::write(root.join("docs/a.md"), "# A\n").unwrap();
    fake_disk::write(root.join("docs/b.md"), "# B\n").unwrap();
    let mut f = FileTree::default();
    f.set_view(View::Text);
    scan_wait(&mut f, &root);
    (root, f)
}

// COMP-3, COMP-4, FILES-15, FILES-37, FILES-69: a key that acts on the selected file tells the
// file, so that the parent reads no row of the tree; `n` writes a note only in the Notes view.
#[test]
fn a_key_on_the_selected_file_tells_the_file() {
    let (root, mut f) = repo("keys");
    up(&mut f, Msg::Reveal("docs/a.md".into()));
    for (key, what) in [
        (TreeAct::Delete, 'd'),
        (TreeAct::Rename, 'r'),
        (TreeAct::Move, 'm'),
    ] {
        assert!(
            matches!(&up(&mut f, Msg::Key(key))[..], [Out::File { rel: Some(rel), what: said }] if rel == Path::new("docs/a.md") && *said == what),
            "{key:?}"
        );
    }
    assert!(
        matches!(&up(&mut f, Msg::Key(TreeAct::AddToChat))[..], [Out::Attach(Some(rel))] if rel == Path::new("docs/a.md"))
    );
    assert!(
        up(&mut f, Msg::Key(TreeAct::NewNote)).is_empty(),
        "no note outside the Notes view"
    );
    up(&mut f, Msg::ShowView(View::Notes));
    assert!(matches!(
        &up(&mut f, Msg::Key(TreeAct::NewNote))[..],
        [Out::NewNote]
    ));
    assert!(
        matches!(
            &up(&mut f, Msg::Key(TreeAct::AddToChat))[..],
            [Out::Attach(None)]
        ),
        "no file selected"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-126: `delete` on a selected folder tells the folder; a rename or a move of a folder
// tells no file, as before.
#[test]
fn delete_on_the_selected_folder_tells_the_folder() {
    let (root, mut f) = repo("folder-keys");
    up(&mut f, Msg::Reveal("docs".into()));
    assert!(
        matches!(&up(&mut f, Msg::Key(TreeAct::Delete))[..], [Out::File { rel: Some(rel), what: 'D' }] if rel == Path::new("docs")),
        "delete on the folder"
    );
    for (key, what) in [(TreeAct::Rename, 'r'), (TreeAct::Move, 'm')] {
        assert!(
            matches!(&up(&mut f, Msg::Key(key))[..], [Out::File { rel: None, what: said }] if *said == what),
            "{key:?}"
        );
    }
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-126: a section row of the structure view is a material, not the folder that its
// path names: `delete` on it tells no folder.
#[test]
fn delete_on_a_section_row_tells_no_folder() {
    let (root, mut f) = repo("folder-section");
    let file = root.join(Structure::FILE);
    let entry = "[[entry]]\npath = \"docs\"\nlabel = \"Docs\"\nmain = true\n";
    fake_disk::write(&file, entry).unwrap();
    let news = News::Structure(Box::new(structure_now(&root)));
    up(&mut f, Msg::News(news));
    let saved = "structure".into();
    up(&mut f, Msg::ApplyView { saved, all: false });
    scan_wait(&mut f, &root);
    let at = f
        .view()
        .rows
        .iter()
        .position(|row| row.section && matches!(row.kind, tree::Kind::Dir { .. }))
        .expect("the section row of the docs");
    up(&mut f, Msg::SelectRow(at));
    let said = up(&mut f, Msg::Key(TreeAct::Delete));
    let no_folder = matches!(
        &said[..],
        [Out::File {
            rel: None,
            what: 'd'
        }]
    );
    assert!(no_folder, "no folder of a section row: {said:?}");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-86: the button of a move selects the place that it leads to and opens its file;
// the old place of a move is a deleted file, which only shows.
#[test]
fn the_button_of_a_move_selects_its_place_and_opens_it() {
    let (root, mut f) = repo("go-to");
    assert!(
        matches!(&up(&mut f, Msg::GoTo("docs/b.md".into()))[..], [Out::Open(rel)] if rel == Path::new("docs/b.md"))
    );
    f.tree.deleted.insert("docs/a.md".into());
    assert!(
        up(&mut f, Msg::GoTo("docs/a.md".into())).is_empty(),
        "a deleted file does not open"
    );
    assert_eq!(
        f.tree_file().as_deref(),
        Some(Path::new("docs/a.md")),
        "its row is selected"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-4, FILES-29, FILES-93, FILES-100: the recap reads the changes of the worktree that a
// worktree view lists, against its chosen base; the tree tells the chosen base of a checkout, and
// names it (FILES-96, FILES-97).
#[test]
fn the_recap_asks_for_the_worktree_of_the_view_with_its_base() {
    let mut f = FileTree::default();
    let wt = PathBuf::from(".worktrees/1");
    up(
        &mut f,
        Msg::Scan {
            root: "/r".into(),
            notes: None,
            worktree: Some(wt.clone()),
            main: false,
        },
    );
    assert!(f.recap().is_none(), "no worktree view");
    up(&mut f, Msg::ShowView(View::WorktreeChanged));
    assert!(matches!(f.recap(), Some((at, None, name)) if at == wt && name == "main"));
    assert!(matches!(
        &up(
            &mut f,
            Msg::SetBase {
                dir: wt.clone(),
                name: "refs/heads/topic".into()
            }
        )[..],
        [Out::BaseSet { worktree: true }, Out::Do(Cmd::ScanTree(_))]
    ));
    assert!(
        matches!(
            &up(
                &mut f,
                Msg::SetBase {
                    dir: "".into(),
                    name: "refs/heads/topic".into()
                }
            )[..],
            [Out::BaseSet { worktree: false }]
        ),
        "the base of the main checkout"
    );
    assert!(
        matches!(f.recap(), Some((_, Some(base), name)) if base == "refs/heads/topic" && name == "topic")
    );
    assert!(matches!(f.base_of(&wt), Some(base) if base == "refs/heads/topic"));
    assert!(f.base_of(Path::new(".worktrees/2")).is_none());
    assert_eq!(
        (f.base_name(&wt), f.base_name(Path::new(".worktrees/2"))),
        (Some("topic".to_string()), None),
        "the name of the base of a checkout, for the delta (FILES-96, FILES-97)"
    );
}

// COMP-4, FILES-87: the tree gives the moves of zendo for the state; a tree that was never filled
// is stale until its scan comes.
#[test]
fn the_tree_tells_its_moves_and_whether_it_is_stale() {
    let mut f = FileTree::default();
    let moves = vec![(PathBuf::from("docs/a.md"), PathBuf::from("docs/c.md"))];
    up(&mut f, Msg::OwnMoves(moves.clone()));
    assert_eq!(f.own_moves(), moves);
    assert!(f.stale());
    let (root, f) = repo("stale");
    assert!(!f.stale(), "a filled tree");
    fake_disk::remove_dir_all(&root);
}

// VIEW-1, COMP-2, FILES-11, FILES-74, FILES-82: the view gives what the screen draws as data: the rows, the
// selection and its file, the view, the name filter, the hint of the strip.
#[test]
fn the_view_gives_what_the_screen_draws() {
    let (root, mut f) = repo("view");
    up(&mut f, Msg::Reveal("docs/b.md".into()));
    let view = f.view();
    assert_eq!(
        (view.view, view.file.as_deref()),
        (View::Text, Some(Path::new("docs/b.md")))
    );
    assert_eq!(
        view.rows.get(view.sel).map(|r| r.rel.clone()),
        Some(PathBuf::from("docs/b.md"))
    );
    assert!(view.filter.is_none() && view.hint_until.is_none() && !view.stale);
    assert!(
        view.extensions
            && !view.worktree_view
            && view.changes_shown.is_none()
            && view.project.is_none(),
        "the text view"
    );
    assert!(
        !view.views.iter().any(|(v, _)| v.is_worktree()),
        "no worktree views"
    );
    f.set_main_checkout(true);
    assert!(
        f.view().views.contains(&(View::Worktree, false)),
        "the main checkout has no worktree view (FILES-82)"
    );
    // MSG-3: the hint of the strip shows 2.5 s from the time that came with the message.
    let now = testing::now() + Duration::from_secs(60);
    f.update(Msg::NextView, now);
    up(&mut f, Msg::Key(TreeAct::Search));
    let view = f.view();
    assert!(view.filter.is_some_and(|q| q.is_empty()));
    assert_eq!(view.hint_until, Some(now + Duration::from_millis(2500)));
    fake_disk::remove_dir_all(&root);
}

/// The key of `code`, with no modifier.
fn key(code: keys::KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// The action of a key in its pane of the default keymap.
fn action_of<A: PaneAct>(k: KeyEvent) -> Option<A> {
    keys::Keymap::defaults().get(&k)
}

/// The open document `rel` of the repository `root`.
fn open(root: &Path, rel: &str) -> Open {
    let place = rel.strip_prefix(".worktrees/1/").map(PathBuf::from);
    Open {
        path: root.join(rel),
        rel: rel.into(),
        place,
    }
}

// ADR 0008, FILES-11: the keys that only move in the tree are done in the tree; the others are
// not. The name filter takes its text, and enter opens its match.
#[test]
fn the_tree_moves_and_filters_alone() {
    use crate::keys::KeyCode;
    let (root, mut f) = repo("moves");
    f.reveal(Path::new("docs/a.md"));
    let at = f.tree.sel;
    assert!(f.key_tree(TreeAct::of("down").unwrap()) && f.tree.sel == at + 1);
    assert!(
        f.key_tree(TreeAct::of("up").unwrap())
            && f.key_tree(TreeAct::of("top").unwrap())
            && f.tree.sel == 0
    );
    assert!(
        !f.key_tree(TreeAct::of("delete").unwrap()) && !f.key_tree(TreeAct::of("open").unwrap()),
        "the parent does these"
    );
    assert!(f.key_tree(TreeAct::of("search").unwrap()) && f.tree.find.as_deref() == Some(""));
    for c in "b.md".chars() {
        let typed = up(
            &mut f,
            Msg::FilterKey {
                act: None,
                key: key(KeyCode::Char(c)),
            },
        );
        assert!(
            matches!(&typed[..], [Out::Typed(Typed::Changed)]),
            "{typed:?}"
        );
    }
    assert_eq!(f.tree.find.as_deref(), Some("b.md"));
    assert!(
        matches!(f.key_filter(key(KeyCode::Enter), action_of::<ListAct>(key(KeyCode::Enter))), FilterKey::Open(rel) if rel == Path::new("docs/b.md"))
    );
    assert!(
        f.tree.find.is_none() && up(&mut f, Msg::FilterPaste("x".into())).is_empty(),
        "no filter takes the paste"
    );
    f.reveal(Path::new("docs/b.md"));
    assert_eq!(f.activate(), Picked::File("docs/b.md".into()));
    fake_disk::remove_dir_all(&root);
}

// ADR 0008, FILES-89, FILES-90: the tree scans and fits by its messages: the wheel scrolls the
// rows alone, a new selection shows again; the next view starts from its first row.
#[test]
fn the_tree_scans_and_fits_alone() {
    let (root, mut f) = repo("fits");
    up(&mut f, Msg::ScanAgain);
    assert!(f.stale(), "the next tick fills it again");
    scan_wait(&mut f, &root);
    assert!(!f.stale() && !f.view().rows.is_empty());
    up(&mut f, Msg::Reveal("docs/b.md".into()));
    assert_eq!(f.view().file.as_deref(), Some(Path::new("docs/b.md")));
    up(&mut f, Msg::SelectRow(0));
    up(&mut f, Msg::Scroll { up: false, n: 50 });
    let rows = f.view().rows.len();
    up(&mut f, Msg::Fit { rows, height: 3 });
    assert_eq!(
        (f.view().sel, f.view().scroll),
        (0, rows.saturating_sub(3)),
        "the rows scroll, the selection stays"
    );
    up(&mut f, Msg::SelectRow(1));
    up(&mut f, Msg::Fit { rows, height: 3 });
    let view = f.view();
    assert!(
        view.sel >= view.scroll && view.sel < view.scroll + 3,
        "a new selection shows"
    );
    up(&mut f, Msg::Scroll { up: true, n: 50 });
    assert_eq!(f.view().scroll, 0);
    up(&mut f, Msg::SelectRow(1));
    let told = up(&mut f, Msg::NextView);
    let view = f.view();
    assert!(matches!(&told[..], [Out::View(name)] if *name == view.view.name()));
    assert_eq!(
        (view.sel, view.scroll),
        (0, 0),
        "the next view starts from its first row"
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-58: while the tree shows, it opens the folders above the open document and selects it:
// when the document changes, and when the parent asks again (the pane opens, the session changes,
// a file opens). A document of the worktree shows at its place in the repository.
#[test]
fn the_tree_follows_the_open_document() {
    let (root, _) = repo("follow");
    let mut f = FileTree::default();
    f.set_view(View::Docs);
    up_open(&mut f, Msg::FollowCurrent, open(&root, "docs/b.md"));
    assert_eq!(
        f.tree.rows().len(),
        0,
        "a tree that was never filled does nothing"
    );
    scan_wait(&mut f, &root);
    up_open(&mut f, Msg::FollowCurrent, open(&root, "docs/b.md"));
    assert_eq!(f.tree_file().as_deref(), Some(Path::new("docs/b.md")));
    f.collapse_all();
    up_open(&mut f, Msg::FollowCurrent, open(&root, "docs/b.md"));
    assert_eq!(
        f.tree.rows().len(),
        1,
        "the same document: the tree stays as the user left it"
    );
    up(&mut f, Msg::FollowAgain);
    up_open(&mut f, Msg::FollowCurrent, open(&root, "docs/b.md"));
    assert_eq!(
        f.tree_file().as_deref(),
        Some(Path::new("docs/b.md")),
        "the parent asks again"
    );
    up_open(
        &mut f,
        Msg::FollowCurrent,
        open(&root, ".worktrees/1/docs/a.md"),
    );
    assert_eq!(
        f.tree_file().as_deref(),
        Some(Path::new("docs/a.md")),
        "the worktree file at its place in the repository"
    );
    assert_eq!(
        f.view().current,
        Some(PathBuf::from("docs/a.md")),
        "its row is the row of the open document"
    );
    fake_disk::remove_dir_all(&root);
}

/// `project-structure.toml` of `root` as `docs::disk::load_structure` of the runtime reads it, with
/// the same parse (`Structure::parse`); the tree does not read the issues, which `zendo doctor`
/// counts there.
fn structure_now(root: &Path) -> StructureNow {
    let file = root.join(Structure::FILE);
    let text = fake_disk::read_to_string(&file).ok();
    StructureNow {
        structure: text.map(|text| Structure::parse(&text)),
        issues: 0,
        seen: fake_disk::modified(&file).ok(),
    }
}

/// A message of the tree with the open document `open`.
fn up_open(f: &mut FileTree, msg: Msg, open: Open) -> Vec<Out> {
    up(f, Msg::Open(Some(open)));
    up(f, msg)
}

// FILES-2, FILES-66: the tree keeps the structure that the runtime read, gives it to its parent for
// the library and asks for the view that the state keeps; with it, the tree shows the structure
// view first when the repository has main materials, and the docs view first when it does not; a
// saved structure view without main materials gives docs.
#[test]
fn the_first_view_is_the_structure_when_there_are_main_materials() {
    let (root, mut f) = repo("first-view");
    let file = root.join(Structure::FILE);
    let load = |f: &mut FileTree, saved: &str| {
        let news = News::Structure(Box::new(structure_now(&root)));
        let said = up(f, Msg::News(news));
        up(
            f,
            Msg::ApplyView {
                saved: saved.into(),
                all: false,
            },
        );
        said
    };
    fake_disk::write(&file, "[[entry]]\npath = \"docs\"\nlabel = \"Docs\"\n").unwrap();
    assert!(
        matches!(&load(&mut f, "")[..], [Out::Structure(read), Out::Structured] if matches!(read.structure, Some(Ok(_)))),
        "the library keeps it too"
    );
    assert!(f.tree.view == View::Docs, "no main materials: docs first");
    fake_disk::write(
        &file,
        "[[entry]]\npath = \"docs\"\nlabel = \"Docs\"\nmain = true\n",
    )
    .unwrap();
    load(&mut f, "");
    assert!(
        f.tree.view == View::Structure,
        "main materials: the structure first"
    );
    assert_eq!(
        f.view().project,
        Some(("PROJECT", 1)),
        "the head names the project"
    );
    fake_disk::write(
        &file,
        "[[entry]]\npath = \"docs\"\nlabel = \"Docs\"\nmain = true\n[[entry\n",
    )
    .unwrap();
    load(&mut f, "structure");
    assert!(
        f.tree.structure.is_some() && f.tree.view == View::Structure,
        "a structure that does not parse leaves the one that the tree has"
    );
    fake_disk::remove_file(&file).unwrap();
    load(&mut f, "structure");
    assert!(
        f.tree.view == View::Docs,
        "a saved structure view without main materials gives docs"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-6, ADR 0009: the tree asks the runtime with its commands: a scan, and the read of
// `project-structure.toml`.
#[test]
fn the_tree_asks_with_its_commands() {
    let mut f = FileTree::default();
    let scan = up(
        &mut f,
        Msg::Scan {
            root: "/r".into(),
            notes: None,
            worktree: None,
            main: false,
        },
    );
    assert!(
        matches!(&scan[..], [Out::Do(Cmd::ScanTree(scan))] if scan.root == Path::new("/r")),
        "{scan:?}"
    );
    assert!(
        matches!(&up(&mut f, Msg::LoadStructure("/r".into()))[..], [Out::Do(Cmd::LoadStructure { root })] if root == Path::new("/r"))
    );
}

// FILES-17, FILES-69, FILES-87: the library gives the tree the notes, the moves of zendo and a new
// folder: the Notes view lists the notes by age, the moves pair, the text view shows the folder; a
// worktree view stays.
#[test]
fn the_tree_takes_what_the_library_gives() {
    let mut f = FileTree::default();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let note = |rel: &str, days| Note {
        rel: rel.into(),
        title: rel.into(),
        day: today - chrono::Days::new(days),
    };
    up(
        &mut f,
        Msg::Notes {
            notes: vec![
                note("docs/a.md", 0),
                note("docs/b.md", 3),
                note("docs/c.md", 9),
            ],
            today,
        },
    );
    up(&mut f, Msg::ShowView(View::Notes));
    let rows: Vec<(String, bool)> = f
        .view()
        .rows
        .iter()
        .map(|r| (r.name.clone(), r.kind == tree::Kind::Head))
        .collect();
    let want = [
        ("TODAY", true),
        ("docs/a.md", false),
        ("THIS WEEK", true),
        ("docs/b.md", false),
        ("OLDER", true),
        ("docs/c.md", false),
    ];
    assert_eq!(
        rows,
        want.map(|(name, head)| (name.to_string(), head)),
        "the notes by age, under their heads"
    );
    up(
        &mut f,
        Msg::MovedHere {
            old: "docs/a.md".into(),
            new: "docs/b.md".into(),
        },
    );
    assert!(f.own_moves() == [(PathBuf::from("docs/a.md"), PathBuf::from("docs/b.md"))]);
    up(&mut f, Msg::FolderMade);
    assert!(
        f.tree.view == View::Text,
        "the text view shows a new folder"
    );
    f.set_view(View::Worktree);
    up(&mut f, Msg::FolderMade);
    assert!(f.tree.view == View::Worktree, "a worktree view stays");
}

// FILES-37: a new file or folder starts in the folder of the selection, which the view gives.
#[test]
fn the_view_gives_the_folder_of_the_selection() {
    let (root, mut f) = repo("folder");
    f.reveal(Path::new("docs/a.md"));
    assert_eq!(f.view().folder, "docs/");
    f.select_row(0);
    assert_eq!(f.view().rows[0].rel, Path::new("docs"));
    assert_eq!(f.view().folder, "docs/", "a folder is its own folder");
    assert_eq!(FileTree::default().view().folder, "", "no row: the root");
    fake_disk::remove_dir_all(&root);
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks to fill the tree and to open or close
// its pane; the tree tells its parent, which does each, and asks for no scan itself.
#[test]
fn the_fill_and_the_toggle_go_to_the_parent() {
    let mut f = FileTree::default();
    assert!(matches!(&up(&mut f, Msg::Fill)[..], [Out::Fill]));
    assert!(matches!(&up(&mut f, Msg::Toggle)[..], [Out::Toggle]));
}

// CORE-3, COMP-3, FILES-73 (decision D3 of #188): a test asks for a view of the tree as a click on
// its letter does; the tree picks it, and tells its parent, which keeps the view and fills the
// tree, and asks for no scan itself.
#[test]
fn a_shown_view_is_picked_and_goes_to_the_parent() {
    let mut f = FileTree::default();
    let out = up(&mut f, Msg::ShowView(View::Notes));
    assert!(
        matches!(&out[..], [Out::View(name), Out::Shown] if *name == View::Notes.name()),
        "{out:?}"
    );
    assert_eq!(f.view().view, View::Notes, "the tree shows the view");
}
