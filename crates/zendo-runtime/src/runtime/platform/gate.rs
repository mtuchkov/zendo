//! The gate of the commands that wait for the writes of their step (COMMAND-7): the router gives
//! it to the executor, so that the executor names no command of a pillar (PILLAR-18).
use super::route::Route;
use std::fmt::{self, Debug, Formatter};

/// What the executor does with a command of the program `R` that the gate lets go.
pub enum Let<R: Route> {
    /// The command goes to its service now.
    Go(R::Cmd),
    /// The command does not go: the answer tells the core why.
    Tell(R::Msg),
}

impl<R: Route> Debug for Let<R> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Let::Go(command) => f.debug_tuple("Go").field(command).finish(),
            Let::Tell(answer) => f.debug_tuple("Tell").field(answer).finish(),
        }
    }
}

/// A gate: each command of its own, which the router names, waits there for the writes that it
/// reads, in the order of the core (COMMAND-7, S72-4).
pub trait Gate<R: Route> {
    /// A command of the gate: what goes now.
    fn hold(&mut self, command: R::Cmd) -> Vec<Let<R>>;

    /// The commands whose writes ended, in their order.
    fn ready(&mut self) -> Vec<Let<R>>;
}
