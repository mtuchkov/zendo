//! The starter of the subscriptions (PILLAR-12): the sources of the platform with the outlets of
//! their owners, and beside them the sources of the pillars: the process tree and the message
//! board of the agent, and the plugin folder of the syntaxes. Each source sends the answers of its
//! owner through the sink of that owner (ADR 0043); the platform names no pillar (PILLAR-18).
use crate::core::agent;
use crate::core::app::{Msg, Sub};
use crate::core::machine::syntax_ask;
use crate::core::shared::board::{BoardNews, BoardWatch};
use crate::docs::tree;
use crate::runtime::agent::sources_polled::{watch_board, watch_procs};
use crate::runtime::docs::{disk_look, tree_git};
use crate::runtime::machine::syntax_watch;
use crate::runtime::platform::sources::{
    self, Knows, Own, Ptys, Sinks, Sources, Start, Watched, follow,
};
use crate::runtime::platform::tree_watch;
use crate::runtime::sink::Sink;
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

/// The sources of the subscriptions of the core into the queue of the loop `queue`: the sources of
/// the platform, the starter of the sources of the pillars, and the look at the disk of the
/// documents.
pub fn sources(queue: UnboundedSender<Msg>) -> Sources<Sub> {
    let sinks = Sinks {
        seen: Sink::outlet(&queue),
        failed: Sink::outlet(&queue),
        tree: tree_watch::Sinks {
            tree: Sink::outlet(&queue),
            limit: Sink::outlet(&queue),
            failed: Sink::outlet(&queue),
        },
    };
    let start = Box::new(Starter::new(&queue));
    Sources::new(sinks, start, own, KNOWS)
}

/// What the sources ask of the documents: the look at the disk, the scans of the tree with git, and
/// the notes and the named files of a scan (PILLAR-18).
pub(in crate::runtime) const KNOWS: Knows = Knows {
    look: disk_look::look,
    scan: tree_git::answer_walked,
    notes: tree::notes_of,
    notes_folders: tree::notes_folders,
    named: tree::named_of,
};

/// What a source of the platform follows in the subscription `sub`: a screen, the disk or the
/// tree; none for a source of a pillar or of a service.
pub fn own(sub: &Sub) -> Option<Own> {
    match sub {
        Sub::Pty(n) => Some(Own::Pty(*n)),
        Sub::Disk(look) => Some(Own::Disk(look.clone())),
        Sub::Tree(scan) => Some(Own::Tree(scan.clone())),
        _ => None,
    }
}

/// The sources of the screens of the terminals, each while the model subscribes to its screen.
#[derive(Default)]
pub struct PtySubs(sources::PtySubs);

impl PtySubs {
    /// Start the source of each new `Sub::Pty` of `wanted`, stop the one of each that is gone,
    /// and do not touch the others (SUB-2, SUB-4).
    pub fn sync(&mut self, wanted: &[Sub], ptys: &mut dyn Ptys) {
        let screens = wanted.iter().filter_map(|sub| match sub {
            Sub::Pty(n) => Some(*n),
            _ => None,
        });
        self.0.sync(screens, ptys);
    }
}

/// The sources of the pillars, each while its subscription stays.
struct Starter {
    procs: Option<Watched<Vec<u32>>>,
    board: Option<Watched<BoardWatch>>,
    syntaxes: Option<Watched<PathBuf>>,
    sinks: (Sink<agent::Scan>, Sink<BoardNews>, Sink<syntax_ask::Msg>),
}

impl Starter {
    fn new(queue: &UnboundedSender<Msg>) -> Self {
        Self {
            procs: None,
            board: None,
            syntaxes: None,
            sinks: (Sink::new(queue), Sink::new(queue), Sink::new(queue)),
        }
    }
}

impl Start<Sub> for Starter {
    /// The process tree for `Sub::Procs`, the board for the board of the agent, and the plugin
    /// folder of the syntaxes for `Sub::Syntaxes` (SUB-2, SUB-4).
    fn sync(&mut self, wanted: &[Sub]) {
        let groups = wanted.iter().find_map(|sub| match sub {
            Sub::Procs(groups) => Some(groups.clone()),
            _ => None,
        });
        let board = wanted.iter().find_map(|sub| match sub {
            Sub::Agent(agent::Sub::Board(watch)) => Some(watch.clone()),
            _ => None,
        });
        let syntaxes = wanted.iter().find_map(|sub| match sub {
            Sub::Syntaxes(dir) => Some(dir.clone()),
            _ => None,
        });
        let (procs, told, asks) = &self.sinks;
        follow(&mut self.procs, groups, procs, watch_procs);
        follow(&mut self.board, board, told, watch_board);
        follow(
            &mut self.syntaxes,
            syntaxes,
            asks,
            syntax_watch::watch_syntaxes,
        );
    }
}

#[cfg(test)]
#[path = "starter_tests.rs"]
mod tests;
