//! The starter of the sources of the pillars, alone.
use super::Starter;
use crate::core::agent;
use crate::core::app::Sub;
use crate::core::shared::board::BoardWatch;
use crate::runtime::platform::sources::Start;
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
    starter.sync(&[board, Sub::Procs(vec![7])]);
    assert!(
        starter
            .board
            .as_ref()
            .is_some_and(|now| Arc::ptr_eq(now, &watched)),
        "the board source stays"
    );
    assert!(starter.procs.is_some(), "the process tree source runs");
    assert!(starter.syntaxes.is_none(), "no syntaxes source");
    starter.sync(&[]);
    assert!(starter.board.is_none() && starter.procs.is_none());
    assert!(watched.lock().unwrap().is_none(), "the board source ends");
}
