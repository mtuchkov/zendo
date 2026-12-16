//! The exit of the loop as a component (COMP-1, WRITE-7): the loop tells the core that it leaves
//! at an error of its draw, and that the writes of the exit ended; the parent runs the steps of the
//! quit, and the exit keeps what they decided, which the loop reads through a query of the root
//! (CORE-3).

/// What the core knows of the exit: whether the steps of the quit ended zendo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exit {
    ends: bool,
}

/// What the exit shows to the loop (VIEW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The steps of the quit ended zendo: the loop ends.
    pub ends: bool,
}

/// A message of the exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The loop leaves with no exit, at an error of its draw: the texts that wait go to the
    /// writer, as at a quit (WRITE-7).
    WayOut,
    /// The writes of the exit ended, or its time limit did: the steps of the quit run (WRITE-7).
    Settle,
    /// The steps of the quit decided: zendo ends, or it stays open (SESSIONS-6).
    Settled(bool),
}

/// What the exit tells its parent (COMP-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Quit, as the quit key does, unless a quit is asked already.
    Quit,
    /// Run the steps of the quit, and tell the exit what they decided.
    Settle,
}

impl Exit {
    /// Take the message `msg` of the parent.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::WayOut => vec![Out::Quit],
            Msg::Settle => {
                self.ends = false;
                vec![Out::Settle]
            }
            Msg::Settled(ends) => {
                self.ends = ends;
                Vec::new()
            }
        }
    }

    /// What the loop reads of the exit (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown { ends: self.ends }
    }
}

#[cfg(test)]
#[path = "exit_tests.rs"]
mod tests;
