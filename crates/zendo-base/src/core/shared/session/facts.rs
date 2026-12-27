//! What the model knows of a terminal: the facts that the service of the runtime tells, and the
//! snapshot of its screen (MODEL-1, MODEL-5). Data only: the service has the process.
use super::output::Output;
use super::{Message, State};

/// The facts of one terminal that runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub state: State,
    pub pid: Option<u32>,
    /// A shell runs a command.
    pub busy: bool,
    /// The text that waits until the prompt of the shell is ready.
    pub pending: Option<String>,
    /// The result of the last command of a shell (TERM-23).
    pub result: Option<Output>,
}

impl Fact {
    /// The fact after a look `busy` at the terminal of a shell: a shell that runs a command works, a
    /// free one is idle. Where the look tells nothing (`None`), the fact stays as the thread of the
    /// terminal saw it (TERM-18, FAIL-1).
    pub fn after_look(self, busy: Option<bool>) -> Fact {
        match busy {
            Some(busy) => Fact {
                state: if busy { State::Works } else { State::Idle },
                busy,
                ..self
            },
            None => self,
        }
    }
}

/// What changed in the terminals since the service told last.
#[derive(Clone, Debug, Default)]
pub struct News {
    /// The facts of each slot; none: no program runs in it.
    pub facts: Vec<Option<Fact>>,
    /// The slots whose program ended.
    pub ended: Vec<usize>,
    /// The slots whose turn or command ended (ATTN-1).
    pub finished: Vec<usize>,
    /// The prompts and answers of the Claude Code sessions (CLIMSG-1).
    pub messages: Vec<(usize, Message)>,
}

/// The screen of a terminal as the user sees it now: the visible rows, the cursor and the
/// input modes, without the lines that left the screen.
#[derive(Clone, Debug)]
pub struct Snap {
    pub screen: vt100::Screen,
    /// The program is on the alternate screen (TERM-44).
    pub alternate: bool,
}

impl Snap {
    /// The snapshot of `screen`, at the place to which the user scrolled it.
    pub fn of(screen: &vt100::Screen) -> Snap {
        let (rows, cols) = screen.size();
        let mut copy = vt100::Parser::new(rows, cols, 0);
        copy.process(screen.state_formatted().as_bytes());
        Snap {
            screen: copy.screen().clone(),
            alternate: screen.alternate_screen(),
        }
    }
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
