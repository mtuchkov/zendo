//! User config in `~/.zendo/config.toml`, written by `zendo setup`; the user can edit it.

mod agent_env;
mod change;
mod consent_ask;
mod consent_save;
mod cut;
mod envrc;
mod file_choice;
mod keys_write;
pub mod layers;
pub mod lsp_choice;
mod lsp_write;
mod merge;
pub mod move_old;
mod move_old_tables;
pub mod notes;
pub mod parts;
mod paths;
pub mod profile;
pub mod project;
mod read;
pub mod repo_file;
mod scan;
mod settings_read;
mod sizes;
mod stack;
pub mod trust;
mod trust_ask;
mod trust_place;
mod trust_save;
mod write;

use crate::core::shared::find_rules::FindConfig;
use crate::core::shared::lsp;
use crate::core::shared::setting::Setting;
use crate::core::shared::settings::{Settings, model_of};
use crate::keys::KeyConfig;
use crate::text::highlight;
use crate::{atomic, keys};
pub use agent_env::{
    AgentEnv, SYSTEM_CA, add_system_ca, init_env, main_checkout, profile_of, select_profile,
};
pub(crate) use change::{change_file, change_in_folder};
pub use change::{failure, left_backup, left_backups};
pub use envrc::read_envrc;
pub use keys_write::write_keys;
pub use lsp_write::write_choice;
pub use notes::{Notes, NotesRepo};
use paths::home;
pub(crate) use paths::xdg;
pub use paths::{
    adapter_dir, adapter_entry, adapter_installed_version, build_dir, config_dir, config_path,
    data_dir, old_config_to_toml, quote,
};
pub use profile::{CLAUDE, CODEX, Kind, Names, Profile, kind_of};
pub use read::Problem;
use serde::{Deserialize, Serialize};
pub(crate) use settings_read::{
    chosen, read_settings, read_settings_up_to, refuse_blind, refuse_unread,
};
pub use settings_read::{held_notices, untold_notices};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

pub const ADAPTER: &str = CLAUDE.package;
pub const ADAPTER_VERSION: &str = CLAUDE.version;

pub use crate::core::shared::profile::PROFILES;

#[derive(Default, Serialize, Deserialize)]
pub struct UserConfig {
    /// ACP agent command. Empty means: the installed adapter, else npx.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The variables of the agents, for each profile: `[profiles.work]` (PROFILE-1, PROFILE-5).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profiles: BTreeMap<String, BTreeMap<String, String>>,
    /// The profile of the repositories in a folder: `"~/src/work" = "work"` (PROFILE-2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profile_dirs: BTreeMap<String, String>,
    /// The folders that a user trusts, each with the folders in it (TRUST-3, TRUST-9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trusted_dirs: Vec<trust::Trust>,
    /// The answers of a user about the repository files (REPO-5, REPO-6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repo_consents: Vec<repo_file::Consent>,
    /// Node.js uses the CA certificates of the system: `zendo setup` saves it when the npm registry
    /// works only with them (ENV-5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_ca: Option<bool>,
    /// A keymap file of the user, as `~/.zendo/keymap.toml`: its keys go in place of the defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keymap: Option<String>,
    /// Other keys for the actions of a pane: `[keys.read] add_to_chat = ["+", "m"]`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: KeyConfig,
    /// Code highlighting: the languages that are on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<highlight::Config>,
    /// The rules of the find panel (docs/zendo/find-code.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub find: Option<FindConfig>,
    /// The width of the text column, in chars: read mode wraps at it, and write mode breaks a
    /// line that is longer. Default 76; `alt-=` and `alt--` change it for the run (KEEP-1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u16>,
    /// The width of the code column, in chars; default 120. `alt-=` and `alt--` on a code file
    /// change it for the run (KEEP-1, KEEP-10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_width: Option<u16>,
    /// The question at the quit whether to keep the settings that the run changed; default on.
    /// `false`: no question, and the changes end with the run (KEEP-6, KEEP-7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask_to_keep_settings: Option<bool>,
    /// The terminal bell when the turn of an agent session or the command of a terminal ends;
    /// default on. The sound button of zendo changes it (docs/zendo/attention.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<bool>,
    /// The lofi music at the start; default on. Without it, zendo asks once at the start; the
    /// music button changes it (docs/zendo/lofi.md, LOFI-11, LOFI-12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<bool>,
    /// The telemetry log in the data folder: the events of the actions with their times; default on
    /// (TELEM-12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<bool>,
    /// The old name of `stats` (TELEM-12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<bool>,
    /// The model that names the agent sessions, for each agent: `claude`, `codex` or `other`; an
    /// empty name: the default model of the agent (docs/zendo/session-names/session-names.md, NAMES-12).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub name_models: BTreeMap<String, String>,
    /// The model of the key hints, for each agent: `claude`, `codex` or `other`; by default `haiku`
    /// and `luna` (docs/zendo/panes/key-hints.md, REKEY-6).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hint_models: BTreeMap<String, String>,
    /// The tip menu at the start; default on. `Do not show tips at start` turns it off (TIPS-4,
    /// TIPS-7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tips: Option<bool>,
    /// The recaps that zendo writes while Claude and the user are idle; default on (WORK-18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_recap: Option<bool>,
    /// The private notes repo, when the user turned it on; `false` in a profile file turns off the
    /// one of the config (PROFILE-22).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<Notes>,
    /// The language servers: an entry for each language, over the built-in entries, with the
    /// choice of each repository (docs/zendo/language-servers.md, LSP-2, LSP-8).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lsp: BTreeMap<String, lsp::Entry>,
}

const CONFIG_HEAD: &str = "# zendo config. `zendo setup` writes it, and you can edit it.\n\n";

impl UserConfig {
    /// The keymap file of the user, when the config names one; `~/` is the home folder.
    pub fn keymap_file(&self) -> Result<Option<KeyConfig>, String> {
        self.keymap_file_in(&atomic::user_locks())
    }

    /// As `keymap_file`, read under the shared lock of zendo in `locks` (WRITE-17, A3R-21).
    pub fn keymap_file_in(&self, locks: &Path) -> Result<Option<KeyConfig>, String> {
        let Some(path) = self.keymap_path() else {
            return Ok(None);
        };
        let bytes =
            read_settings(locks, &path).map_err(|e| format!("keymap {}: {e}", path.display()))?;
        let text =
            String::from_utf8(bytes).map_err(|e| format!("keymap {}: {e}", path.display()))?;
        toml::from_str(&text).map(Some).map_err(|e| {
            format!(
                "keymap {}: {}",
                path.display(),
                e.to_string().lines().next().unwrap_or("")
            )
        })
    }

    /// The path of the keymap file that the config names; `~/` is the home folder.
    pub fn keymap_path(&self) -> Option<PathBuf> {
        let path = self.keymap.as_deref()?;
        Some(
            path.strip_prefix("~/")
                .map_or_else(|| PathBuf::from(path), |rest| home().join(rest)),
        )
    }

    /// The keymap of the user: the keymap file, then `[keys]`. Also what is wrong in them.
    pub fn keymap(&self) -> (keys::Keymap, Vec<String>) {
        self.keymap_in(&atomic::user_locks())
    }
    /// The model that names the agent sessions of an agent of `kind`: the one of `[name_models]`,
    /// else `haiku` for Claude and `luna` for Codex (NAMES-12, NAMES-13).
    pub fn name_model(&self, kind: Kind) -> Option<String> {
        model_of(&self.name_models, kind)
    }

    /// The model of the key hints of an agent of `kind`: the one of `[hint_models]`, else `haiku`
    /// for Claude and `luna` for Codex (REKEY-6).
    pub fn hint_model(&self, kind: Kind) -> Option<String> {
        model_of(&self.hint_models, kind)
    }

    /// The telemetry log is on: `stats`, or the old `usage`; default on (TELEM-12).
    pub fn stats(&self) -> bool {
        self.stats.or(self.usage).unwrap_or(true)
    }

    pub fn load() -> Self {
        // PROFILE-11, REPO-1: the files of the run over the config.
        match layers::run_sources() {
            Some(s) => layers::load_run(&config_path(), s).cfg,
            None => Self::load_from(&config_path()),
        }
    }

    /// The config in `path`: every setting without an error; the defaults when there is no file
    /// (CMD-17).
    pub fn load_from(path: &Path) -> Self {
        Self::read_from(path).0
    }

    /// The config in `path`, and the lines with an error (CMD-17, CMD-18). A file that zendo cannot
    /// read is one problem without a line.
    pub fn read_from(path: &Path) -> (Self, Vec<Problem>) {
        Self::read_in(&atomic::user_locks(), path)
    }

    /// As `read_from`, read under the shared lock of zendo in `locks`: a write of a second zendo
    /// that is halfway ends first, with a brief wait (WRITE-17, A3R-10, A3R-20).
    pub fn read_in(locks: &Path, path: &Path) -> (Self, Vec<Problem>) {
        match read_settings(locks, path) {
            Err(e) if e.kind() == ErrorKind::NotFound => (Self::default(), Vec::new()),
            Err(e) => (
                Self::default(),
                vec![Problem {
                    line: None,
                    error: e.to_string(),
                }],
            ),
            Ok(bytes) => read::read_text(&String::from_utf8_lossy(&bytes)),
        }
    }

    /// A copy, to compare with after a change (`save_changes`).
    pub fn copy(&self) -> Self {
        write::copy(self)
    }

    /// Change settings in `path` with `change` and save them: only their lines change (CMD-19).
    /// The read, the change and the write are under the lock of the file in `locks` (WRITE-17),
    /// `atomic::user_locks` in the program, so that no change of a second zendo is lost.
    pub fn update(locks: &Path, path: &Path, change: impl FnOnce(&mut Self)) -> Result<(), String> {
        change::no_file(path).and_then(|()| refuse_blind(locks, path))?;
        change::change_in_folder(locks, path, |bytes| {
            let mut cfg = Self::of_bytes(bytes);
            let before = cfg.copy();
            change(&mut cfg);
            Ok(Some(change::with_head(
                path,
                bytes,
                cfg.edited(bytes, &before)?,
            )))
        })
    }

    /// Save in `path` the settings that differ from `before`: only their lines change, every other
    /// line stays as it is (CMD-19). Without a file, a new one, with its head comment first. The
    /// text is read and written under the lock of the file in `locks` (WRITE-17, ADR 0029).
    pub fn save_changes(&self, locks: &Path, path: &Path, before: &Self) -> Result<(), String> {
        change::no_file(path)?;
        change::change_in_folder(locks, path, |bytes| Ok(Some(self.edited(bytes, before)?)))
    }

    /// The settings of the file text `bytes`; the defaults for no file.
    pub(super) fn of_bytes(bytes: Option<&[u8]>) -> Self {
        bytes
            .map(|b| read::read_text(&String::from_utf8_lossy(b)).0)
            .unwrap_or_default()
    }

    /// The file text `bytes` (none: no file) with the settings that differ from `before`: only
    /// their lines change (CMD-19); a new file gets its head comment first.
    pub(super) fn edited(&self, bytes: Option<&[u8]>, before: &Self) -> Result<Vec<u8>, String> {
        match bytes {
            Some(bytes) => write::edit_bytes(bytes, before, self),
            None => Ok([
                CONFIG_HEAD.as_bytes(),
                &write::edit_bytes(&[], before, self)?,
            ]
            .concat()),
        }
    }

    /// Write the whole file, in place under its lock in `locks` (ADR 0029): only for a new file. To
    /// change a file of the user, use `update` or `save_changes` (CMD-19).
    pub fn save_to(&self, locks: &Path, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = toml::to_string_pretty(self).map_err(io::Error::other)?;
        atomic::in_place(locks, path, format!("{CONFIG_HEAD}{text}"))
    }
}

/// What the core reads of `cfg` at its start: the settings that `init` takes. The keymap file is
/// read here, under its lock in `locks` (WRITE-17, A3R-72), because the core reads no file.
pub fn settings_of(cfg: &UserConfig, locks: &Path) -> Settings {
    Settings {
        auto_recap: cfg.auto_recap,
        name_models: cfg.name_models.clone(),
        hint_models: cfg.hint_models.clone(),
        keymap_file: cfg.keymap.clone(),
        keymap: cfg.keymap_in(locks),
        width: cfg.width,
        code_width: cfg.code_width,
        ask_to_keep_settings: cfg.ask_to_keep_settings,
        keep_files: BTreeMap::new(),
        sound: cfg.sound,
        music: cfg.music,
        declined: cfg
            .highlight
            .as_ref()
            .and_then(|h| h.declined.clone())
            .unwrap_or_default(),
        find: cfg.find.clone(),
        lsp: cfg.lsp.clone(),
    }
}

/// Write the setting of a button, or of an answer of the question at the quit, into `cfg` (CMD-19,
/// KEEP-3, KEEP-4).
pub fn apply_setting(setting: &Setting, cfg: &mut UserConfig) {
    match setting {
        Setting::Sound(on) => cfg.sound = Some(*on),
        Setting::Music { on, .. } => cfg.music = Some(*on),
        Setting::TipsOff => cfg.tips = Some(false),
        Setting::Declined(exts) => cfg.highlight.get_or_insert_default().decline(exts),
        Setting::Width(w) => cfg.width = Some(*w),
        Setting::CodeWidth(w) => cfg.code_width = Some(*w),
    }
}

/// Where the agent command came from, for `zendo doctor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flag,
    Env,
    Config,
    Installed,
    Npx,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Flag => "--agent-cmd",
            Source::Env => "$ZENDO_AGENT",
            Source::Config => "config",
            Source::Installed => "installed by zendo setup",
            Source::Npx => "npx (run `zendo setup` to install it once)",
        }
    }
}

/// The agent command: flag, then $ZENDO_AGENT, then config, then Claude. A profile name (`claude`,
/// `codex`) stands for the installed adapter of that agent, else npx.
pub fn resolve_agent(flag: Option<String>, cfg: &UserConfig) -> (String, Source) {
    let (value, source) = if let Some(a) = flag {
        (a, Source::Flag)
    } else if let Ok(a) = env::var("ZENDO_AGENT") {
        (a, Source::Env)
    } else if let Some(a) = &cfg.agent {
        (a.clone(), Source::Config)
    } else {
        return profile::command(&CLAUDE);
    };
    match Profile::by_id(&value) {
        Some(p) => profile::command(p),
        None => (value, source),
    }
}

#[cfg(test)]
#[path = "properties_tests.rs"]
mod properties;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
