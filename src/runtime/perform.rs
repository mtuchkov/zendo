//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2). A call can block; the caller chooses its thread (ASYNC-3).
use std::path::{Path, PathBuf};

use crate::app::{Cmd, KeysNow, Msg, Own};
use crate::setup::config::{self, UserConfig};
use crate::setup::state;

/// What the runtime knows from the start of zendo, and no command has to repeat.
#[derive(Clone, Debug, Default)]
pub struct Context {
    /// The root of the repository.
    pub root: PathBuf,
}

pub fn perform(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Write { file, text } => {
            let failure = write_own(&context.root, file, &text).err().map(|error| error.to_string());
            vec![Msg::Wrote { file, failure }]
        }
        Cmd::SetConfig { config, setting } => {
            let failure = UserConfig::update(&config, |user| setting.apply(user)).err();
            vec![Msg::ConfigSet { setting, failure }]
        }
        Cmd::WriteKeys { config, target, keys, word } => {
            let result = config::write_keys(&config, target.pane, target.action, &keys).map(|path| Box::new(keys_now(&config, path)));
            vec![Msg::KeysWritten { word, result }]
        }
    }
}

/// A file of zendo in `.zendo`: to a file beside it first, so that a stop leaves the old one whole.
fn write_own(root: &Path, file: Own, text: &str) -> std::io::Result<()> {
    let name = match file {
        Own::State => "db.json",
        Own::Logs => crate::setup::logs::FILE,
    };
    let dir = state::dir(root);
    std::fs::create_dir_all(&dir)?;
    state::ignore(&dir);
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, dir.join(name))
}

/// The keymap as the config gives it after a write of keys.
fn keys_now(config: &Path, path: PathBuf) -> KeysNow {
    let user = UserConfig::load_from(config);
    let (keys, problems) = user.keymap();
    KeysNow { path, keys, problems, file: user.keymap.clone() }
}
