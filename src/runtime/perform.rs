//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2). A call can block; the caller chooses its thread (ASYNC-3).
use std::path::PathBuf;

use crate::app::{Cmd, Msg};

/// What the runtime knows from the start of zendo, and no command has to repeat.
#[derive(Clone, Debug, Default)]
pub struct Context {
    /// The root of the repository.
    pub root: PathBuf,
}

pub fn perform(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::SaveState(text) => {
            let failure = crate::setup::state::write(&context.root, &text).err().map(|error| error.to_string());
            vec![Msg::StateSaved(failure)]
        }
    }
}
