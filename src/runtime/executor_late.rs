//! The commands that a step asks for after the end of the executor: in the end of a way out, the
//! answer of a move releases the move held behind it and the saves held behind that (WRITE-7,
//! B4B-120, B4B-141). They are done here, in their order, until the end of the one limit.
use super::{Executor, guarded, send};
use crate::core::app::Cmd;
use std::time::Instant;

impl Executor {
    /// Does `commands` in their order until `until`: a write of a document goes to the writer;
    /// a move or another command of a file waits for the writes asked before it, and its answers
    /// go to the results, as from the lane. The commands that did not go, when the time ended.
    pub fn do_late(&self, commands: Vec<Cmd>, until: Instant) -> Vec<Cmd> {
        let mut commands = commands.into_iter();
        while let Some(command) = commands.next() {
            if Instant::now() >= until {
                return std::iter::once(command).chain(commands).collect();
            }
            match command {
                Cmd::WriteNote { ref path, .. } => {
                    let _number = self.writer.expect(path);
                    self.writer.push(command);
                }
                other => {
                    if !self.writer.settle(Some(until)) {
                        return std::iter::once(other).chain(commands).collect();
                    }
                    send(&self.results, guarded(self.perform, other, &self.context));
                }
            }
        }
        self.writer.settle(Some(until));
        Vec::new()
    }
}
