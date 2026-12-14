//! The trust of the hooks of zendo in the Codex config (CODEXCLI-6, CODEXCLI-7): Codex runs a hook
//! only when `hooks.state` of its config holds the hash of the hook. zendo looks for its hashes
//! there, and records them after the user agreed, as Codex does when its user trusts a hook.
use std::path::{Path, PathBuf};
use crate::atomic;
use crate::session::codex_hooks;
use crate::setup::answers;
use std::{fs, io, str};
use std::collections::BTreeMap;

/// The Codex home of the agents: `$CODEX_HOME` in `env`, else `.codex` in the folder `home`.
pub fn home(env: &BTreeMap<String, String>, home: &Path) -> PathBuf {
    env.get("CODEX_HOME").filter(|v| !v.is_empty()).map_or_else(|| home.join(".codex"), PathBuf::from)
}

/// The Codex config of the agents: in `$CODEX_HOME` of `env`, else in the Codex home `process`
/// of zendo.
pub fn config_of(env: &BTreeMap<String, String>, process: PathBuf) -> PathBuf {
    env.get("CODEX_HOME").filter(|v| !v.is_empty()).map_or(process, PathBuf::from).join("config.toml")
}

/// The text of a Codex config holds the hash of each hook of zendo under its key.
pub fn trusts(text: &str) -> bool {
    let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else { return false };
    let hash_of = |key: &str| doc.get("hooks")?.get("state")?.get(key)?.get("trusted_hash")?.as_str().map(str::to_string);
    codex_hooks::entries().iter().all(|(key, hash)| hash_of(key).as_deref() == Some(hash.as_str()))
}

/// The text of a Codex config with the trust of each hook of zendo; the rest stays as it is.
pub fn with_trust(text: &str) -> Result<String, String> {
    let mut doc = text.parse::<toml_edit::DocumentMut>().map_err(|e| format!("the Codex config is not TOML: {e}"))?;
    let hooks = table_in(doc.as_table_mut(), "hooks")?;
    let state = table_in(hooks, "state")?;
    for (key, hash) in codex_hooks::entries() {
        table_in(state, &key)?["trusted_hash"] = toml_edit::value(hash);
    }
    Ok(doc.to_string())
}

/// The table `key` in `parent`: an implicit one when it is not there, so that only the tables
/// with values show a header.
fn table_in<'a>(parent: &'a mut toml_edit::Table, key: &str) -> Result<&'a mut toml_edit::Table, String> {
    let item = parent.entry(key).or_insert_with(|| {
        let mut t = toml_edit::Table::new();
        t.set_implicit(true);
        toml_edit::Item::Table(t)
    });
    item.as_table_mut().ok_or_else(|| format!("`{key}` of the Codex config is no table"))
}

/// The state that the question of the trust is about (CMD-32): the key and the hash of each hook of
/// zendo, and the record of trust under each key in the Codex config `text`.
pub fn state(text: &str) -> String {
    state_with(&codex_hooks::entries(), text)
}

/// `state` for the hooks `entries`.
pub fn state_with(entries: &[(String, String)], text: &str) -> String {
    let doc = text.parse::<toml_edit::DocumentMut>().ok();
    let record = |key: &str| doc.as_ref().and_then(|d| d.get("hooks")?.get("state")?.get(key)?.get("trusted_hash")?.as_str().map(str::to_string)).unwrap_or_default();
    let parts: Vec<String> = entries.iter().flat_map(|(key, hash)| [key.clone(), hash.clone(), record(key)]).collect();
    answers::fingerprint(&parts.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The Codex config at `config` trusts the hooks of zendo; a config that is not there does not.
pub fn is_trusted(config: &Path) -> bool {
    fs::read_to_string(config).is_ok_and(|text| trusts(&text))
}

/// Record the trust of the hooks of zendo in the Codex config at `config`, under its lock in
/// `locks`. A config that is not TOML stays as it is, and the error says so.
pub fn record(locks: &Path, config: &Path) -> io::Result<()> {
    if let Some(dir) = config.parent() {
        fs::create_dir_all(dir)?;
    }
    // A config that is not UTF-8 is no TOML: it stays as it is, byte for byte.
    let edit = |old: Option<&[u8]>| {
        let text = str::from_utf8(old.unwrap_or_default()).map_err(|e| format!("the Codex config is not UTF-8: {e}"))?;
        with_trust(text).map(|new| (new != text).then(|| new.into_bytes()))
    };
    atomic::update(locks, config, edit)?.map_err(io::Error::other)
}

#[cfg(test)]
#[path = "codex_trust_tests.rs"]
mod tests;
