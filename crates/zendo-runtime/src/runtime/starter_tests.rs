//! The starter of the sources of the pillars, alone.
use super::PtySubs;
use super::Starter;
use crate::core::agent;
use crate::core::app::Sub;
use crate::core::shared::board::BoardWatch;
use crate::runtime::platform::sources::{Ptys, Start};
use std::path::PathBuf;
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
