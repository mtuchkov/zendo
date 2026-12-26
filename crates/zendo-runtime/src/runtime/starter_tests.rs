//! The starter of the sources of the pillars, alone.
use super::{KNOWS, PtySubs, Starter, disk_look, own, tree, tree_git};
use crate::core::agent;
use crate::core::app::Sub;
use crate::core::shared::board::BoardWatch;
use crate::core::shared::disk::Look;
use crate::core::shared::tree::{Scan, Want};
use crate::runtime::platform::sources::{Own, Ptys, Start};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, slice};
use tokio::sync::mpsc;
use zendo_test_support::test_folder;

/// What the board of a test watches: a folder of its own, which the source can look at before it
/// ends.
fn watch() -> BoardWatch {
    let dir = test_folder::temp("zendo-starter-board");
    let _ = fs::remove_dir_all(&dir);
    BoardWatch {
        dir,
        repo: "repo".into(),
        posts: Vec::new(),
        sessions: Vec::new(),
    }
}

/// The plugin folder of the syntaxes of a test: a folder of its own.
fn syntaxes() -> PathBuf {
    let dir = test_folder::temp("zendo-starter-syntaxes");
    let _ = fs::remove_dir_all(&dir);
    dir
}

// SUB-2, SUB-4: the starter starts the source of a pillar for a new subscription, keeps it while
// the subscription stays, and stops it when the subscription is gone; the other sources do not
// start.
#[test]
fn a_source_of_a_pillar_starts_and_stops_with_its_subscription() {
    let (queue, _inbox) = mpsc::unbounded_channel();
    let mut starter = Starter::new(&queue);
    let board = Sub::Agent(agent::Sub::Board(watch()));
    starter.sync(slice::from_ref(&board));
    let watched = starter.board.clone().expect("the board source runs");
    assert!(starter.syntaxes.is_none(), "no syntaxes source");
    starter.sync(&[board, Sub::Procs(vec![7]), Sub::Syntaxes(syntaxes())]);
    assert!(
        starter
            .board
            .as_ref()
            .is_some_and(|now| Arc::ptr_eq(now, &watched)),
        "the board source stays"
    );
    assert!(starter.procs.is_some(), "the process tree source runs");
    let folder = starter.syntaxes.clone().expect("the syntaxes source runs");
    starter.sync(&[]);
    assert!(starter.board.is_none() && starter.procs.is_none());
    assert!(starter.syntaxes.is_none(), "the syntaxes source stops");
    assert!(watched.lock().unwrap().is_none(), "the board source ends");
    assert!(folder.lock().unwrap().is_none(), "the syntaxes source ends");
}

/// A fake service of the screens: it records each start and each stop of a source.
#[derive(Default)]
struct Record(Vec<String>);

impl Ptys for Record {
    fn start(&mut self, n: usize) {
        self.0.push(format!("start {n}"));
    }

    fn stop(&mut self, n: usize) {
        self.0.push(format!("stop {n}"));
    }
}

// SUB-2, SUB-4: the runtime compares the subscriptions after each step: a new screen starts its
// source, one that is gone stops it, one that stays is not touched, and another subscription
// starts no screen.
#[test]
fn a_source_of_a_screen_starts_and_stops_with_its_subscription() {
    let (mut subs, mut record) = (PtySubs::default(), Record::default());
    subs.sync(&[Sub::Pty(1)], &mut record);
    subs.sync(&[Sub::Pty(1), Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(1), Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(2)], &mut record);
    subs.sync(&[Sub::Pty(2), Sub::Procs(Vec::new())], &mut record);
    subs.sync(&[], &mut record);
    assert_eq!(record.0, ["start 1", "start 2", "stop 1", "stop 2"]);
}

/// A repository of a test with a notes folder beside it, where the notes, their folders and the
/// named files of a scan all differ: `a.md` is named and there, `gone.md` is named and not there,
/// and the notes folder has a note and a folder with a note.
fn notes_and_named() -> (Scan, Look) {
    let dir = test_folder::temp("zendo-starter-knows");
    let _ = fs::remove_dir_all(&dir);
    let (root, notes) = (dir.join("repo"), dir.join("notes"));
    let write = |path: &Path| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "# a note\n").unwrap();
    };
    [
        root.join("a.md"),
        notes.join("n.md"),
        notes.join("sub/m.md"),
    ]
    .iter()
    .for_each(|path| write(path));
    let scan = Scan {
        root: root.clone(),
        want: Want::Under {
            under: root.clone(),
            text: true,
        },
        notes: Some(notes.clone()),
        named: vec!["a.md".into(), "gone.md".into()],
    };
    let look = Look {
        root,
        notes,
        ..Look::default()
    };
    (scan, look)
}

// SUB-2, PILLAR-18: the table that the program gives the sources asks each question of the
// documents of its own function: the look and the scan of the runtime, the notes of a scan, their
// folders and the named files that are there. The scan has notes, folders and named files that
// differ, so a field with the function of another field fails.
#[test]
fn the_sources_of_the_program_ask_the_documents_their_own_questions() {
    let (scan, look) = notes_and_named();
    let (notes, folders, named) = (
        tree::notes_of(&scan),
        tree::notes_folders(&scan),
        tree::named_of(&scan),
    );
    assert!(
        notes != folders && notes != named && folders != named,
        "the test scan tells the three apart: {notes:?} {folders:?} {named:?}"
    );
    assert_eq!((KNOWS.notes)(&scan), notes, "the notes of a scan");
    assert_eq!((KNOWS.notes_folders)(&scan), folders, "the notes folders");
    assert_eq!(
        (KNOWS.named)(&scan),
        named,
        "the named files that are there"
    );
    assert_eq!((KNOWS.look)(&look), disk_look::look(&look), "the look");
    let (scanned, walk) = (KNOWS.scan)(scan.clone(), true);
    assert_eq!(scanned, tree_git::answer_walked(scan, true).0, "the scan");
    assert!(
        walk.is_some(),
        "the scan gives the walk that the watch follows"
    );
}

// SUB-2: a source of the platform follows the screens, the disk and the tree; each other
// subscription belongs to a pillar or to a service.
#[test]
fn the_platform_follows_the_screens_the_disk_and_the_tree() {
    let (scan, look) = notes_and_named();
    let rows = [
        (Sub::Pty(3), Some(Own::Pty(3))),
        (Sub::Disk(look.clone()), Some(Own::Disk(look))),
        (Sub::Tree(scan.clone()), Some(Own::Tree(scan))),
        (Sub::Procs(vec![7]), None),
        (Sub::Syntaxes(syntaxes()), None),
        (Sub::Agent(agent::Sub::Board(watch())), None),
    ];
    rows.into_iter().for_each(|(sub, want)| {
        let debug = |own: Option<Own>| own.map(|own| format!("{own:?}"));
        assert_eq!(debug(own(&sub)), debug(want), "{sub:?}");
    });
}
