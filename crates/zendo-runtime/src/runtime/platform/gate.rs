//! The gate of the commands that wait for the writes of their step (COMMAND-7): the router gives
//! it to the executor, so that the executor names no command of a pillar (PILLAR-18).
use crate::core::app::{Cmd, Msg};

/// What the executor does with a command that the gate lets go.
#[derive(Debug)]
pub(in crate::runtime) enum Let {
    /// The command goes to its service now.
    Go(Cmd),
    /// The command does not go: the answer tells the core why.
    Tell(Msg),
}

/// A gate: each command of its own, which the router names, waits there for the writes that it
/// reads, in the order of the core (COMMAND-7, S72-4).
pub(in crate::runtime) trait Gate {
    /// A command of the gate: what goes now.
    fn hold(&mut self, command: Cmd) -> Vec<Let>;

    /// The commands whose writes ended, in their order.
    fn ready(&mut self) -> Vec<Let>;
}
