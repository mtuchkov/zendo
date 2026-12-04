//! One parse for each run of code at a time (TICKET-10): a new window of a run whose parse runs
//! joins it, and the parse goes on to it before its next chunk; a parse that no window of the last
//! frame wants, or only windows that the cache has, stops before its next chunk. The real executor and the driver of the tests start the
//! parses the same way, and the end of a parse, also by a panic, frees its run.
use super::*;
use fill::fill_while;
use std::sync::{Mutex, PoisonError};

/// The highlight that `update` asks for, as a command (DOC-3, ASYNC-4): the asks of the windows of
/// a frame, which name each run that a window wants; the asks again of runs whose parse needs more
/// lines; and, in the runtime, the parse of one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Highlight {
    Frame(Vec<Ask>),
    Lines(Vec<Ask>),
    Run(u64, Ask),
}

/// The parse that runs for a run: the number of the last frame that wanted it, and its newest ask.
#[derive(Debug)]
pub(super) struct Runner {
    frame: u64,
    ask: Ask,
}

impl Decor {
    /// The parses that the asks of `highlight` start now, each with its run: one for each run with
    /// no parse whose window the cache does not have. A run whose parse runs takes the newest ask
    /// instead. The asks of a frame leave each other run unwanted, so that its parse stops.
    pub fn begin(&mut self, highlight: &Highlight) -> Vec<(u64, Ask)> {
        let asks = match highlight {
            Highlight::Frame(asks) => {
                self.frame += 1;
                asks
            }
            Highlight::Lines(asks) => asks,
            Highlight::Run(..) => return Vec::new(),
        };
        let mut out = Vec::new();
        for ask in asks {
            if self.off(&ask.lang, ask.every) {
                continue;
            }
            let (id, covered) = (run_id(ask), self.covers(ask));
            // Only a window that the cache does not have keeps the parse of its run wanted, and the
            // parse goes on to it (D25-8).
            match (self.runs.get_mut(&id), covered) {
                (_, true) => {}
                (Some(runner), false) => (runner.frame, runner.ask) = (self.frame, ask.clone()),
                (None, false) => {
                    self.runs.insert(id, Runner { frame: self.frame, ask: ask.clone() });
                    out.push((id, ask.clone()));
                }
            }
        }
        out
    }

    /// The parses that run.
    pub fn parses(&self) -> usize {
        self.runs.len()
    }

    /// Whether a window of the last frame wants the run `id`.
    fn wanted(&self, id: u64) -> bool {
        self.runs.get(&id).is_some_and(|r| r.frame == self.frame)
    }
}

/// The parse of a run, while it lives: its end by a panic frees the run (D25-5); a parse that ends
/// well frees it itself, under the lock with which it saw no newer ask.
pub struct Running<'a> {
    decor: &'a Mutex<Decor>,
    id: u64,
    armed: bool,
}

impl<'a> Running<'a> {
    /// The parse of the run `id`, which `begin` started.
    pub fn new(decor: &'a Mutex<Decor>, id: u64) -> Self {
        Running { decor, id, armed: true }
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.decor.lock().unwrap_or_else(PoisonError::into_inner).runs.remove(&self.id);
        }
    }
}

/// The parse of the run `id` from the ask `ask`, then from each newer ask that a window gave the
/// run while it ran, until it has each of them or no window wants it (TICKET-10).
pub fn run(decor: &Mutex<Decor>, id: u64, mut ask: Ask) -> Filled {
    let mut running = Running::new(decor, id);
    let lock = || decor.lock().unwrap_or_else(PoisonError::into_inner);
    let mut new = false;
    loop {
        // A parse stops before its next chunk when no window wants the run, or when a newer window
        // asks: it goes on to the newer one at once, which gets its answer when its chunks are done
        // (D25-8); a parse that stopped goes on when a window wants the run again since.
        let mut stopped = false;
        let filled = fill_while(decor, &ask, &mut || {
            let d = lock();
            let go = d.wanted(id) && d.runs.get(&id).is_some_and(|r| r.ask == ask);
            stopped |= !go;
            go
        });
        let mut d = lock();
        match (filled, d.runs.get(&id).map(|r| r.ask.clone())) {
            (Filled::Lines { prefix, at }, _) => {
                d.runs.remove(&id);
                running.armed = false;
                return Filled::Lines { prefix, at };
            }
            (filled, Some(newer)) if (newer != ask || stopped) && d.wanted(id) => (ask, new) = (newer, new || filled == Filled::New),
            (filled, _) => {
                d.runs.remove(&id);
                running.armed = false;
                return if new || filled == Filled::New { Filled::New } else { Filled::Nothing };
            }
        }
    }
}
