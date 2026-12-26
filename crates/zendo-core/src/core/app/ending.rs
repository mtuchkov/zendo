//! The ending of the loop as a component (COMP-1, WRITE-7): the loop tells the core that it leaves
//! at an error of its draw, and that the writes of the exit ended; its parent, the leaving group,
//! passes the steps of the quit up to the root, which runs them, and the ending keeps what they
//! decided, which the loop reads through a query of the root (CORE-3).

/// What the core knows of the ending: whether the steps of the quit ended zendo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ending {
    ends: bool,
}

/// What the ending shows to the loop (VIEW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The steps of the quit ended zendo: the loop ends.
    pub ends: bool,
}

/// A message of the ending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The loop leaves with no exit, at an error of its draw: the texts that wait go to the
    /// writer, as at a quit (WRITE-7).
    WayOut,
    /// The writes of the exit ended, or its time limit did: the steps of the quit run (WRITE-7).
    Settle,
    /// Quit, as the quit key does, also when a quit is asked already: a step of a test with no
    /// key (decision D3 of #188).
    Quit,
    /// The run ends with no steps of the quit, as a test ends it: the actions that wait get their
    /// events, and the log is written (RESP-9, TELEM-9).
    EndActions,
    /// The steps of the quit decided: zendo ends, or it stays open (SESSIONS-6). Only the core
    /// sends it, with what its steps of the quit decided; the runtime cannot build it (CORE-3).
    Settled(Decided),
}

/// What the steps of the quit decided: true when zendo ends. Only the core builds it, so the
/// runtime cannot end the loop with no steps of the quit (CORE-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decided(pub(in crate::core) bool);

/// What the ending tells its parent (COMP-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Quit, as the quit key does; with no `again`, unless a quit is asked already.
    Quit { again: bool },
    /// The actions that wait get their events (RESP-9).
    EndActions,
    /// Run the steps of the quit, and tell the ending what they decided.
    Settle,
}

impl Ending {
    /// Take the message `msg` of the parent.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::WayOut => vec![Out::Quit { again: false }],
            Msg::Quit => vec![Out::Quit { again: true }],
            Msg::EndActions => vec![Out::EndActions],
            Msg::Settle => {
                self.ends = false;
                vec![Out::Settle]
            }
            Msg::Settled(Decided(ends)) => {
                self.ends = ends;
                Vec::new()
            }
        }
    }

    /// What the loop reads of the ending (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown { ends: self.ends }
    }
}

#[cfg(test)]
#[path = "ending_tests.rs"]
mod tests;
