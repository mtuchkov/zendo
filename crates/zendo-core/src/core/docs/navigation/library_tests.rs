//! The files without an app (ADR 0008).
use super::{FilePrompt, Library, Note, Out, Path, PathBuf, Ticket};
use crate::core::docs::navigation::library;
use crate::core::docs::navigation::library::TreeAct;
use crate::core::docs::{cmd, fake_disk};
use crate::core::shared;
use crate::core::shared::disk::{Look, Seen, StructureNow};
use crate::core::shared::library_io::Asked as LibraryAsked;
use crate::core::shared::{Changed, FileOp};
use crate::core::times;
use crate::keys;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::keys::{PaneAct, QuestionAct};
use crate::text::note_hash;
use std::time::{Duration, Instant, SystemTime};
use std::{env, path, slice};
use zendo_test_support::testing;
use zendo_test_support::testing::files;

/// The action of a key in `pane` of the default keymap.
fn action_of<A: PaneAct>(k: KeyEvent) -> Option<A> {
    keys::Keymap::defaults().get(&k)
}

/// A repository with two notes in `docs/` of the disk in memory; an earlier test on the thread
/// leaves nothing.
fn repo(name: &str) -> (PathBuf, Library) {
    let root = PathBuf::from(format!("/zendo-files-{name}"));
    fake_disk::remove_dir_all(&root);
    fake_disk::create_dir_all(root.join("docs")).unwrap();
    fake_disk::write(root.join("docs/a.md"), "# A\n\nfirst\n").unwrap();
    fake_disk::write(root.join("docs/b.md"), "# B\n\nsecond\n").unwrap();
    fake_disk::write(root.join("code.rs"), "fn main() {}\n").unwrap();
    // The files as after the start: blank, then the first documents come from the runtime.
    let mut files = Library::blank(root.clone(), root.join("docs"), times::now());
    let ask = files.reload();
    load(&mut files, ask);
    (root, files)
}

/// The time of a message of the root at the instant `instant`.
fn at_instant(instant: Instant) -> shared::At {
    shared::At {
        instant,
        local: testing::clock().1,
    }
}

/// The note of the file `path` as `docs::notes::load` of the runtime reads it, with the same note
/// (`Note::of`): its text, changed last when the file was.
fn read_note(path: &Path) -> Option<Note> {
    let body = fake_disk::read_to_string(path).ok()?;
    let modified = fake_disk::modified(path).ok()?;
    Some(Note::of(path, body, modified.into()))
}

/// The notes of the folder `dir` as `docs::notes::load_all` of the runtime reads them, in the same
/// order (`Note::newest_first`): each `.md` file. The runtime reads them under the locks of a write and
/// with no limit of a large file, which a test needs neither of.
fn read_notes(dir: &Path) -> Vec<Note> {
    let files = fake_disk::read_dir(dir).into_iter().flatten();
    let mut notes: Vec<Note> = files
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .filter_map(|path| read_note(&path))
        .collect();
    Note::newest_first(&mut notes);
    notes
}

/// Answers the load `ask` that the files asked for, as the runtime does: the notes of the folder
/// and the files from outside it that are there.
fn load(f: &mut Library, ask: Out) {
    let Out::Load {
        ticket, dir, extra, ..
    } = ask
    else {
        panic!("no load asked")
    };
    let mut notes = read_notes(&dir);
    notes.extend(extra.iter().filter_map(|p| read_note(p)));
    let gone: Vec<PathBuf> = extra
        .into_iter()
        .filter(|p| !fake_disk::exists(p))
        .collect();
    assert!(f.loaded(ticket, notes, (&gone, None), |_| false).is_some());
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn typ(f: &mut Library, root: &Path, text: &str) -> Option<Out> {
    text.chars().for_each(|c| {
        assert_eq!(
            f.key_prompt(
                key(KeyCode::Char(c)),
                action_of::<QuestionAct>(key(KeyCode::Char(c))),
                root
            ),
            None
        )
    });
    f.key_prompt(
        key(KeyCode::Enter),
        action_of::<QuestionAct>(key(KeyCode::Enter)),
        root,
    )
}

// ADR 0008: the files start with the notes of the store and an open document; a file outside the
// notes is read when it opens, and goes when it is gone from the disk.
#[test]
fn a_file_outside_the_notes_is_read_when_it_opens() {
    let (root, mut f) = repo("open");
    assert_eq!(f.notes().len(), 2);
    assert!(f.current().is_some() && f.note().is_some());
    let first = f.current().cloned();
    let Some(Out::Open { ticket, path, text }) = f.open(root.join("code.rs"), testing::now())
    else {
        panic!("an open of the file")
    };
    assert_eq!(
        (f.current().cloned(), text),
        (first, None),
        "the current document stays until the answer; the library has no text of the file"
    );
    if let Some(ask) = f.opened(ticket, path, read_note(&root.join("code.rs"))) {
        load(&mut f, ask);
    }
    assert_eq!(f.current(), Some(&root.join("code.rs")));
    assert_eq!(f.notes().len(), 3);
    assert_eq!(f.note().map(|n| n.body()), Some("fn main() {}\n"));
    fake_disk::remove_file(root.join("code.rs")).unwrap();
    open_now(&mut f, root.join("docs/a.md"));
    let ask = f.reload();
    load(&mut f, ask);
    assert_eq!(f.notes().len(), 2);
    f.show_note(1);
    assert_eq!(f.note_index(), Some(1));
    fake_disk::remove_dir_all(&root);
}

// TICKET-1, TICKET-5: the answer to an older load does not show; the latest one does.
#[test]
fn a_late_answer_of_an_old_request_does_not_show() {
    let (root, mut f) = repo("late-load");
    let (old, latest) = (f.reload(), f.reload());
    let (Out::Load { ticket: old, .. }, Out::Load { ticket: latest, .. }) = (old, latest) else {
        panic!("two loads")
    };
    let note = |text: &str| {
        vec![Note::of(
            &root.join("docs/a.md"),
            text.to_string(),
            testing::clock().1,
        )]
    };
    assert!(
        f.loaded(old, note("old answer"), (&[], None), |_| false)
            .is_none(),
        "an old answer is discarded"
    );
    assert_eq!(f.notes().len(), 2, "the list is as before");
    assert!(
        f.loaded(latest, note("latest answer"), (&[], None), |_| false)
            .is_some()
    );
    assert_eq!(
        f.notes().iter().map(|n| n.body()).collect::<Vec<_>>(),
        ["latest answer"]
    );
    fake_disk::remove_dir_all(&root);
}

// WRITE-13: a load that comes while a write of a document waits does not put the old file in the
// place of the text that zendo wrote; a new document that is not on the disk yet stays too.
#[test]
fn a_load_keeps_the_text_of_a_write_that_waits() {
    let (root, mut f) = repo("load-waits");
    let (a, new) = (root.join("docs/a.md"), root.join("docs/new.md"));
    f.saved(a.clone(), &"# A\n\nmine\n".into(), testing::clock().1);
    f.saved(new.clone(), &"# New\n".into(), testing::clock().1);
    let Out::Load { ticket, .. } = f.reload() else {
        panic!("a load")
    };
    let disk = vec![
        Note::of(&a, "# A\n\nfirst\n".to_string(), testing::clock().1),
        Note::of(
            &root.join("docs/b.md"),
            "# B\n".to_string(),
            testing::clock().1,
        ),
    ];
    let waits = |p: &Path| p == a || p == new;
    assert!(f.loaded(ticket, disk, (&[], None), waits).is_some());
    assert_eq!(f.text_of(&a).as_deref(), Some("# A\n\nmine"));
    assert_eq!(
        (f.notes().len(), f.text_of(&new).as_deref()),
        (3, Some("# New"))
    );
    fake_disk::remove_dir_all(&root);
}

/// A load of the files of `docs/` now, each as it is on the disk, for the library `f`.
fn load_held(f: &mut Library, root: &Path, held: &Path) -> Option<Option<Out>> {
    let Out::Load { ticket, .. } = f.reload() else {
        panic!("a load")
    };
    let notes = read_notes(&root.join("docs"));
    f.loaded(ticket, notes, (&[], Some(held)), |_| false)
}

// TOOLS-16: the file of the document that write mode holds is gone from a load: the document stays
// the open one, not the newest other note.
#[test]
fn a_held_document_stays_open_while_its_file_is_gone() {
    let (root, mut f) = repo("held-gone");
    let a = root.join("docs/a.md");
    open_now(&mut f, a.clone());
    fake_disk::remove_file(&a).unwrap();
    assert_eq!(load_held(&mut f, &root, &a), Some(None), "no move");
    assert_eq!(f.current(), Some(&a));
    fake_disk::remove_dir_all(&root);
}

// TOOLS-16: the file of the document that write mode holds has a new name from outside: a load
// with no file of the old name and a new note with its text moves the open document there, and
// tells the move.
#[test]
fn a_held_document_follows_a_rename_from_outside() {
    let (root, mut f) = repo("held-renamed");
    let (a, c) = (root.join("docs/a.md"), root.join("docs/c.md"));
    open_now(&mut f, a.clone());
    fake_disk::write(&c, fake_disk::read_to_string(&a).unwrap()).unwrap();
    fake_disk::remove_file(&a).unwrap();
    assert_eq!(
        load_held(&mut f, &root, &a),
        Some(Some(Out::MovedOutside {
            old: a.clone(),
            target: c.clone(),
        }))
    );
    assert_eq!(f.current(), Some(&c));
    assert!(f.notes().iter().all(|n| n.path != a));
    fake_disk::remove_dir_all(&root);
}

// TOOLS-16: two new notes with the text of the held document are no rename: the document stays
// open under its old name, as after a delete.
#[test]
fn two_copies_of_a_held_document_are_no_rename() {
    let (root, mut f) = repo("held-two-copies");
    let a = root.join("docs/a.md");
    open_now(&mut f, a.clone());
    let text = fake_disk::read_to_string(&a).unwrap();
    fake_disk::write(root.join("docs/c.md"), &text).unwrap();
    fake_disk::write(root.join("docs/d.md"), &text).unwrap();
    fake_disk::remove_file(&a).unwrap();
    assert_eq!(load_held(&mut f, &root, &a), Some(None), "no move");
    assert_eq!(f.current(), Some(&a));
    fake_disk::remove_dir_all(&root);
}

// TOOLS-16: a new note with another text than the held document is no rename, also when the old
// file is gone: a rename with an edit stays open under its old name, as after a delete.
#[test]
fn a_rename_with_an_edit_is_no_rename() {
    let (root, mut f) = repo("held-renamed-edited");
    let a = root.join("docs/a.md");
    open_now(&mut f, a.clone());
    let text = fake_disk::read_to_string(&a).unwrap();
    fake_disk::write(root.join("docs/c.md"), format!("{text}more\n")).unwrap();
    fake_disk::remove_file(&a).unwrap();
    assert_eq!(load_held(&mut f, &root, &a), Some(None), "no move");
    assert_eq!(f.current(), Some(&a));
    fake_disk::remove_dir_all(&root);
}

// TOOLS-16: a held document with no text has no rename: each new empty file would match it.
#[test]
fn an_empty_held_document_has_no_rename() {
    let (root, mut f) = repo("held-empty");
    let a = root.join("docs/a.md");
    fake_disk::write(&a, "").unwrap();
    let ask = f.reload();
    load(&mut f, ask);
    open_now(&mut f, a.clone());
    fake_disk::write(root.join("docs/c.md"), "").unwrap();
    fake_disk::remove_file(&a).unwrap();
    assert_eq!(load_held(&mut f, &root, &a), Some(None), "no move");
    assert_eq!(f.current(), Some(&a));
    fake_disk::remove_dir_all(&root);
}

// COMP-3, FILES-13: a rename asks the runtime for the move and changes nothing on disk. When the
// answer comes, the open document and the lists follow the file, with no read.
#[test]
fn a_rename_asks_for_the_move_and_the_lists_follow() {
    let (root, mut f) = repo("rename");
    open_now(&mut f, root.join("docs/a.md"));
    assert_eq!(
        f.ask_file(None, 'r'),
        super::out::flash("select a file first")
    );
    assert_eq!(f.ask_file(Some("docs/a.md".into()), 'r'), None);
    assert_eq!(
        f.prompt(),
        Some(&FilePrompt::Rename("docs/a.md".into(), "a.md".into()))
    );
    (0..4).for_each(|_| {
        drop(f.key_prompt(
            key(KeyCode::Backspace),
            action_of::<QuestionAct>(key(KeyCode::Backspace)),
            &root,
        ))
    });
    let (old, target) = (root.join("docs/a.md"), root.join("docs/c.md"));
    assert_eq!(
        typ(&mut f, &root, "c"),
        Some(Out::File(FileOp::Move {
            old: old.clone(),
            target: target.clone(),
            done: Some("renamed")
        }))
    );
    assert!(
        fake_disk::exists(&old) && f.prompt().is_none(),
        "the files change nothing on disk"
    );
    f.moved(&old, &target);
    assert_eq!(f.current_path(), Some(target.as_path()));
    assert!(
        f.notes().iter().any(|n| n.path == target && n.title == "A")
            && !f.notes().iter().any(|n| n.path == old)
    );
    f.ask(FilePrompt::Move("docs/c.md".into(), "../out".into()));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Enter),
            action_of::<QuestionAct>(key(KeyCode::Enter)),
            &root
        ),
        super::out::flash("give a folder inside the repository")
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-3: `y` asks the runtime for the delete; another key drops the question. When the answer
// comes, the lists have the file no more, and the app gets its key.
#[test]
fn a_delete_asks_the_runtime_and_gives_the_key() {
    let (root, mut f) = repo("delete");
    let path = root.join("docs/a.md");
    open_now(&mut f, path.clone());
    f.ask(FilePrompt::Delete("docs/a.md".into()));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Char('n')),
            action_of::<QuestionAct>(key(KeyCode::Char('n'))),
            &root
        ),
        None
    );
    assert!(f.prompt().is_none());
    f.ask(FilePrompt::Delete("docs/a.md".into()));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Char('y')),
            action_of::<QuestionAct>(key(KeyCode::Char('y'))),
            &root
        ),
        Some(Out::File(FileOp::Delete { path: path.clone() }))
    );
    assert!(fake_disk::exists(&path), "the files change nothing on disk");
    assert_eq!(f.deleted(&path), "docs/a.md");
    assert_eq!(
        (f.notes().len(), f.current()),
        (1, None),
        "no document is open"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-3: a new file asks for a note with the title of its name; a new folder shows in the
// folders view when the runtime made it.
#[test]
fn a_new_file_and_a_new_folder_ask_the_runtime() {
    let (root, mut f) = repo("new");
    f.ask_new(false, "docs/".into());
    assert_eq!(
        f.prompt(),
        Some(&FilePrompt::NewFile("docs/".into())),
        "the folder of the selection"
    );
    let path = root.join("docs/audit-log.md");
    assert_eq!(
        typ(&mut f, &root, "audit-log"),
        Some(Out::File(FileOp::Make {
            path: path.clone(),
            title: Some("Audit log".into()),
            template: None
        }))
    );
    f.made(&path, "# Audit log\n\n", testing::clock().1);
    assert_eq!(
        (
            f.notes().len(),
            f.notes()
                .iter()
                .any(|n| n.path == path && n.title == "Audit log")
        ),
        (3, true)
    );
    f.ask(FilePrompt::NewFile("../x".into()));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Enter),
            action_of::<QuestionAct>(key(KeyCode::Enter)),
            &root
        ),
        super::out::flash("give a path inside the repository")
    );
    f.ask(FilePrompt::NewFolder("docs/de".into()));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Enter),
            action_of::<QuestionAct>(key(KeyCode::Enter)),
            &root
        ),
        Some(Out::File(FileOp::MakeFolder {
            path: root.join("docs/de")
        }))
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-18: the model asks once for the folders that the typed path can go on with, and `tab`
// completes the path from the answer of the runtime; a new question reads the folders again.
#[test]
fn tab_completes_a_folder_from_the_answer_of_the_runtime() {
    let (root, mut f) = repo("new-folders");
    f.ask(FilePrompt::NewFile("docs/d".into()));
    assert_eq!(
        f.complete_folder("docs/d"),
        None,
        "the folders have not come"
    );
    assert_eq!(
        (f.folders_wanted().as_deref(), f.folders_wanted()),
        (Some("docs"), None)
    );
    f.folders_listed("docs".into(), vec!["de".into(), "notes".into()]);
    assert_eq!(f.complete_folder("docs/d").as_deref(), Some("docs/de/"));
    assert_eq!(
        f.key_prompt(
            key(KeyCode::Tab),
            action_of::<QuestionAct>(key(KeyCode::Tab)),
            &root
        ),
        None
    );
    assert_eq!(
        f.prompt(),
        Some(&FilePrompt::NewFile("docs/de/".into())),
        "tab completes the folder"
    );
    assert_eq!(
        f.folders_wanted().as_deref(),
        Some("docs/de"),
        "the next part of the path"
    );
    assert_eq!(f.key_prompt(key(KeyCode::Esc), None, &root), None);
    assert_eq!(f.folders_wanted(), None);
    f.ask(FilePrompt::NewFile("docs/d".into()));
    assert_eq!(
        f.complete_folder("docs/d"),
        None,
        "a new question reads the folders again"
    );
    fake_disk::remove_dir_all(&root);
}

// ADR 0008, FILES-37: in a worktree view, while the agent works, a popup asks before the action.
#[test]
fn a_file_action_waits_for_the_popup_while_the_agent_works() {
    let (root, mut f) = repo("confirm");
    let act = || TreeAct::File(Some("docs/a.md".into()), 'd');
    assert_eq!(f.tree_act(act(), false, String::new()), None);
    assert!(
        f.prompt().is_some() && f.confirm_text(0, "y").is_none(),
        "no worktree view, or its agent is idle: no popup"
    );
    f.key_prompt(
        key(KeyCode::Esc),
        action_of::<QuestionAct>(key(KeyCode::Esc)),
        &root,
    );
    assert_eq!(f.tree_act(act(), true, String::new()), None);
    assert!(
        f.prompt().is_none()
            && f.confirm_text(1, "y")
                .is_some_and(|t| t.contains("session 2") && t.contains("delete"))
    );
    assert_eq!(f.key_confirm(false, String::new()), None);
    assert!(f.prompt().is_none() && f.confirm_text(1, "y").is_none());
    f.tree_act(TreeAct::New { folder: false }, true, "docs/".into());
    f.key_confirm(true, "docs/".into());
    assert_eq!(
        f.prompt(),
        Some(&FilePrompt::NewFile("docs/".into())),
        "a new file starts in the folder of the selection"
    );
    f.key_prompt(
        key(KeyCode::Esc),
        action_of::<QuestionAct>(key(KeyCode::Esc)),
        &root,
    );
    f.tree_act(act(), true, String::new());
    f.key_confirm(true, String::new());
    assert_eq!(f.prompt(), Some(&FilePrompt::Delete("docs/a.md".into())));
    fake_disk::remove_dir_all(&root);
}

// SUB-3, CORE-4: the files tell from the looks of the disk source what changed. The first look
// only takes the state of the notes folder.
#[test]
fn a_change_on_disk_shows_after_the_first_look() {
    let (root, mut f) = repo("disk");
    let at = |secs: u64| Some(SystemTime::UNIX_EPOCH + Duration::from_secs(secs));
    let seen = |notes: (usize, Option<SystemTime>)| Seen {
        repo: true,
        notes,
        ..Seen::default()
    };
    assert_eq!(
        f.seen(seen((2, at(10))), 0),
        Changed::default(),
        "the first look"
    );
    assert_eq!(
        f.seen(seen((2, at(10))), 0),
        Changed::default(),
        "nothing new"
    );
    assert!(f.seen(seen((3, at(20))), 0).notes, "a new note");
    assert!(f.in_repo());
    fake_disk::remove_dir_all(&root);
}

// FILES-38, FILES-65: the worktrees and the branches are what the last look found; the worktree
// of the active agent session that comes or goes is a change.
#[test]
fn the_checkouts_are_what_the_look_found() {
    let (root, mut f) = repo("checkouts");
    let wt = root.join(".worktrees/2");
    assert_eq!((f.worktree_of(2), f.branch_at(&wt)), (None, None));
    assert_eq!(
        f.unknown_branches(vec![root.clone(), wt.clone()]),
        vec![root.clone(), wt.clone()]
    );
    assert!(
        f.unknown_branches(vec![root.clone(), wt.clone()])
            .is_empty(),
        "asked once"
    );
    let seen = Seen {
        worktrees: [2].into(),
        branches: vec![
            (wt.clone(), Some("feature".into())),
            (root.clone(), Some("main".into())),
        ],
        ..Seen::default()
    };
    assert!(
        f.seen(seen.clone(), 2).worktree,
        "the worktree of the active session came"
    );
    assert_eq!(
        (f.worktree_of(2), f.worktree_of(1)),
        (Some(".worktrees/2".into()), None)
    );
    assert_eq!(
        (f.branch_at(&wt).as_deref(), f.branch_at(&root).as_deref()),
        (Some("feature"), Some("main"))
    );
    assert!(
        !f.seen(seen, 1).worktree,
        "the worktree of a different session is no change of this one"
    );
    assert!(f.seen(Seen::default(), 2).worktree, "it went");
    fake_disk::remove_dir_all(&root);
}

// COMP-4, TICKET-1, WRITE-23: an older look after a newer one gives no backups; a look that the
// library takes gives them once.
#[test]
fn an_older_look_gives_no_backups() {
    let (root, mut f) = repo("an_older_look_gives_no_backups");
    let mut backups = |number: u64| {
        let seen = Seen {
            number,
            backups: [(root.join("a.md"), Default::default())].into(),
            ..Seen::default()
        };
        let outs = f.update(library::Msg::Seen(Box::new(seen)), times::now());
        outs.iter()
            .filter(|out| matches!(out, Out::Backups(_)))
            .count()
    };
    assert_eq!(backups(2), 1, "a look that the library takes");
    assert_eq!(backups(1), 0, "an older look");
    assert_eq!(backups(2), 1, "a look of the same number");
    fake_disk::remove_dir_all(&root);
}

// CORE-1, CLAUDE-46: whether a path that the screen names is there is a fact of the last look; a
// path that no look told about counts as there, and a new path asks for a look.
#[test]
fn a_named_path_is_there_until_a_look_says_no() {
    let (root, mut f) = repo("named");
    let (a, b) = (root.join("a.png"), root.join("b.png"));
    assert!(f.is_there(&a) && !f.has_structure_file());
    assert!(f.watch(slice::from_ref(&a)), "a new path: a look goes now");
    assert!(
        !f.watch(slice::from_ref(&a)),
        "the looks ask about it already"
    );
    f.seen(
        Seen {
            absent: [a.clone()].into(),
            ..Seen::default()
        },
        0,
    );
    assert!(!f.is_there(&a) && f.is_there(&b) && f.absent().contains(&a));
    assert!(f.watch(&[a.clone(), b.clone()]), "one more path");
    f.seen(
        Seen {
            structure: Some(SystemTime::UNIX_EPOCH),
            ..Seen::default()
        },
        0,
    );
    assert!(f.is_there(&a) && f.has_structure_file(), "the file is back");
    fake_disk::remove_dir_all(&root);
}

// FAIL-1, FAIL-6: a structure that does not parse leaves zendo working and names the fix; its
// reason stays. A changed structure file shows in the next look.
#[test]
fn a_structure_that_does_not_parse_leaves_its_reason() {
    let (root, mut f) = repo("structure");
    assert_eq!(f.structure_loaded(StructureNow::default()), None);
    assert!(f.structure().is_none() && f.structure_error().is_none());
    let changed = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(5));
    assert!(
        f.seen(
            Seen {
                structure: changed,
                ..Seen::default()
            },
            0
        )
        .structure,
        "the file changed"
    );
    let broken = StructureNow {
        structure: Some(Err("expected `]]`\nat line 1".into())),
        issues: 0,
        seen: changed,
    };
    assert!(
        matches!(f.structure_loaded(broken), Some(Out::Flash(t)) if t.contains("does not parse"))
    );
    assert_eq!(f.structure_error(), Some("expected `]]`"));
    assert!(
        !f.seen(
            Seen {
                structure: changed,
                ..Seen::default()
            },
            0
        )
        .structure,
        "the same file is no change"
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-69, TICKET-1: the library marks the files that changed, as the newest answer told, and
// tells its notes for the tree when they changed.
#[test]
fn the_library_gives_the_marks_and_the_notes_view() {
    let (root, mut f) = repo("marks");
    let (ticket, _) = f.mark_ticket();
    f.mark_changed(ticket, [PathBuf::from("docs/a.md")].into());
    assert!(f.marked().contains(Path::new("docs/a.md")));
    let mut notes = |msg| {
        f.update(msg, times::now())
            .iter()
            .any(|out| matches!(out, Out::Notes { .. }))
    };
    assert!(
        notes(library::Msg::GiveNotes),
        "the first load changed the notes"
    );
    assert!(!notes(library::Msg::NotesView), "the view asks no notes");
    assert!(
        notes(library::Msg::GiveNotes),
        "the Notes view lists them again, for the day of today"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-1, COMP-4: the library runs alone: with two files, the messages of the delete of one file
// and of its confirmation give the delete command, and the model shows the question gone and the
// file still there until the answer of the runtime.
#[test]
fn a_component_runs_alone() {
    let (root, mut f) = repo("alone");
    let path = root.join("docs/a.md");
    let act = library::Msg::FileAct {
        rel: Some("docs/a.md".into()),
        what: 'd',
        works: false,
        at: String::new(),
    };
    assert!(f.update(act, times::now()).is_empty(), "the question opens");
    assert_eq!(f.prompt(), Some(&FilePrompt::Delete("docs/a.md".into())));
    let yes = key(KeyCode::Char('y'));
    let out = f.update(
        library::Msg::Prompt {
            key: yes,
            act: action_of::<QuestionAct>(yes),
            root: root.clone(),
        },
        times::now(),
    );
    assert_eq!(out, [Out::File(FileOp::Delete { path: path.clone() })]);
    assert!(
        f.prompt().is_none() && f.notes().iter().any(|n| n.path == path),
        "the delete runs: the runtime does it"
    );
    fake_disk::remove_dir_all(&root);
}

/// The open of `path` with its answer, as the runtime gives it (DOC-9).
fn open_now(f: &mut Library, path: PathBuf) {
    if let Some(Out::Open { ticket, path, text }) = f.open(path, testing::now()) {
        let read = text.is_none().then(|| read_note(&path)).flatten();
        if let Some(ask) = f.opened(ticket, path.clone(), read) {
            load(f, ask);
        }
        assert_eq!(f.current(), Some(&path), "the answer opens the file");
    }
}

/// The answer of the open `ask` with the text of its file on disk.
fn answer(f: &mut Library, ask: Option<Out>) -> Option<Out> {
    let Some(Out::Open { ticket, path, text }) = ask else {
        panic!("an open")
    };
    let read = text.is_none().then(|| read_note(&path)).flatten();
    f.opened(ticket, path, read)
}

// DOC-12, TICKET-1: a note that the user steps to while another file opens stays: the late answer
// of the open does not show.
#[test]
fn a_step_to_a_note_drops_the_open_that_waits() {
    let (root, mut f) = repo("open-step");
    let ask = f.open(root.join("code.rs"), testing::now());
    f.show_note(1);
    let note = f.current().cloned();
    let _ = answer(&mut f, ask);
    assert_eq!(
        (f.current(), f.opening()),
        (note.as_ref(), None),
        "the note of the step stays"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-12, TICKET-1: a load asked before the answer of an open does not drop the file that opened.
#[test]
fn a_load_of_before_the_open_keeps_the_opened_file() {
    let (root, mut f) = repo("open-load");
    let Out::Load {
        ticket: early, dir, ..
    } = f.reload()
    else {
        panic!("a load")
    };
    let ask = f.open(root.join("code.rs"), testing::now());
    let late = answer(&mut f, ask);
    let notes = read_notes(&dir);
    let _ = f.loaded(early, notes, (&[], None), |_| false);
    if let Some(ask) = late {
        load(&mut f, ask);
    }
    assert_eq!(
        f.note().map(|n| n.path.clone()),
        Some(root.join("code.rs")),
        "the opened file stays in the library"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-12, FILES-58: a file in a folder of the notes folder, which the load of the notes does not
// read, stays the open document after a load.
#[test]
fn a_file_in_a_folder_of_the_notes_stays_after_a_load() {
    let (root, mut f) = repo("open-sub");
    fake_disk::create_dir_all(root.join("docs/sub")).unwrap();
    fake_disk::write(root.join("docs/sub/c.md"), "# C\n\nthird\n").unwrap();
    open_now(&mut f, root.join("docs/sub/c.md"));
    let ask = f.reload();
    load(&mut f, ask);
    assert_eq!(
        f.note().map(|n| n.path.clone()),
        Some(root.join("docs/sub/c.md"))
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-12, INTER-9: the place of an open that another open replaced does not go to the next file.
#[test]
fn the_place_of_an_open_does_not_go_to_the_next_open() {
    let (root, mut f) = repo("open-place");
    fake_disk::write(root.join("other.rs"), "fn other() {}\n").unwrap();
    let _ = f.open(root.join("code.rs"), testing::now());
    let _ = f.update(
        library::Msg::WhenOpen(shared::Place::Line(80)),
        times::now(),
    );
    let _ = f.open(root.join("other.rs"), testing::now());
    assert!(f.place.is_none(), "no place for the new open");
    fake_disk::remove_dir_all(&root);
}

// DOC-9, BUDGET-1: a second open of the file that opens asks for no second read.
#[test]
fn a_second_open_of_the_file_that_opens_asks_nothing() {
    let (root, mut f) = repo("open-twice");
    assert!(f.open(root.join("code.rs"), testing::now()).is_some());
    assert!(
        f.open(root.join("code.rs"), testing::now()).is_none(),
        "the open waits for its answer"
    );
    assert_eq!(f.opening(), Some(&root.join("code.rs")));
    fake_disk::remove_dir_all(&root);
}

// TICKET-1, DOC-12: the answer of an open that a later open replaced changes nothing, also for
// the same file; the answer of the open of now opens it.
#[test]
fn the_answer_of_a_replaced_open_changes_nothing() {
    let (root, mut f) = repo("open-stale");
    fake_disk::write(root.join("other.rs"), "fn other() {}\n").unwrap();
    let first = f.current().cloned();
    let old = f.open(root.join("code.rs"), testing::now());
    let _ = f.open(root.join("other.rs"), testing::now());
    let now = f.open(root.join("code.rs"), testing::now());
    let _ = answer(&mut f, old);
    assert_eq!(
        (f.current(), f.opening()),
        (first.as_ref(), Some(&root.join("code.rs"))),
        "the old answer is dropped"
    );
    let _ = answer(&mut f, now);
    assert_eq!(f.current(), Some(&root.join("code.rs")));
    fake_disk::remove_dir_all(&root);
}

// DOC-12: the open of the document that shows, while another one opens, drops that open.
#[test]
fn the_open_of_the_shown_document_drops_the_open_that_waits() {
    let (root, mut f) = repo("open-shown");
    let first = f.current().cloned().expect("a note");
    let ask = f.open(root.join("code.rs"), testing::now());
    assert!(
        f.open(first.clone(), testing::now()).is_none(),
        "the shown document asks nothing"
    );
    let _ = answer(&mut f, ask);
    assert_eq!((f.current(), f.opening()), (Some(&first), None));
    fake_disk::remove_dir_all(&root);
}

// FILES-40, FILES-44: a file that is not there opens as a document with no text, and the loads look
// at it (the look says that it does not exist).
#[test]
fn a_missing_file_opens_with_no_text() {
    let (root, mut f) = repo("open-missing");
    let missing = root.join("gone.md");
    let ask = f.open(missing.clone(), testing::now());
    if let Some(load) = answer(&mut f, ask) {
        assert!(
            matches!(&load, Out::Load { extra, .. } if extra.contains(&missing)),
            "the load looks at it"
        );
    }
    assert_eq!(
        (f.current(), f.note().is_none()),
        (Some(&missing), true),
        "the open document has no text"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-9: a file that opens keeps the time of its file: the head and the order of the notes have it.
#[test]
fn an_opened_file_keeps_the_time_of_its_file() {
    let (root, mut f) = repo("open-time");
    let Some(Out::Open { ticket, path, .. }) = f.open(root.join("code.rs"), testing::now()) else {
        panic!("an open")
    };
    let then = testing::clock().1 - chrono::Duration::days(30);
    let _ = f.opened(
        ticket,
        path.clone(),
        Some(Note::of(&path, "fn main() {}\n".to_string(), then)),
    );
    assert_eq!(f.note().map(|n| n.modified), Some(then));
    fake_disk::remove_dir_all(&root);
}

// DOC-12, INTER-9: the place of an open that ends without its answer goes to no document: not to
// the shown one opened again, and not to a note that the user steps to.
#[test]
fn the_place_of_a_dropped_open_goes_nowhere() {
    let (root, mut f) = repo("open-place-drop");
    let shown = f.current().cloned().expect("a note");
    let _ = f.open(root.join("code.rs"), testing::now());
    let _ = f.update(
        library::Msg::WhenOpen(shared::Place::Line(80)),
        times::now(),
    );
    let _ = f.open(shown, testing::now());
    assert!(f.place.is_none(), "the shown document opened again");
    let _ = f.open(root.join("code.rs"), testing::now());
    let _ = f.update(
        library::Msg::WhenOpen(shared::Place::Line(80)),
        times::now(),
    );
    f.show_note(1);
    assert!(f.place.is_none(), "a step to a note");
    fake_disk::remove_dir_all(&root);
}

// DOC-12: the delete or the move of the file that opens drops its open; the first load does not
// choose a note while an open waits.
#[test]
fn a_delete_or_a_move_of_the_file_that_opens_drops_the_open() {
    let (root, mut f) = repo("open-gone");
    let _ = f.open(root.join("code.rs"), testing::now());
    let _ = f.deleted(&root.join("code.rs"));
    assert_eq!(f.opening(), None, "deleted");
    fake_disk::write(root.join("code.rs"), "fn main() {}\n").unwrap();
    let _ = f.open(root.join("code.rs"), testing::now());
    f.moved(&root.join("code.rs"), &root.join("moved.rs"));
    assert_eq!(f.opening(), None, "moved");
    let mut fresh = Library::blank(root.clone(), root.join("docs"), times::now());
    let ask = fresh.reload();
    let _ = fresh.open(root.join("code.rs"), testing::now());
    load(&mut fresh, ask);
    assert_eq!(
        (fresh.current(), fresh.opening()),
        (None, Some(&root.join("code.rs"))),
        "the open gives the first document"
    );
    fake_disk::remove_dir_all(&root);
}

/// The command of the open `ticket` asked for the wrap of a column of 80.
fn asked(f: &mut Library, ticket: u64) {
    let _ = f.update(
        library::Msg::Ask {
            ticket,
            path: PathBuf::new(),
            text: None,
            wrap: shared::Wrap::Prose(80),
            visible: Default::default(),
        },
        times::now(),
    );
}

/// The open `ticket` asked for the wrap of a column of 80, starts write mode when it shows, and
/// goes to the line 3 (FILES-19, DOC-9).
fn asked_to_write_at_a_place(f: &mut Library, ticket: u64) {
    asked(f, ticket);
    f.write_when_open();
    let place = shared::Place::Line(3);
    let _ = f.update(library::Msg::WhenOpen(place), times::now());
}

// DOC-14, BUDGET-1: a new width while a document loads asks for a new wrap once the width stays
// for a while; a run of widths asks once, and the way back to the asked width asks nothing and
// takes the answer of that ask. The open keeps its write mode, its place and its start.
#[test]
fn a_run_of_widths_while_a_document_loads_asks_once() {
    use crate::core::shared::Wrap;
    let (root, mut f) = repo("open-rewrap");
    let t0 = testing::now();
    let ms = Duration::from_millis;
    let Some(Out::Open { ticket, .. }) = f.open(root.join("code.rs"), t0) else {
        panic!("an open")
    };
    asked_to_write_at_a_place(&mut f, ticket);
    let asks: Vec<bool> = [70, 60, 50]
        .iter()
        .enumerate()
        .map(|(k, w)| {
            f.wrap_open(Wrap::Prose(*w), t0 + ms(10 * k as u64))
                .is_some()
        })
        .collect();
    assert_eq!(
        asks,
        [false, false, false],
        "no ask while the width changes"
    );
    assert_eq!(
        f.wrap_open(Wrap::Prose(80), t0 + ms(40)),
        None,
        "back to the asked width"
    );
    assert_eq!(
        f.wrap_open(Wrap::Prose(80), t0 + ms(400)),
        None,
        "nothing waits"
    );
    let _ = f.opened(ticket, root.join("code.rs"), None);
    assert_eq!(
        f.current(),
        Some(&root.join("code.rs")),
        "the answer of the asked width opens it"
    );
    let Some(Out::Open { ticket, .. }) = f.open(root.join("other.rs"), t0) else {
        panic!("an open")
    };
    asked_to_write_at_a_place(&mut f, ticket);
    assert_eq!(f.wrap_open(Wrap::Prose(60), t0 + ms(10)), None);
    assert_eq!(
        f.rewrap_at(),
        Some(t0 + ms(160)),
        "a wake when the width has stayed"
    );
    let Some(Out::Open { ticket: again, .. }) = f.wrap_open(Wrap::Prose(60), t0 + ms(160)) else {
        panic!("one new ask")
    };
    assert!(again > ticket);
    let _ = f.opened(ticket, root.join("other.rs"), None);
    assert!(
        f.opening().is_some(),
        "the answer of the old width is stale"
    );
    assert_eq!(
        (
            f.loading().map(|(_, at)| at),
            f.writes_when_open(),
            f.place.is_some()
        ),
        (Some(t0), true, true),
        "the open keeps its start, write mode and place"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-14: an answer that is dropped for its wrap is no ask any more: when the width comes back to
// that wrap, the open asks again and ends.
#[test]
fn a_width_that_comes_back_after_a_dropped_answer_asks_again() {
    use crate::core::shared::Wrap;
    let (root, mut f) = repo("open-rewrap-back");
    let (t0, ms) = (testing::now(), Duration::from_millis);
    let Some(Out::Open { ticket, .. }) = f.open(root.join("code.rs"), t0) else {
        panic!("an open")
    };
    asked(&mut f, ticket);
    assert_eq!(f.wrap_open(Wrap::Prose(60), t0 + ms(10)), None);
    let _ = f.opened(ticket, root.join("code.rs"), None);
    assert!(
        f.opening().is_some(),
        "the answer of the old width is dropped"
    );
    assert_eq!(
        f.wrap_open(Wrap::Prose(80), t0 + ms(20)),
        None,
        "the width comes back"
    );
    assert!(f.rewrap_at().is_some(), "and waits to ask again");
    let Some(Out::Open { ticket, .. }) = f.wrap_open(Wrap::Prose(80), t0 + ms(200)) else {
        panic!("a new ask")
    };
    asked(&mut f, ticket);
    let _ = f.opened(ticket, root.join("code.rs"), None);
    assert_eq!(
        (f.opening(), f.current()),
        (None, Some(&root.join("code.rs"))),
        "the open ends"
    );
    fake_disk::remove_dir_all(&root);
}

/// A new load of the library, whose answer has the notes that it has; `waiting` and `busy` as the
/// docs group gives them (S71-27, S73-6).
fn load_again(f: &mut Library, (waiting, busy): (Vec<PathBuf>, Vec<PathBuf>)) {
    let Out::Load { ticket, .. } = f.reload() else {
        panic!("a load")
    };
    answer_load(f, ticket, (waiting, busy));
}

/// The answer of the load `ticket`, with the notes that the library has; `waiting` and `busy` as
/// the docs group gives them.
fn answer_load(f: &mut Library, ticket: Ticket, (waiting, busy): (Vec<PathBuf>, Vec<PathBuf>)) {
    let notes = f.notes().to_vec();
    let gone = Vec::new();
    let loaded = library::Msg::Loaded {
        ticket,
        notes,
        gone,
        waiting,
        busy,
        held: None,
    };
    f.update(loaded, times::now());
}

// WRITE-24, WRITE-17 (S71-27): a backup `name~~` that comes and goes with a write of zendo is no
// change of the notes; the backup that goes of a file whose read was busy at the last load ends
// the write of a second zendo: the notes are read again then.
#[test]
fn a_backup_is_no_change_of_the_notes() {
    let (root, mut f) = repo("backup-seen");
    let a = root.join("docs/a.md");
    let at = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(10));
    let seen = |backups: &[&PathBuf]| {
        Box::new(Seen {
            notes: (2, at),
            backups: backups
                .iter()
                .map(|p| ((*p).clone(), Default::default()))
                .collect(),
            ..Seen::default()
        })
    };
    let notes_changed = |f: &mut Library, backups: &[&PathBuf]| {
        f.update(library::Msg::Seen(seen(backups)), times::now())
            .iter()
            .any(|e| matches!(e, Out::Seen(c) if c.notes))
    };
    assert!(!notes_changed(&mut f, &[]), "the first look");
    assert!(!notes_changed(&mut f, &[&a]), "the backup of a write came");
    assert!(!notes_changed(&mut f, &[]), "and went");
    load_again(&mut f, (vec![a.clone()], vec![a.clone()]));
    assert!(!notes_changed(&mut f, &[&a]), "a second zendo writes a");
    assert!(
        notes_changed(&mut f, &[]),
        "its write ended: a is read again"
    );
    load_again(&mut f, (Vec::new(), Vec::new()));
    assert!(!notes_changed(&mut f, &[&a]), "a write of zendo");
    assert!(
        !notes_changed(&mut f, &[]),
        "a was read: its backup that goes is no change"
    );
    // S73-6: a load that met an own write of a, which waits: no busy read, and the end of that
    // write is no change.
    load_again(&mut f, (vec![a.clone()], Vec::new()));
    assert!(!notes_changed(&mut f, &[&a]), "the own write of a runs");
    assert!(
        !notes_changed(&mut f, &[]),
        "the own write ended: no change"
    );
    // S73-7 (m12): an old load sets no busy file.
    let Out::Load { ticket: old, .. } = f.reload() else {
        panic!("a load")
    };
    let Out::Load { ticket, .. } = f.reload() else {
        panic!("a load")
    };
    answer_load(&mut f, ticket, (Vec::new(), Vec::new()));
    answer_load(&mut f, old, (vec![a.clone()], vec![a.clone()]));
    assert!(
        !notes_changed(&mut f, &[]),
        "the old load is not taken: a is no busy file"
    );
    fake_disk::remove_dir_all(&root);
}

// WRITE-16 (S75-1): a look that asks for the notes while a load waits asks for no second load: the
// load goes once more when the answer comes.
#[test]
fn a_load_that_waits_takes_the_next_one() {
    let (root, mut f) = repo("load-soon");
    let Out::Load { ticket, .. } = f.reload() else {
        panic!("a load")
    };
    assert!(
        f.update(library::Msg::ReloadSoon, times::now()).is_empty(),
        "no second load while one waits"
    );
    let effects = f.update(
        library::Msg::Loaded {
            ticket,
            notes: Vec::new(),
            gone: Vec::new(),
            waiting: Vec::new(),
            busy: Vec::new(),
            held: None,
        },
        times::now(),
    );
    assert!(
        matches!(
            &effects[..],
            [
                Out::LoadWaits(Some(_)),
                Out::Saw { .. },
                Out::Loaded,
                Out::Load { .. },
            ]
        ),
        "{effects:?}"
    );
    assert!(
        f.update(library::Msg::ReloadSoon, times::now()).is_empty(),
        "the load after the answer waits now"
    );
    fake_disk::remove_dir_all(&root);
}

// BUDGET-1 (A6R-42): the library takes the text of a save with no hash of it, and asks the runtime
// for the hash once; the note of that text takes the answer, and an answer for another text
// changes nothing. The step hashes no byte of the note.
#[test]
fn the_hash_of_a_saved_text_comes_from_the_runtime() {
    use crate::core::docs::navigation::library::Msg;
    use crate::text::shared::Shared;
    let (root, mut f) = repo("hash-of-a-save");
    let path = root.join("docs/a.md");
    let body = Shared::counted("# A\n\nnew\n".to_string(), 3);
    let hash = note_hash::hash_text(&body);
    let read = note_hash::bytes_read();
    f.update(
        Msg::HasText {
            path: path.clone(),
            body: body.clone(),
        },
        times::now(),
    );
    let note = |f: &Library| {
        f.notes()
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.text_hash().map(str::to_string))
    };
    assert_eq!(
        note(&f),
        Some(None),
        "the library has the text, with no hash"
    );
    assert_eq!(
        f.update(Msg::AskHashes, times::now()),
        [Out::Do(library::Cmd::HashNote { body: body.clone() })]
    );
    assert!(
        f.update(Msg::AskHashes, times::now()).is_empty(),
        "the hash is asked for once"
    );
    assert_eq!(
        note_hash::bytes_read() - read,
        0,
        "no byte of the note is read"
    );
    f.update(
        Msg::Hashed {
            body: Shared::from("# A\n\nnew\n"),
            hash: "another".into(),
        },
        times::now(),
    );
    assert_eq!(
        note(&f),
        Some(None),
        "an answer for an equal text in another place"
    );
    f.update(
        Msg::Hashed {
            body,
            hash: hash.clone(),
        },
        times::now(),
    );
    assert_eq!(note(&f), Some(Some(hash)));
    fake_disk::remove_dir_all(&root);
}

// FILES-58: the library tells the tree where the open document is in the repository when it is a
// file of a worktree, so that the views that are no worktree view show its row there; a file of
// the repository has no such place.
#[test]
fn a_file_of_a_worktree_has_its_place_in_the_repository() {
    let (root, mut f) = repo("place");
    assert_eq!(f.open_in_repo(), None, "{:?}", f.current());
    fake_disk::create_dir_all(root.join(".worktrees/1/docs")).unwrap();
    fake_disk::write(root.join(".worktrees/1/docs/a.md"), "# A\n").unwrap();
    open_now(&mut f, root.join(".worktrees/1/docs/a.md"));
    assert_eq!(f.open_in_repo(), Some(PathBuf::from("docs/a.md")));
    fake_disk::remove_dir_all(&root);
}

// DOC-9, DOC-12, FILES-19, TICKET-1, S71-21: the answer of the open of now shows the document and
// tells it, with write mode when the open asked for it, and then why its file was not read; an
// answer of another path, or of no ask of the open, tells nothing and the open still waits.
#[test]
fn the_answer_of_the_open_of_now_tells_that_it_shows() {
    use crate::core::docs::navigation::library::{Answer, Msg};
    let (root, mut f) = repo("open-shown-tells");
    let path = root.join("code.rs");
    let Some(Out::Open { ticket, .. }) = f.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    f.update(Msg::WriteWhenOpen, times::now());
    assert!(
        f.update(
            Msg::Opened {
                ticket,
                path: root.join("docs/b.md"),
                read: None,
                answer: Answer::Read
            },
            times::now()
        )
        .is_empty(),
        "no open of that path"
    );
    assert!(
        f.update(
            Msg::Opened {
                ticket: ticket + 1,
                path: path.clone(),
                read: None,
                answer: Answer::Read
            },
            times::now()
        )
        .is_empty(),
        "no ask of the open"
    );
    assert_eq!(f.opening(), Some(&path), "the open still waits");
    let said = f.update(
        Msg::Opened {
            ticket,
            path: path.clone(),
            read: None,
            answer: Answer::Refused("busy".into()),
        },
        times::now(),
    );
    let then = [
        Out::Shown { write: true },
        Out::Unreadable {
            path: path.clone(),
            why: "busy".into(),
        },
    ];
    assert!(
        said.ends_with(&then),
        "the open shows, then why it was not read: {said:?}"
    );
    assert_eq!((f.current(), f.opening()), (Some(&path), None));
    assert!(
        f.update(
            Msg::Opened {
                ticket,
                path,
                read: None,
                answer: Answer::Read
            },
            times::now()
        )
        .is_empty(),
        "the open is done"
    );
    fake_disk::remove_dir_all(&root);
}

// A6W-140: a move of the view by hand takes the place of the open of the document that shows, and
// keeps the place of an open of another document for that document.
#[test]
fn a_move_by_hand_takes_only_the_place_of_the_document_that_shows() {
    use crate::core::docs::navigation::library::Msg;
    use crate::core::shared::Place;
    let (root, mut f) = repo("by-hand");
    let _ = f.open(root.join("code.rs"), testing::now());
    f.update(Msg::WhenOpen(Place::Line(8)), times::now());
    assert!(f.update(Msg::ByHand, times::now()).is_empty());
    assert_eq!(
        f.place(),
        Some(&Place::Line(8)),
        "the place waits for the other document"
    );
    f.update(Msg::DropOpen, times::now());
    f.update(Msg::WhenOpen(Place::Line(9)), times::now());
    assert!(
        f.update(Msg::ByHand, times::now()).is_empty(),
        "nobody waits for the place"
    );
    assert_eq!(f.place(), None, "the user moved the view");
    fake_disk::remove_dir_all(&root);
}

// VIEW-1: the view gives what the root and the screen read of the library: the open document and
// the one that opens, the notes, the question and the held key.
#[test]
fn the_view_gives_what_the_root_reads() {
    use crate::core::docs::navigation::library::Msg;
    let (root, mut f) = repo("view");
    let shown = f.current().cloned();
    let _ = f.open(root.join("code.rs"), testing::now());
    let view = f.view();
    assert_eq!(
        (view.current, view.opening),
        (shown.as_ref(), Some(&root.join("code.rs")))
    );
    assert_eq!(
        (view.notes_dir, view.root),
        (root.join("docs").as_path(), root.as_path())
    );
    assert!(
        view.prompt.is_none() && !view.confirm && view.peek.is_none() && view.peek_ends.is_none()
    );
    let at = testing::now();
    f.update(
        Msg::PeekHold {
            other: shared::Other::Main,
        },
        at_instant(at),
    );
    assert_eq!(f.view().peek, Some(shared::Other::Main));
    assert!(
        f.view().peek_ends.is_some_and(|end| end > at),
        "the key counts as up later"
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-29, FILES-100: zendo looks whether the recap of the worktree is out of date at most every
// ten minutes, and the view gives the time of the next look; a change of the base makes the next
// look go now.
#[test]
fn the_recap_of_the_worktree_is_checked_at_most_every_ten_minutes() {
    use crate::core::docs::navigation::library::{Cmd, Msg, RECAP_EVERY};
    let (root, mut f) = repo("recap-check");
    let at = testing::now();
    let recap = || Msg::Recap {
        wt: ".worktrees/1".into(),
        base: None,
        name: "main".into(),
    };
    let diff = Out::Do(Cmd::WorktreeDiff {
        root: root.clone(),
        wt: ".worktrees/1".into(),
        base: None,
        name: "main".into(),
    });
    assert_eq!(f.recap_next(), None, "no look yet: it goes now");
    assert_eq!(f.update(recap(), at_instant(at)), slice::from_ref(&diff));
    assert_eq!(f.recap_next(), Some(at + RECAP_EVERY));
    assert!(
        f.update(
            recap(),
            at_instant(at + RECAP_EVERY - Duration::from_secs(1))
        )
        .is_empty(),
        "too soon"
    );
    assert_eq!(
        f.update(recap(), at_instant(at + RECAP_EVERY)),
        slice::from_ref(&diff)
    );
    f.update(Msg::RecapAgain, times::now());
    assert_eq!(f.recap_next(), None, "the base changed");
    assert_eq!(f.update(recap(), at_instant(at + RECAP_EVERY)), [diff]);
    fake_disk::remove_dir_all(&root);
}

// STRUCT-1, STRUCT-13, LENGTH-1, FIND-34: the library answers what `project-structure.toml` says, with plain
// data: the templates with the folders that use them, the rules and the word limit of a file, the
// forms of a requirement ID; with no structure it says nothing.
#[test]
fn the_library_answers_what_the_structure_says() {
    let (root, mut f) = repo("structure-answers");
    assert!(
        f.templates().is_empty()
            && f.rules_for(Path::new("docs/a.md")).is_empty()
            && f.tag_patterns().is_empty()
    );
    assert!(!f.view().has_structure, "no structure yet");
    let text = "[project]\nclaude = \"be brief\"\ntag_patterns = ['[A-Z]+-\\d+']\n\n[[entry]]\npath = \"docs\"\nwords = 500\ntemplate = \"docs/t.md\"\n";
    let structure = toml::from_str(text).expect("a structure");
    let _ = f.structure_loaded(StructureNow {
        structure: Some(Ok(structure)),
        issues: 0,
        seen: None,
    });
    assert!(f.view().has_structure);
    assert_eq!(
        f.templates(),
        [("docs/t.md".to_string(), "docs".to_string())]
    );
    assert!(f.rules_for(Path::new("docs/a.md")).contains("be brief"));
    assert_eq!(
        (
            f.words_for(Path::new("docs/a.md")),
            f.words_for(Path::new("code.rs"))
        ),
        (Some(500), None)
    );
    assert_eq!(f.tag_patterns(), ["[A-Z]+-\\d+"]);
    assert_eq!(f.titles().len(), 2, "the notes with their titles");
    fake_disk::remove_dir_all(&root);
}

// The actions `read.next_note` and `read.prev_note`, which no requirement of docs/zendo covers:
// the step to the next or the previous note stays within the notes, from the open one, and tells
// that a note shows; with no notes nothing steps.
#[test]
fn a_step_to_a_note_stays_within_the_notes() {
    use crate::core::docs::navigation::library::Msg;
    let (root, mut f) = repo("step-note");
    let first = f.notes()[0].path.clone();
    let last = f.notes()[1].path.clone();
    assert_eq!(f.current(), Some(&first));
    assert_eq!(
        f.update(Msg::StepNote(-1), times::now()),
        [Out::Stepped],
        "before the first: the first"
    );
    assert_eq!(f.current(), Some(&first));
    assert_eq!(
        f.update(Msg::StepNote(5), times::now()),
        [Out::Stepped],
        "past the last: the last"
    );
    assert_eq!(f.current(), Some(&last));
    let mut empty = Library::blank(root.clone(), root.join("none"), times::now());
    assert!(
        empty.update(Msg::StepNote(1), times::now()).is_empty(),
        "no notes"
    );
    fake_disk::remove_dir_all(&root);
}

// COMP-6, SUB-3, TICKET-1: the library asks the runtime with its own commands: a look goes with
// the notes folder, the open document and the number of the next look; the folders of a question,
// the marks of the tree and the changes of a worktree go up as commands of the library.
#[test]
fn the_library_asks_with_its_commands() {
    use crate::core::docs::navigation::library::{Cmd, Msg};
    let (root, mut f) = repo("commands");
    let open = f.current().cloned();
    let look = Look {
        root: root.clone(),
        ..Default::default()
    };
    let said = f.update(Msg::Look(Box::new(look)), times::now());
    let [Out::Do(Cmd::LookAtDisk(look))] = &said[..] else {
        panic!("a look: {said:?}")
    };
    assert_eq!(
        (&look.notes, &look.open, look.number),
        (&root.join("docs"), &open, 1)
    );
    assert!(
        f.update(Msg::Look(Box::default()), times::now())
            .iter()
            .any(|out| matches!(out, Out::Do(Cmd::LookAtDisk(l)) if l.number == 2)),
        "the next look"
    );
    f.ask(FilePrompt::NewFile("docs/d".into()));
    assert_eq!(
        f.update(Msg::WantFolders, times::now()),
        [Out::Do(Cmd::ListFolders {
            root: root.clone(),
            parent: "docs".into()
        })]
    );
    let mark = f.update(
        Msg::Mark {
            root: root.clone(),
            known: Vec::new(),
        },
        times::now(),
    );
    assert!(
        matches!(&mark[..], [Out::Do(Cmd::HashFiles { .. })]),
        "{mark:?}"
    );
    let again = f.update(
        Msg::Mark {
            root: root.clone(),
            known: Vec::new(),
        },
        times::now(),
    );
    assert!(
        matches!(
            &again[..],
            [
                Out::Cancel(LibraryAsked::Marks, _),
                Out::Do(Cmd::HashFiles { .. })
            ]
        ),
        "the old ask goes: {again:?}"
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-38, SESSIONS-23: what a look found counts for the active agent session that the root told
// last: the worktree of another session that comes is no change, the one of the session that goes
// is one.
#[test]
fn a_look_counts_for_the_session_that_the_root_told() {
    use crate::core::docs::navigation::library::Msg;
    let (root, mut f) = repo("session");
    let look = |number: u64, worktrees: &[usize]| {
        Box::new(Seen {
            number,
            worktrees: worktrees.iter().copied().collect(),
            ..Seen::default()
        })
    };
    let changed = |said: Vec<Out>| {
        said.iter()
            .any(|out| matches!(out, Out::Seen(c) if c.worktree))
    };
    assert!(
        !changed(f.update(Msg::Seen(look(1, &[1])), times::now())),
        "session 0 has no worktree"
    );
    f.update(Msg::Session(1), times::now());
    assert!(
        changed(f.update(Msg::Seen(look(2, &[])), times::now())),
        "the worktree of session 1 went"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-9, DOC-27, COMP-4: the open of a file longer than the budget shows, and then tells that it
// shows from the windows of a large document, with the height of the screen that its answer
// brought; the actions that need the whole text are refused with the budget in KB (no requirement
// states these words). The command of an open has the wrap that the parent gave.
#[test]
fn a_large_file_that_opens_tells_its_budget() {
    use crate::core::docs::navigation::library::{Answer, Cmd, Msg};
    use crate::core::shared::{Visible, Wrap};
    let (root, mut f) = repo("large");
    let path = root.join("code.rs");
    let Some(Out::Open { ticket, .. }) = f.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    let (wrap, visible) = (
        Wrap::Prose(70),
        Visible {
            line: 3,
            lead: 1,
            height: 20,
            margin: 5,
        },
    );
    let ask = f.update(
        Msg::Ask {
            ticket,
            path: path.clone(),
            text: None,
            wrap,
            visible,
        },
        times::now(),
    );
    assert_eq!(
        ask,
        [Out::Do(Cmd::OpenDocument {
            ticket,
            path: path.clone(),
            text: None,
            wrap,
            visible
        })]
    );
    let said = f.update(
        Msg::Opened {
            ticket,
            path: path.clone(),
            read: None,
            answer: Answer::Large {
                budget: 1024,
                height: 20,
            },
        },
        times::now(),
    );
    // The open that the library did not know loads the documents again: the load waits, first.
    let load = said.iter().find_map(|o| match o {
        Out::Load { ticket, .. } => Some(*ticket),
        _ => None,
    });
    assert_eq!(said.first(), Some(&Out::LoadWaits(load)), "{said:?}");
    assert!(
        said.ends_with(&[
            Out::Shown { write: false },
            Out::Large {
                path,
                budget: 1024,
                height: 20
            },
        ]),
        "{said:?}"
    );
    assert_eq!(
        f.refused(),
        Some("the file is larger than 1 KB: zendo shows it from the disk"),
        "the actions that need the whole text say why"
    );
    fake_disk::remove_dir_all(&root);
}

// DOC-9, COMP-4: a large file of a budget of 1 MB or more names its budget in MB in the words that
// refuse the actions that need the whole text (no requirement states these words).
#[test]
fn a_large_file_of_megabytes_names_its_budget_in_mb() {
    use crate::core::docs::navigation::library::{Answer, Msg};
    let (root, mut f) = repo("large-mb");
    let path = root.join("big.log");
    let Some(Out::Open { ticket, .. }) = f.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    let budget = 3 << 20;
    let said = f.update(
        Msg::Opened {
            ticket,
            path: path.clone(),
            read: None,
            answer: Answer::Large { budget, height: 5 },
        },
        times::now(),
    );
    let load = said.iter().find_map(|o| match o {
        Out::Load { ticket, .. } => Some(*ticket),
        _ => None,
    });
    assert_eq!(said.first(), Some(&Out::LoadWaits(load)), "{said:?}");
    assert!(
        said.ends_with(&[Out::Large {
            path,
            budget,
            height: 5
        }]),
        "{said:?}"
    );
    assert_eq!(
        f.refused(),
        Some("the file is larger than 3 MB: zendo shows it from the disk")
    );
    fake_disk::remove_dir_all(&root);
}

// TICKET-6, ADR 0009, DOC-9: a command of the library tells the ticket that a cancel names, whether
// its order among the commands counts, whether it goes with the commands of the root, and the open
// takes the part of the screen of a place that came after it.
#[test]
fn a_command_of_the_library_tells_its_ticket_and_its_lane() {
    use crate::core::docs::Cmd as DocsCmd;
    use crate::core::docs::navigation::library::Cmd;
    use crate::core::shared::library_io::Asked;
    use crate::core::shared::{Visible, Wrap};
    let ticket = shared::Latest::<()>::default().start().0;
    // The order and the lane of a command of the library, as the docs group tells them.
    let in_order = |c: &Cmd| DocsCmd::Library(c.clone()).library_in_order();
    let with_root = |c: &Cmd| DocsCmd::Library(c.clone()).with_root();
    let load = Cmd::LoadNotes {
        ticket,
        dir: "/r/docs".into(),
        extra: Vec::new(),
        open: None,
    };
    assert_eq!(
        (load.ticket(), in_order(&load), with_root(&load)),
        (Some((Asked::Notes, ticket)), true, false)
    );
    let marks = Cmd::HashFiles {
        ticket,
        root: "/r".into(),
        known: Vec::new(),
    };
    assert_eq!(
        (marks.ticket(), in_order(&marks), with_root(&marks)),
        (Some((Asked::Marks, ticket)), false, true)
    );
    let mut open = Cmd::OpenDocument {
        ticket: 1,
        path: "/r/a.md".into(),
        text: None,
        wrap: Wrap::Prose(80),
        visible: Visible::default(),
    };
    assert_eq!(
        (open.ticket(), in_order(&open), with_root(&open)),
        (None, false, false)
    );
    let now = Visible {
        line: 9,
        lead: 2,
        height: 30,
        margin: 7,
    };
    cmd::see_from(&mut open, path::Path::new("/r/b.md"), now);
    assert!(
        matches!(&open, Cmd::OpenDocument { visible, .. } if *visible == Visible::default()),
        "another open"
    );
    cmd::see_from(&mut open, path::Path::new("/r/a.md"), now);
    assert!(matches!(&open, Cmd::OpenDocument { visible, .. } if *visible == now));
    let look = Cmd::LookAtDisk(Look::default());
    assert!(with_root(&look) && !in_order(&look) && look.ticket().is_none());
}

// DOC-9, DOC-12, FILES-19, S71-21: the library decides after an open: the open document shows
// again at its top and asks nothing; write mode starts now on a document that shows, and when its
// open answers on one that opens; a document whose file could not be read takes no write mode.
#[test]
fn the_library_decides_what_follows_an_open() {
    use crate::core::docs::navigation::library::{Answer, Msg};
    let (root, mut f) = repo("after-open");
    let shown = f.current().cloned().expect("a note");
    assert_eq!(
        f.update(
            Msg::Open {
                path: shown.clone()
            },
            times::now()
        ),
        [Out::Again]
    );
    assert!(f.shows(&shown) && f.chosen() == Some(&shown));
    assert_eq!(
        f.update(Msg::WriteWhenOpen, times::now()),
        [Out::WriteNow],
        "nothing opens: write now"
    );
    let code = root.join("code.rs");
    let Some(Out::Open { ticket, .. }) = f.open(code.clone(), testing::now()) else {
        panic!("an open")
    };
    assert!(
        f.update(Msg::Open { path: code.clone() }, times::now())
            .is_empty(),
        "it opens already"
    );
    assert!(
        !f.shows(&shown) && f.chosen() == Some(&code),
        "the chosen file opens"
    );
    assert!(
        f.update(Msg::WriteWhenOpen, times::now()).is_empty(),
        "write mode waits for the open"
    );
    assert!(
        f.update(Msg::MayWrite, times::now()).is_empty(),
        "the shown file was read"
    );
    let why = "busy".to_string();
    f.update(
        Msg::Opened {
            ticket,
            path: code.clone(),
            read: None,
            answer: Answer::Refused(why.clone()),
        },
        times::now(),
    );
    f.update(
        Msg::Refused {
            path: code,
            why: why.clone(),
        },
        times::now(),
    );
    assert_eq!(
        f.update(Msg::MayWrite, times::now()),
        [Out::Unwritable(why)]
    );
    fake_disk::remove_dir_all(&root);
}

// MSG-3 (#302): the library takes the time of the message of the root as a parameter of its update,
// and each part the form that it needs: an open starts at the instant, a text of zendo has the local
// time, and the day of the Notes view is the day of the update.
#[test]
fn the_library_takes_the_time_of_its_update() {
    use crate::core::docs::navigation::library::Msg;
    let (root, mut f) = repo("time");
    let at = times::now();
    let later = shared::At {
        instant: at.instant + Duration::from_secs(5),
        local: at.local + chrono::Duration::days(3),
    };
    f.update(
        Msg::Open {
            path: root.join("code.rs"),
        },
        later,
    );
    assert_eq!(
        f.loading().map(|(_, since)| since),
        Some(later.instant),
        "the open starts at the instant"
    );
    let path = root.join("docs/a.md");
    f.update(
        Msg::HasText {
            path: path.clone(),
            body: "# A\n\nnew\n".into(),
        },
        later,
    );
    assert_eq!(
        f.notes()
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.modified),
        Some(later.local),
        "the text of zendo has the local time"
    );
    f.update(Msg::Today, later);
    assert_eq!(f.today(), later.today(), "the day of the update");
    fake_disk::remove_dir_all(&root);
}

// FILES-45, FILES-46: the library tells when the hold of the key of another version ends, so that
// the root makes the rows of the version of the session again; a repeat, or a key with no hold,
// tells nothing.
#[test]
fn the_end_of_a_hold_tells_it() {
    use crate::core::docs::navigation::library::Msg;
    use crate::core::shared::Other;
    let (root, mut f) = repo("peek-ended");
    let now = times::now;
    f.update(Msg::PeekHold { other: Other::Main }, now());
    let repeat = f.update(
        Msg::PeekKey {
            up: false,
            held: true,
        },
        now(),
    );
    assert!(
        !repeat.contains(&Out::PeekEnded),
        "the key repeats: {repeat:?}"
    );
    let up = f.update(
        Msg::PeekKey {
            up: true,
            held: true,
        },
        now(),
    );
    assert!(up.contains(&Out::PeekEnded), "the key went up: {up:?}");
    let none = f.update(
        Msg::PeekKey {
            up: true,
            held: true,
        },
        now(),
    );
    assert!(!none.contains(&Out::PeekEnded), "no key is held: {none:?}");
    fake_disk::remove_dir_all(&root);
}

// DOC-9, DOC-12: the place of an open waits while a document opens; it goes to the reader when no
// document opens.
#[test]
fn the_place_waits_while_a_document_opens() {
    use crate::core::docs::navigation::library::Msg;
    use crate::core::shared::Place;
    let (root, mut f) = repo("place-waits");
    let now = times::now;
    let _ = f.open(root.join("code.rs"), testing::now());
    f.update(Msg::WhenOpen(Place::Line(4)), now());
    assert!(
        f.update(Msg::TakePlace, now()).is_empty(),
        "the document opens"
    );
    assert_eq!(f.place(), Some(&Place::Line(4)), "the place waits");
    f.update(Msg::DropOpen, now());
    f.update(Msg::WhenOpen(Place::Line(5)), now());
    assert_eq!(
        f.update(Msg::TakePlace, now()),
        [Out::Place(Place::Line(5))]
    );
    fake_disk::remove_dir_all(&root);
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime asks to open a file, to open it in its tab and
// to move it; the library tells its parent, which does each, and opens nothing itself.
#[test]
fn the_requests_of_the_runtime_go_to_the_parent() {
    use shared::FileRequest as Request;
    let mut f = Library::blank(
        PathBuf::from("/repo"),
        PathBuf::from("/repo/docs"),
        times::now(),
    );
    let a = PathBuf::from("/repo/a.md");
    let requests = [
        Request::OpenFile(a.clone()),
        Request::OpenInTab {
            path: a.clone(),
            line: Some(3),
        },
    ];
    for request in requests {
        let told = f.update(library::Msg::Request(request.clone()), times::now());
        assert_eq!(told, [Out::Request(request)]);
    }
    let view = f.view();
    assert!(
        view.current.is_none() && view.opening.is_none(),
        "the library opens nothing itself"
    );
}

// DOC-9, TICKET-1, WRITE-17 (#217): the answer of an open that could not read its file asks for no
// load: the load would read the file again and wait for its lock a second time. The answer of an
// open that read it, or found no file, asks for it, so that the loads look at the file.
#[test]
fn an_answer_that_refused_the_file_asks_for_no_load() {
    use crate::core::docs::navigation::library::{Answer, Msg};
    let load_after = |name: &str, answer: Answer| {
        let (root, mut f) = repo(name);
        let Some(Out::Open { ticket, path, .. }) = f.open(root.join("unknown.md"), testing::now())
        else {
            panic!("an open")
        };
        let said = f.update(
            Msg::Opened {
                ticket,
                path,
                read: None,
                answer,
            },
            times::now(),
        );
        fake_disk::remove_dir_all(&root);
        said.iter().any(|out| matches!(out, Out::Load { .. }))
    };
    assert!(
        !load_after("open-refused-no-load", Answer::Refused("busy".into())),
        "a refused file asks for no load"
    );
    assert!(
        load_after("open-read-load", Answer::Read),
        "a file that is not there asks for a load"
    );
    assert!(
        load_after(
            "open-large-load",
            Answer::Large {
                budget: 1000,
                height: 10
            }
        ),
        "a large file asks for a load"
    );
}

/// The files of the docs group itself under `src/core`: `docs/mod.rs` and its private parts, not
/// the files of its children. A child is a module that `mod.rs` declares with a visibility other
/// than private or `pub(self)`, the rule of `pillars::declared` of
/// `crates/zendo-checks/tests/governance`, which this crate cannot call.
fn group_files() -> Vec<String> {
    let docs = path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core/docs");
    let file = syn::parse_file(&files::read_to_string(docs.join("mod.rs")).unwrap()).unwrap();
    let children: Vec<String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Mod(m) => match &m.vis {
                syn::Visibility::Public(_) => Some(m.ident.to_string()),
                syn::Visibility::Restricted(r) if !r.path.is_ident("self") => {
                    Some(m.ident.to_string())
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    files::read_dir(&docs)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter(|p| {
            !children
                .iter()
                .any(|c| p.file_stem().is_some_and(|s| s == c.as_str()))
        })
        .map(|p| format!("docs/{}", p.file_name().unwrap().to_string_lossy()))
        .collect()
}

/// The `pub` functions that read the files under `src/core` of `names`, with the text of each.
fn getters_of(names: &[&str]) -> Vec<(String, String)> {
    fn walk(p: &path::Path, out: &mut Vec<path::PathBuf>) {
        if files::is_dir(p) {
            for e in files::read_dir(p).unwrap().flatten() {
                walk(&e.path(), out);
            }
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p.to_path_buf());
        }
    }
    let base = path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core");
    let mut files = Vec::new();
    names.iter().for_each(|n| walk(&base.join(n), &mut files));
    files
        .iter()
        .filter(|f| !f.to_string_lossy().ends_with("_tests.rs"))
        .map(|f| (f.display().to_string(), files::read_to_string(f).unwrap()))
        .collect()
}

// COMP-2: the root reads the facts of the open note (its path, text, title and times) by the
// questions of the library, and no getter of the library, of the docs group or of `info` hands
// out the `Note` of a child.
#[test]
fn no_getter_hands_the_root_a_note() {
    let group = group_files();
    let mut names = vec![
        "docs/navigation/library.rs",
        "docs/navigation/library",
        "app/info.rs",
    ];
    names.extend(group.iter().map(String::as_str));
    let found: Vec<String> = getters_of(&names)
        .into_iter()
        .flat_map(|(file, text)| {
            text.lines()
                .filter(|l| {
                    let l = l.trim_start();
                    l.starts_with("pub fn ") || l.starts_with("pub(in crate::core) fn ")
                })
                .filter(|l| {
                    l.split("->").nth(1).is_some_and(|r| {
                        r.contains("&Note") || r.contains("&'a Note") || r.contains("&Vec<Note>")
                    })
                })
                .map(|l| format!("{file}: {}", l.trim()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(found, Vec::<String>::new(), "getters that hand out a Note");
}

// VIEW-1: the facts of the document on the screen are plain data of the open note: its path,
// text, title and number of lines, and none with no note.
#[test]
fn the_facts_of_the_open_note_are_its_path_text_and_lines() {
    let (root, mut f) = repo("facts");
    let first = root.join("docs/a.md");
    open_now(&mut f, first.clone());
    let facts = f.note_facts().expect("the facts of the open note");
    assert_eq!(
        (facts.path, facts.body, facts.lines),
        (first.as_path(), "# A\n\nfirst\n", 3),
        "the facts are those of the open note"
    );
    assert_eq!(facts.title, "A");
    f.current = None;
    assert!(f.note_facts().is_none(), "no note, no facts");
    fake_disk::remove_dir_all(&root);
}

// FILES-45, FILES-48, seam 4: a held key of another version asks for that version of the open
// document, from the root of the repository: the library takes the path of the document itself.
// The text that comes while the key is held shows; with no open document nothing is asked.
#[test]
fn a_held_key_asks_for_the_other_version_of_the_open_document() {
    use crate::core::docs::navigation::library::Msg;
    use crate::core::shared::Other;
    use crate::core::shared::disk::Source;
    let (root, mut f) = repo("peek-asks");
    let doc = f.current().cloned().expect("an open document");
    let rel = doc.strip_prefix(&root).unwrap().display().to_string();
    let outs = f.update(Msg::PeekHold { other: Other::Main }, times::now());
    let asked = outs.into_iter().find_map(|o| match o {
        Out::Peek {
            other: Other::Main,
            ticket,
            source,
        } => Some((ticket, source)),
        _ => None,
    });
    let (ticket, source) = asked.expect("the read of the other version");
    let main = Source::Main {
        root: root.clone(),
        doc: rel,
    };
    assert_eq!(source, main);
    let read = Msg::PeekRead {
        ticket,
        other: Other::Main,
        text: Some("# Main\n".into()),
    };
    f.update(read, times::now());
    assert_eq!(f.note().map(|n| n.body()), Some("# Main\n"));
    fake_disk::remove_dir_all(&root);
}

// FILES-45, FILES-48, seam 4: an open path with `..` inside the repository gets its other version,
// as its lexical path names it.
#[test]
fn a_held_key_asks_for_the_other_version_of_a_path_with_dots() {
    use crate::core::docs::navigation::library::Msg;
    use crate::core::shared::Other;
    use crate::core::shared::disk::Source;
    let (root, mut f) = repo("peek-dots");
    f.current = Some(root.join("docs/../code.rs"));
    let outs = f.update(Msg::PeekHold { other: Other::Main }, times::now());
    let source = outs.into_iter().find_map(|o| match o {
        Out::Peek { source, .. } => Some(source),
        _ => None,
    });
    let main = Source::Main {
        root: root.clone(),
        doc: "code.rs".into(),
    };
    assert_eq!(source, Some(main));
    fake_disk::remove_dir_all(&root);
}

// A6W-91, S76-22, COMP-8: a load that the library asks names the open note, when the notes have
// it, so the parent asks for its text with no read of the library; with no open document it names
// none.
#[test]
fn a_load_names_the_open_note() {
    let (root, mut f) = repo("load-open");
    let note = root.join("docs/a.md");
    open_now(&mut f, note.clone());
    let outs = f.update(library::Msg::Reload, times::now());
    assert!(
        matches!(&outs[..], [Out::LoadWaits(_), Out::Load { open: Some(p), .. }] if *p == note),
        "{outs:?}"
    );
    f.current = None;
    let outs = f.update(library::Msg::Reload, times::now());
    assert!(
        matches!(&outs[..], [Out::LoadWaits(_), Out::Load { open: None, .. }]),
        "{outs:?}"
    );
    fake_disk::remove_dir_all(&root);
}

// S76-17, S76-22, S76-28, COMP-8: the newest load tells the files that it saw, read or busy, and
// the files that it names as gone, for the marks of the failed writes; an older load tells
// nothing, so the parent asks no read of the library.
#[test]
fn the_newest_load_tells_the_files_that_it_saw() {
    let (root, mut f) = repo("load-saw");
    let reload = |f: &mut Library| match f.update(library::Msg::Reload, times::now())[..] {
        [Out::LoadWaits(_), Out::Load { ticket, .. }] => ticket,
        ref outs => panic!("a load: {outs:?}"),
    };
    let (older, newest) = (reload(&mut f), reload(&mut f));
    let note = root.join("docs/a.md");
    let (busy, gone) = (root.join("docs/busy.md"), root.join("docs/gone.md"));
    let notes: Vec<Note> = f
        .notes()
        .iter()
        .filter(|n| n.path == note)
        .cloned()
        .collect();
    let loaded = |ticket| library::Msg::Loaded {
        ticket,
        notes: notes.clone(),
        gone: vec![gone.clone()],
        waiting: Vec::new(),
        busy: vec![busy.clone()],
        held: None,
    };
    let saw = |outs: Vec<Out>| {
        outs.into_iter().find_map(|o| match o {
            Out::Saw { there, gone } => Some((there, gone)),
            _ => None,
        })
    };
    assert_eq!(
        saw(f.update(loaded(older), times::now())),
        None,
        "an older load"
    );
    let told = saw(f.update(loaded(newest), times::now()));
    assert_eq!(
        told,
        Some((vec![note.clone(), busy.clone()], vec![gone.clone()]))
    );
    fake_disk::remove_dir_all(&root);
}

// FILES-58, FILES-69, COMP-8: the library tells the tree the notes of the notes folder, with the
// day of today, when they or the day changed since it told them last, so the parent keeps no count
// of the changes of the library.
#[test]
fn the_library_gives_the_notes_when_they_changed() {
    let (root, mut f) = repo("give-notes");
    let notes = |f: &mut Library| {
        let outs = f.update(library::Msg::GiveNotes, times::now());
        outs.into_iter().find_map(|out| match out {
            Out::Notes { notes, today } => Some((notes, today)),
            _ => None,
        })
    };
    let (first, today) = notes(&mut f).expect("the first load changed the notes");
    assert!(
        first.iter().any(|(rel, ..)| rel == Path::new("docs/a.md")),
        "{first:?}"
    );
    assert_eq!(today, f.today());
    assert_eq!(notes(&mut f), None, "nothing changed");
    f.update(library::Msg::NotesView, times::now());
    assert!(
        notes(&mut f).is_some(),
        "the Notes view lists them again, for the day of today"
    );
    fake_disk::remove_dir_all(&root);
}

// WRITE-31, COMP-3, COMP-7: the library tells each change of the load that waits, before the outs
// of the message that changed it, so the storage group keeps it with no read of the library, and
// the change of an update that one of those outs starts comes after it and stays: a
// new load, the answer of the newest load, and the failure of a load; a message that changes no
// load tells nothing of it.
#[test]
fn the_library_tells_each_change_of_the_load_that_waits() {
    let (root, mut f) = repo("load-waits");
    let waits = |outs: &[Out]| {
        let told: Vec<Option<Ticket>> = outs
            .iter()
            .filter_map(|o| match o {
                Out::LoadWaits(waiting) => Some(*waiting),
                _ => None,
            })
            .collect();
        let first = matches!(outs.first(), Some(Out::LoadWaits(_)));
        assert!(told.is_empty() || first, "the change comes first: {outs:?}");
        told
    };
    let outs = f.update(library::Msg::Reload, times::now());
    let Some(Out::Load { ticket, .. }) = outs.get(1).cloned() else {
        panic!("a load: {outs:?}");
    };
    assert_eq!(waits(&outs), [Some(ticket)]);
    let has_text = library::Msg::HasText {
        path: root.join("docs/a.md"),
        body: "# A\n".into(),
    };
    assert_eq!(waits(&f.update(has_text, times::now())), []);
    let loaded = library::Msg::Loaded {
        ticket,
        notes: f.notes().to_vec(),
        gone: Vec::new(),
        waiting: Vec::new(),
        busy: Vec::new(),
        held: None,
    };
    assert_eq!(waits(&f.update(loaded, times::now())), [None]);
    let outs = f.update(library::Msg::Reload, times::now());
    let Some(Out::Load { ticket, .. }) = outs.get(1).cloned() else {
        panic!("a load: {outs:?}");
    };
    let failed = library::Msg::LoadFailed {
        ticket,
        error: "no room".into(),
    };
    assert_eq!(waits(&f.update(failed, times::now())), [None]);
    fake_disk::remove_dir_all(&root);
}

// CLAUDE-9, CLAUDE-85, FAIL-1, COMP-4: the start instructions are the file of the repository as the
// last look found it; with no file, or only blanks in it, there are none: zendo has no words of its
// own for them. The old name alone is not read, and the library says so; a file of the new name
// that does not read is there, with its error (issue #78).
#[test]
fn the_start_instructions_come_from_their_file_and_not_from_the_old_name() {
    let (root, mut f) = repo("start_instructions");
    let mine = Seen {
        instructions: Some(Ok("my words".into())),
        old_prompt: true,
        ..Seen::default()
    };
    f.seen(mine, 0);
    let v = f.view();
    assert_eq!(
        (v.instructions, v.only_old_prompt),
        (Some("my words"), false)
    );
    let blank = Seen {
        instructions: Some(Ok(" \n".into())),
        ..Seen::default()
    };
    f.seen(blank, 0);
    assert_eq!(f.view().instructions, None, "only blanks: no instructions");
    f.seen(Seen::default(), 0);
    let v = f.view();
    assert_eq!(
        (v.instructions, v.only_old_prompt),
        (None, false),
        "no file"
    );
    let old = Seen {
        old_prompt: true,
        ..Seen::default()
    };
    f.seen(old, 0);
    let v = f.view();
    assert_eq!(
        (v.instructions, v.only_old_prompt),
        (None, true),
        "only the old name"
    );
    let unread = Seen {
        instructions: Some(Err("not UTF-8".into())),
        old_prompt: true,
        ..Seen::default()
    };
    f.seen(unread, 0);
    let v = f.view();
    assert_eq!(
        (v.instructions, v.only_old_prompt, v.instructions_error),
        (None, false, Some("not UTF-8")),
        "a file that does not read is there"
    );
    fake_disk::remove_dir_all(&root);
}
