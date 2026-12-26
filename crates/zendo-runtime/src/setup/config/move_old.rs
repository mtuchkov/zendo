//! The move of the tables `[profiles.<name>]` of an older config into `[env]` of their profile
//! files (docs/zendo/profile-files.md, PROFILE-18): each line moves as it is, and every other line
//! of the config stays.

use super::cut::{Line, cut};
use super::layers::profile_file;
use super::move_old_tables::{alike, last_setting, old_tables};
use super::read::{blocks_of, headers, line_key};
use crate::atomic;
use std::io::ErrorKind;
use std::path::Path;
use std::{fs, mem, str};

/// What the move did: the profiles that moved, and each table that stays with its reason.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub moved: Vec<String>,
    pub kept: Vec<(String, String)>,
}

/// A profile file of another name that may be the file of the profile `name`.
fn file_alike(config: &Path, name: &str) -> bool {
    let dir = match fs::read_dir(
        profile_file(config, name)
            .parent()
            .unwrap_or(Path::new(".")),
    ) {
        Ok(dir) => dir,
        // A folder that zendo cannot read may hold one.
        Err(e) => return e.kind() != ErrorKind::NotFound,
    };
    // The whole name of the file, as `Work.TOML`, which macOS may take for `work.toml`.
    let own = format!("{name}.toml");
    dir.flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|f| f.to_lowercase().ends_with(".toml"))
        .any(|f| alike(&f, &own))
}

/// The text of a profile file of `bytes`: empty when it is not there; an error when it is not
/// UTF-8, whose bytes a write would change.
fn file_text(bytes: Option<&[u8]>) -> Result<String, String> {
    String::from_utf8(bytes.unwrap_or_default().to_vec())
        .map_err(|_| "its profile file is not UTF-8".to_string())
}

/// The profile file `text` with `vars` added to its `[env]`, each with its comments; a variable that
/// the file has already stays as it is.
fn with_env(text: &str, vars: &toml_edit::Table) -> Result<String, String> {
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| {
        format!("the profile file does not read: {}", e.message())
    })?;
    let env = doc
        .entry("env")
        .or_insert(toml_edit::table())
        .as_table_mut()
        .ok_or("env of the profile file is no table")?;
    for (k, item) in vars.iter() {
        if let (false, Some(key)) = (env.contains_key(k), vars.key(k)) {
            env.insert_formatted(key, item.clone());
        }
    }
    Ok(doc.to_string())
}

/// Move the tables `[profiles.<name>]` of the config file `config` into `[env]` of their profile
/// files, and remove their lines from the config (PROFILE-18). A table stays when zendo cannot
/// write its profile file, or cannot move each of its lines as it is, or cannot write the config;
/// its reason says why (FAIL-6). The config is read and written under its lock in `locks`, and
/// each profile file under its own (ADR 0029, WRITE-17).
pub fn move_profiles(locks: &Path, config: &Path) -> Moved {
    // No config, or no table: no lock to take, and no wait at the start (A3R-20). A config that a
    // second zendo holds stays as it is in this run.
    match super::read_settings(locks, config) {
        Ok(bytes) if no_tables(&bytes) => return Moved::default(),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::WouldBlock) => {
            return Moved::default();
        }
        _ => {}
    }
    let mut m = None;
    let written = super::change_file(locks, config, |bytes| {
        let Some(bytes) = bytes else { return Ok(None) };
        let (moved, gone) = move_tables(locks, config, bytes);
        let text = (!moved.moved.is_empty()).then(|| cut(bytes, &gone));
        m = Some(moved);
        Ok(text)
    });
    match (written, m) {
        (Ok(()), m) => m.unwrap_or_default(),
        // The config did not change: each table that moved stays there too, with the reason.
        (Err(why), Some(mut m)) => {
            let names = mem::take(&mut m.moved);
            m.kept.extend(names.into_iter().map(|n| (n, why.clone())));
            m
        }
        // zendo could not read the config under its lock: no table moved.
        (Err(why), None) => {
            let text = fs::read(config)
                .map(|b| String::from_utf8_lossy(&b).replace("\r\n", "\n"))
                .unwrap_or_default();
            let (old, kept) = old_tables(&text.split('\n').collect::<Vec<_>>());
            Moved {
                moved: Vec::new(),
                kept: old
                    .into_iter()
                    .map(|o| (o.name, why.clone()))
                    .chain(kept)
                    .collect(),
            }
        }
    }
}

/// The config text `bytes` has no table `[profiles.<name>]`, also none that stays.
fn no_tables(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let (old, kept) = old_tables(&text.split('\n').collect::<Vec<_>>());
    old.is_empty() && kept.is_empty()
}

/// Write each table `[profiles.<name>]` of the config text `bytes` into its profile file: what
/// moved and what stays, and the lines that go from the config.
fn move_tables(locks: &Path, config: &Path, bytes: &[u8]) -> (Moved, Vec<Line>) {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let (old, mut kept) = old_tables(&lines);
    let mut gone = vec![Line::Keep; lines.len()];
    let mut moved = Vec::new();
    let byte_lines: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    for o in old {
        // A byte that is not UTF-8 would change in the profile file.
        if byte_lines[o.start..o.end]
            .iter()
            .any(|l| str::from_utf8(l).is_err())
        {
            kept.push((o.name, "a line of it is not UTF-8".into()));
            continue;
        }
        if file_alike(config, &o.name) {
            kept.push((o.name, "a profile file of a name like it is there".into()));
            continue;
        }
        let file = profile_file(config, &o.name);
        let write = super::change_in_folder(locks, &file, |was| {
            let t = file_text(was)?;
            with_env(&t, &o.vars).map(|t| Some(t.into_bytes()))
        });
        match write {
            Ok(()) => {
                gone[o.start..o.end].fill(Line::Gone);
                gone[o.start] = Line::Header;
                moved.push(o.name);
            }
            Err(e) => kept.push((o.name, e)),
        }
    }
    (Moved { moved, kept }, gone)
}

/// `bytes` without the lines of the settings `keys`, but their comments: a table from its header to
/// its last setting, and the line of a key before the first table (PROFILE-17, CMD-27).
pub(super) fn cut_settings(bytes: &[u8], keys: &[String]) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut gone = vec![Line::Keep; lines.len()];
    let ours = |k: &str| keys.iter().any(|x| x == k);
    // The comments of a table that goes stay: they are of the user, and no setting moves them.
    let comment = |i: usize| {
        lines[i]
            .trim_start()
            .trim_start_matches('\u{feff}')
            .starts_with('#')
    };
    for b in blocks_of(&lines, &headers(&lines)) {
        match b.key() {
            Some(k) if ours(k) => {
                (b.start..last_setting(&lines, b.start, b.end))
                    .filter(|&i| !comment(i))
                    .for_each(|i| gone[i] = Line::Gone);
                gone[b.start] = Line::Header;
            }
            Some(_) => {}
            None => b
                .body()
                .filter(|&i| line_key(lines[i]).is_some_and(|k| ours(&k)))
                .for_each(|i| gone[i] = Line::Gone),
        }
    }
    cut(bytes, &gone)
}

/// The config of before 0.11.1 becomes `config.toml`, and the profiles of an older config move into
/// their files (PROFILE-18); zendo says so, and names each table that stays.
pub fn move_old_settings() {
    if let Some((old, new)) = super::old_config_to_toml() {
        eprintln!("zendo: moved {} to {}", old.display(), new.display());
    }
    let config = super::config_path();
    let m = move_profiles(&atomic::user_locks(), &config);
    if !m.moved.is_empty() {
        eprintln!(
            "zendo: moved the profile(s) {} into {}",
            m.moved.join(", "),
            super::config_dir().join("profiles").display()
        );
    }
    for (name, why) in m.kept {
        eprintln!(
            "zendo: [profiles.{name}] stays in {}: {why}",
            config.display()
        );
    }
    // A write of the settings that did not end (WRITE-23, FAIL-7).
    super::left_backups(&atomic::user_locks(), &config)
        .iter()
        .for_each(|left| eprintln!("zendo: {left}"));
}

#[cfg(test)]
#[path = "move_old_tests.rs"]
mod tests;
