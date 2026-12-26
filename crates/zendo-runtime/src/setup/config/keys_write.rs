//! The write of the keys of one action, from the key float (docs/zendo/panes/key-change.md,
//! REKEY-16, REKEY-27, REKEY-29, PROFILE-23): to the profile file of the run when that sets the
//! action, or to the keymap file that it names; else to `[keys.<pane>]` of the config when that sets
//! the action, else to the keymap file that the config names, else to a new `keymap.toml` beside
//! the config.
use super::UserConfig;
use crate::keys::{KeySeq, KeySpec, Pane};
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::str;

/// Write `keys` as the keys of `action` of `pane`; an empty list is no key. Only the line of the
/// action changes. `over`: the overrides file that REPO-3 names; `profile`: the profile file of the
/// run; `locks`: the folder of the lock files of the writes (WRITE-17). Returns the file that changed.
pub fn write_keys(
    locks: &Path,
    cfg: &Path,
    (over, profile): (Option<&Path>, Option<&Path>),
    pane: Pane,
    action: &str,
    keys: &[KeySeq],
) -> Result<PathBuf, String> {
    // Without a config file, no keymap file beside it in the current folder.
    if cfg.as_os_str().is_empty() {
        return Err("no config file".into());
    }
    let specs: Vec<String> = keys.iter().map(KeySeq::spec).collect();
    let put = |file: &Path| {
        UserConfig::update(locks, file, |u| {
            drop(
                u.keys
                    .entry(pane.name().into())
                    .or_default()
                    .insert(action.into(), KeySpec::Many(specs.clone())),
            )
        })
        .map(|()| file.to_path_buf())
    };
    if let Some(file) = over {
        return put(file);
    }
    // `[keys]` goes over a keymap file, and the profile over the config: the file that gives the
    // action its keys now gets the new ones.
    let sets = |u: &UserConfig| {
        u.keys
            .get(pane.name())
            .is_some_and(|m| m.contains_key(action))
    };
    // The file is chosen from the texts read under their locks; never from the defaults that stand
    // in for a file that a second zendo holds (A3R-31).
    let over = profile
        .filter(|p| p.is_file())
        .map(|p| (p, UserConfig::read_in(locks, p).0));
    let user = UserConfig::read_in(locks, cfg).0;
    over.iter()
        .try_for_each(|(p, _)| super::refuse_unread(locks, p))
        .and_then(|()| super::refuse_unread(locks, cfg))?;
    let in_keys = over
        .as_ref()
        .filter(|(_, o)| sets(o))
        .map(|(p, _)| *p)
        .or(sets(&user).then_some(cfg));
    if let Some(file) = in_keys {
        return put(file);
    }
    if let Some(file) = over.and_then(|(_, o)| o.keymap_path()) {
        return edit_file(locks, &file, pane, action, &specs).map(|()| file);
    }
    let named = user.keymap_path();
    let file = named
        .clone()
        .unwrap_or_else(|| cfg.with_file_name("keymap.toml"));
    edit_file(locks, &file, pane, action, &specs)?;
    if named.is_none() {
        UserConfig::update(locks, cfg, |u| u.keymap = Some(tilde(&file)))?;
    }
    Ok(file)
}

/// The keymap file with the new keys of one action: the comments and the other lines stay. The
/// text is read, edited and written in place, with a backup, under the lock of the file in `locks`
/// (ADR 0029, WRITE-17).
fn edit_file(
    locks: &Path,
    file: &Path,
    pane: Pane,
    action: &str,
    specs: &[String],
) -> Result<(), String> {
    super::change_file(locks, file, |bytes| {
        let text = str::from_utf8(bytes.unwrap_or_default())
            .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        with_keys(text, pane, action, specs)
            .map(|t| Some(t.into_bytes()))
            .map_err(|e| format!("{}: {e}", file.display()))
    })
}

/// The keymap text `text` with `specs` as the keys of `action` of `pane`.
fn with_keys(text: &str, pane: Pane, action: &str, specs: &[String]) -> Result<String, String> {
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e| first_line(&e))?;
    let table = doc
        .entry(pane.name())
        .or_insert_with(toml_edit::table)
        .as_table_mut()
        .ok_or_else(|| format!("[{}] is not a table", pane.name()))?;
    let new: toml_edit::Value = specs
        .iter()
        .map(String::as_str)
        .collect::<toml_edit::Array>()
        .into();
    match table
        .get_mut(action)
        .and_then(toml_edit::Item::as_value_mut)
    {
        Some(old) => {
            let decor = old.decor().clone();
            *old = new;
            *old.decor_mut() = decor;
        }
        None => drop(table.insert(action, toml_edit::value(new))),
    }
    Ok(doc.to_string())
}

fn first_line(e: &impl Display) -> String {
    e.to_string().lines().next().unwrap_or_default().to_string()
}

/// The path as the config names it: `~/` for the home folder.
fn tilde(path: &Path) -> String {
    match path.strip_prefix(super::paths::home()) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

#[cfg(test)]
#[path = "keys_write_tests.rs"]
mod tests;
