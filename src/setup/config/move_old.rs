//! The move of the tables `[profiles.<name>]` of an older config into `[env]` of their profile
//! files (docs/zendo/profile-files.md, PROFILE-18): each line moves as it is, and every other line
//! of the config stays.

use super::cut::{Line, cut};
use super::layers::profile_file;
use super::read::{blocks_of, header_path, headers, line_key, line_keys};
use std::path::Path;
use crate::atomic;
use std::{fs, mem, str};
use std::collections::HashSet;
use std::io::ErrorKind;

/// What the move did: the profiles that moved, and each table that stays with its reason.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub moved: Vec<String>,
    pub kept: Vec<(String, String)>,
}

/// A table `[profiles.<name>]` of the config: its name, its first line, the line after its last
/// variable, and its variables with their comments.
struct Old {
    name: String,
    start: usize,
    end: usize,
    vars: toml_edit::Table,
}

/// The name of a header `[profiles.<name>]`: no list of tables, no deeper table.
fn profile_of(header: &str) -> Option<String> {
    let doc: toml_edit::DocumentMut = format!("{header}\n").parse().ok()?;
    let profiles = doc.get("profiles")?.as_table()?;
    let (name, t) = profiles.iter().next()?;
    (t.as_table().is_some_and(|t| t.is_empty()) && !header.trim_start().starts_with("[[")).then(|| name.to_string())
}

/// The table of `lines[start..end]` when each of its lines moves as it is: each variable a text, a
/// number, `true` or `false`, and no table under it.
fn movable(lines: &[&str], start: usize, end: usize, name: &str) -> Result<toml_edit::Table, String> {
    let text = lines[start..end].join("\n");
    let doc: toml_edit::DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| e.message().to_string())?;
    let t = doc.get("profiles").and_then(|p| p.get(name)).and_then(|t| t.as_table()).ok_or("no table")?;
    let plain = |v: &toml_edit::Value| matches!(v, toml_edit::Value::String(_) | toml_edit::Value::Integer(_) | toml_edit::Value::Float(_) | toml_edit::Value::Boolean(_));
    match t.iter().find(|(_, item)| !item.as_value().is_some_and(plain)) {
        Some((k, _)) => Err(format!("{k} is no text, number, true or false")),
        None => Ok(t.clone()),
    }
}

/// The line after the last line of `lines[start..end]` that is no comment and not blank: the
/// comments after it stay in the config, as they may be of the next table.
fn last_setting(lines: &[&str], start: usize, end: usize) -> usize {
    (start..end).rev().find(|&i| !lines[i].trim().is_empty() && !lines[i].trim_start().starts_with('#')).map_or(start + 1, |i| i + 1)
}

/// Each table `[profiles.<name>]` of `lines`, or why it cannot move.
fn old_tables(lines: &[&str]) -> (Vec<Old>, Vec<(String, String)>) {
    let is = headers(lines);
    let blocks = blocks_of(lines, &is);
    let deeper = |name: &str| blocks.iter().any(|b| b.name.is_some() && matches!(header_path(lines[b.start]).as_slice(), [p, n, _, ..] if p == "profiles" && n == name));
    let names: Vec<Option<String>> = blocks.iter().map(|b| b.name.as_ref().and_then(|_| profile_of(lines[b.start]))).collect();
    let raw = super::read::read_raw(&lines.join("\n"));
    // The profile as the reader reads the whole config: another value than the table has means a
    // place that the lines do not show, as an inline table or an escaped name.
    let read = |name: &str| raw.all.get("profiles").and_then(|p| p.get(name)).cloned();
    let table = |start: usize, end: usize, name: &str| lines[start..end].join("\n").parse::<toml::Table>().ok().and_then(|mut t| t.remove("profiles")?.as_table_mut()?.remove(name));
    let twice = |name: &str| places(lines, &blocks, name) > 1;
    // A torn line of one profile, or of all of them.
    let torn = |name: &str| raw.torn.contains_key(&format!("profiles.{name}")) || raw.torn.contains_key("profiles");
    let (mut old, mut kept) = (Vec::new(), Vec::new());
    for (b, name) in blocks.iter().zip(&names) {
        let Some(name) = name.clone() else { continue };
        if twice(&name) && kept.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let end = last_setting(lines, b.start, b.end);
        match movable(lines, b.start, end, &name) {
            _ if twice(&name) => kept.push((name, "the config writes it in more than one place".into())),
            _ if torn(&name) => kept.push((name, "a line of it does not read".into())),
            _ if !plain(&name) => kept.push((name, "its name is no name of a file".into())),
            _ if deeper(&name) => kept.push((name, "it has a table under it".into())),
            // As text: `nan` equals `nan`.
            Ok(_) if table(b.start, end, &name).map(|v| v.to_string()) != read(&name).map(|v| v.to_string()) => kept.push((name, "the config writes it in more than one place".into())),
            Ok(vars) => old.push(Old { name, start: b.start, end, vars }),
            Err(e) => kept.push((name, e)),
        }
    }
    // Two tables of one name, one with an escaped name, or of names that a file system of macOS
    // may take for one file: neither moves.
    // Every name of a profile: of a table, of an inline table, of a dotted key.
    let mut read_names: Vec<String> = raw.all.get("profiles").and_then(toml::Value::as_table).map(|t| t.keys().cloned().collect()).unwrap_or_default();
    // A profile with a line that does not read is not in the reading, only in its error.
    read_names.extend(raw.torn.keys().filter_map(|k| k.strip_prefix("profiles.")).map(str::to_string));
    let (twice, once): (Vec<Old>, Vec<Old>) = old.into_iter().partition(|o| {
        names.iter().flatten().filter(|n| **n == o.name).count() > 1 || names.iter().flatten().chain(&read_names).any(|n| alike(n, &o.name))
    });
    kept.extend(twice.into_iter().map(|o| (o.name, "the config writes it in more than one place".into())));
    let mut seen = HashSet::new();
    kept.retain(|(n, _)| seen.insert(n.clone()));
    (once, kept)
}

/// Two names that a file system that ignores case and Unicode forms, as on macOS, may take for one
/// file: the same in lower case, or one of them not ASCII, which zendo cannot compare without the
/// tables of Unicode, as `ſ` that folds to `s`.
fn alike(a: &str, b: &str) -> bool {
    a != b && (a.to_lowercase() == b.to_lowercase() || !a.is_ascii() || !b.is_ascii())
}

/// A profile file of another name that may be the file of the profile `name`.
fn file_alike(config: &Path, name: &str) -> bool {
    let dir = match fs::read_dir(profile_file(config, name).parent().unwrap_or(Path::new("."))) {
        Ok(dir) => dir,
        // A folder that zendo cannot read may hold one.
        Err(e) => return e.kind() != ErrorKind::NotFound,
    };
    // The whole name of the file, as `Work.TOML`, which macOS may take for `work.toml`.
    let own = format!("{name}.toml");
    dir.flatten().filter_map(|e| e.file_name().to_str().map(str::to_string)).filter(|f| f.to_lowercase().ends_with(".toml")).any(|f| alike(&f, &own))
}

/// The text of a profile file of `bytes`: empty when it is not there; an error when it is not
/// UTF-8, whose bytes a write would change.
fn file_text(bytes: Option<&[u8]>) -> Result<String, String> {
    String::from_utf8(bytes.unwrap_or_default().to_vec()).map_err(|_| "its profile file is not UTF-8".to_string())
}

/// A name of a profile that is a plain name of a file in the folder of the profiles.
fn plain(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

/// The places of `lines` that write the profile `name`: each of its tables, each line of its keys
/// under `[profiles]`, and each line of its keys before the first table, also with a line that
/// does not read.
fn places(lines: &[&str], blocks: &[super::read::Block], name: &str) -> usize {
    let ours = |k: &[String], at: usize| k.get(at).is_some_and(|n| n == name);
    let lines_of = |b: &super::read::Block, at: usize, first: Option<&str>| {
        b.body().filter(|&i| line_keys(lines[i]).is_some_and(|k| (first.is_none() || k.first().map(String::as_str) == first) && ours(&k, at))).count()
    };
    blocks
        .iter()
        .map(|b| match b.name.as_ref().map(|_| header_path(lines[b.start])).as_deref() {
            Some([p, n]) if p == "profiles" && n == name => 1,
            Some([p]) if p == "profiles" => lines_of(b, 0, None),
            None => lines_of(b, 1, Some("profiles")),
            _ => 0,
        })
        .sum()
}

/// The profile file `text` with `vars` added to its `[env]`, each with its comments; a variable that
/// the file has already stays as it is.
fn with_env(text: &str, vars: &toml_edit::Table) -> Result<String, String> {
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| format!("the profile file does not read: {}", e.message()))?;
    let env = doc.entry("env").or_insert(toml_edit::table()).as_table_mut().ok_or("env of the profile file is no table")?;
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
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::WouldBlock) => return Moved::default(),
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
            let text = fs::read(config).map(|b| String::from_utf8_lossy(&b).replace("\r\n", "\n")).unwrap_or_default();
            let (old, kept) = old_tables(&text.split('\n').collect::<Vec<_>>());
            Moved { moved: Vec::new(), kept: old.into_iter().map(|o| (o.name, why.clone())).chain(kept).collect() }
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
        if byte_lines[o.start..o.end].iter().any(|l| str::from_utf8(l).is_err()) {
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
    let comment = |i: usize| lines[i].trim_start().trim_start_matches('\u{feff}').starts_with('#');
    for b in blocks_of(&lines, &headers(&lines)) {
        match b.key() {
            Some(k) if ours(k) => {
                (b.start..last_setting(&lines, b.start, b.end)).filter(|&i| !comment(i)).for_each(|i| gone[i] = Line::Gone);
                gone[b.start] = Line::Header;
            }
            Some(_) => {}
            None => b.body().filter(|&i| line_key(lines[i]).is_some_and(|k| ours(&k))).for_each(|i| gone[i] = Line::Gone),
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
        eprintln!("zendo: moved the profile(s) {} into {}", m.moved.join(", "), super::config_dir().join("profiles").display());
    }
    for (name, why) in m.kept {
        eprintln!("zendo: [profiles.{name}] stays in {}: {why}", config.display());
    }
    // A write of the settings that did not end (WRITE-23, FAIL-7).
    super::left_backups(&atomic::user_locks(), &config).iter().for_each(|left| eprintln!("zendo: {left}"));
}

#[cfg(test)]
#[path = "move_old_tests.rs"]
mod tests;
