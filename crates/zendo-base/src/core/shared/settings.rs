//! The settings of the config file that the core reads at its start (docs/zendo/cli/cli.md,
//! CMD-17): data of its own, which `setup::config::settings_of` builds from the file and `init`
//! takes (CORE-6). The core does not name the type of the file, and reads no file.
use super::find_rules::FindConfig;
use super::lsp;
use super::profile::Kind;
use crate::keys::{KeyConfig, Keymap};
use std::collections::BTreeMap;

/// What `init` reads of the user config.
#[derive(Clone, Debug)]
pub struct Settings {
    /// The recaps that zendo writes while the user is idle; `Some(false)` turns them off (WORK-18).
    pub auto_recap: Option<bool>,
    /// `[name_models]`: the model that names the agent sessions, for each agent (NAMES-12).
    pub name_models: BTreeMap<String, String>,
    /// `[hint_models]`: the model of the key hints, for each agent (REKEY-6).
    pub hint_models: BTreeMap<String, String>,
    /// The keymap file that the config names, as the config spells it (REKEY-6). `keymap_file` and
    /// `keymap` are read together, by `setup::config::settings_of`: the keymap is that file.
    pub keymap_file: Option<String>,
    /// The keymap of the user, with what was wrong in the keymap file and in `[keys]`.
    pub keymap: (Keymap, Vec<String>),
    /// The width of the text column, in chars.
    pub width: Option<u16>,
    /// The width of the code column, in chars (KEEP-10).
    pub code_width: Option<u16>,
    /// `ask_to_keep_settings`: `Some(false)` asks no question at the quit (KEEP-7).
    pub ask_to_keep_settings: Option<bool>,
    /// The file that the answer profile of the question at the quit writes for each of its
    /// settings, by its key, as the question names it (KEEP-4, KEEP-13).
    pub keep_files: BTreeMap<String, String>,
    /// The terminal bell (docs/zendo/attention.md).
    pub sound: Option<bool>,
    /// The lofi music at the start (LOFI-11).
    pub music: Option<bool>,
    /// The extensions whose syntax the user declined (SYNTAX-4).
    pub declined: Vec<String>,
    /// The rules of the find panel.
    pub find: Option<FindConfig>,
    /// The language servers of the config.
    pub lsp: BTreeMap<String, lsp::Entry>,
}

/// The settings of no config file: the default keymap, and nothing else set.
impl Default for Settings {
    fn default() -> Self {
        Settings {
            auto_recap: None,
            name_models: BTreeMap::new(),
            hint_models: BTreeMap::new(),
            keymap_file: None,
            keymap: Keymap::new(None, &KeyConfig::new()),
            width: None,
            code_width: None,
            ask_to_keep_settings: None,
            keep_files: BTreeMap::new(),
            sound: None,
            music: None,
            declined: Vec::new(),
            find: None,
            lsp: BTreeMap::new(),
        }
    }
}

/// The model of `models` for an agent of `kind`, else `haiku` for Claude and `luna` for Codex.
pub fn model_of(models: &BTreeMap<String, String>, kind: Kind) -> Option<String> {
    let (id, default) = match kind {
        Kind::Claude => ("claude", Some("haiku")),
        Kind::Codex => ("codex", Some("luna")),
        Kind::Other => ("other", None),
    };
    let name = models.get(id).map(String::as_str).or(default)?;
    (!name.trim().is_empty()).then(|| name.trim().to_string())
}
