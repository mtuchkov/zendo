//! The starter of the subscriptions (PILLAR-12): the sources of the platform with the outlets of
//! their owners, and beside them the sources of the pillars: the process tree and the message
//! board of the agent, and the plugin folder of the syntaxes. Each source sends the answers of its
//! owner through the sink of that owner (ADR 0043); the platform names no pillar (PILLAR-18).
use crate::core::agent;
use crate::core::app::{Msg, Sub};
use crate::core::machine::syntax_ask;
use crate::core::shared::board::{BoardNews, BoardWatch};
use crate::runtime::agent::sources_polled::{watch_board, watch_procs};
use crate::runtime::machine::syntax_watch;
use crate::runtime::platform::disk_look;
use crate::runtime::platform::sources::{Sinks, Sources, Start, Watched, follow};
use crate::runtime::platform::tree_watch;
use crate::runtime::sink::Sink;
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

/// The sources of the subscriptions of the core into the queue of the loop `queue`: the sources of
/// the platform, the starter of the sources of the pillars, and the look at the disk of the
/// documents.
pub fn sources(queue: UnboundedSender<Msg>) -> Sources {
    let sinks = Sinks {
        seen: Sink::outlet(&queue),
        failed: Sink::outlet(&queue),
        tree: tree_watch::Sinks {
            tree: Sink::outlet(&queue),
            limit: Sink::outlet(&queue),
            failed: Sink::outlet(&queue),
        },
    };
    Sources::new(sinks, Box::new(Starter::new(&queue)), disk_look::look)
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

impl Start for Starter {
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
