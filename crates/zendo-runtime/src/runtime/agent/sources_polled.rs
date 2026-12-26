//! The sources that look on a clock: the process tree each second, and the message board four
//! times a second (SUB-3). Each runs on a thread of its own while its subscription stays, and
//! sends the answers of its owner through a sink of that owner (ADR 0043).
use crate::procs;
use crate::runtime::platform::sources::{EVERY, Watched, watched};
use crate::runtime::sink::Sink;
use std::time::{Duration, Instant};
use std::{process, thread};
use zendo_core::core::agent;
use zendo_core::core::shared::board::BoardNews;
use zendo_core::core::shared::board::BoardWatch;

/// The process tree: a scan each second (ADR 0009, ADR 0016, ADR 0023). A process that started
/// a moment ago has no child yet: the first scan comes after the wait, so that the label of a
/// new shell is the command that it runs (BG-1).
pub(in crate::runtime) fn watch_procs(groups: Watched<Vec<u32>>, sink: Sink<agent::Scan>) {
    loop {
        thread::sleep(EVERY);
        let Some(groups) = watched(&groups).filter(|_| !sink.is_closed()) else {
            return;
        };
        sink.send(scan(&groups));
    }
}

/// The board: a look at the journal and at the processes of the posts four times a second.
pub(in crate::runtime) fn watch_board(watch: Watched<BoardWatch>, sink: Sink<BoardNews>) {
    let mut eye = BoardEye::default();
    loop {
        thread::sleep(Duration::from_millis(250));
        let Some(watch) = watched(&watch).filter(|_| !sink.is_closed()) else {
            return;
        };
        if let Some(msg) = eye.look(&watch) {
            sink.send(msg);
        }
    }
}

/// What the source of the board saw last: the journal file with its size, and the posts whose
/// process runs; and the time of its last heartbeat.
#[derive(Default)]
pub struct BoardEye {
    seen: Option<((u64, u64), Vec<String>)>,
    beat: Option<Instant>,
}

impl BoardEye {
    /// One look: the heartbeat of this zendo each second (BOARD-22), and a message of the board
    /// link when the journal or the processes of the posts are different from the last look
    /// (BOARD-30).
    pub fn look(&mut self, watch: &BoardWatch) -> Option<BoardNews> {
        use crate::board::{Beat, Journal, now_ms, proc_alive};
        let journal = Journal::at(&watch.dir);
        if self.beat.is_none_or(|at| at.elapsed() >= EVERY) {
            self.beat = Some(Instant::now());
            let _ = journal.beat(&Beat {
                pid: process::id(),
                repo: watch.repo.clone(),
                at: now_ms(),
                sessions: watch.sessions.clone(),
            });
        }
        let alive: Vec<String> = watch
            .posts
            .iter()
            .filter(|(_, pid, start)| proc_alive(*pid, *start))
            .map(|(id, ..)| id.clone())
            .collect();
        let now = (journal.stamp(), alive.clone());
        (self.seen.as_ref() != Some(&now)).then(|| {
            self.seen = Some(now);
            BoardNews::Stirred(alive)
        })
    }
}

/// One scan of the process tree, with the groups of `groups` that are still there, as the
/// message of the background processes.
pub fn scan(groups: &[u32]) -> agent::Scan {
    let exist = groups
        .iter()
        .copied()
        .filter(|pgid| procs::group_exists(*pgid))
        .collect();
    agent::Scan::scanned(process::id(), procs::list(), exist)
}

#[cfg(test)]
#[path = "sources_polled_tests.rs"]
mod tests;
