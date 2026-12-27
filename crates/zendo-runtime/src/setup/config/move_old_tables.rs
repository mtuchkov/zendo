//! The tables `[profiles.<name>]` of an older config that can move into their profile files, and
//! why each other one stays (docs/zendo/profile-files.md, PROFILE-18). The move itself is in
//! `move_old.rs`.

use super::read::{Block, Raw, blocks_of, header_path, headers, line_keys};
use std::collections::HashSet;

/// The reason of a table whose profile the config writes in more than one place.
const TWICE: &str = "the config writes it in more than one place";

/// A table `[profiles.<name>]` of the config: its name, its first line, the line after its last
/// variable, and its variables with their comments.
pub(super) struct Old {
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub vars: toml_edit::Table,
}

/// The name of a header `[profiles.<name>]`: no list of tables, no deeper table.
fn profile_of(header: &str) -> Option<String> {
    let doc: toml_edit::DocumentMut = format!("{header}\n").parse().ok()?;
    let profiles = doc.get("profiles")?.as_table()?;
    let (name, t) = profiles.iter().next()?;
    (t.as_table().is_some_and(|t| t.is_empty()) && !header.trim_start().starts_with("[["))
        .then(|| name.to_string())
}

/// The table of `lines[start..end]` when each of its lines moves as it is: each variable a text, a
/// number, `true` or `false`, and no table under it.
fn movable(
    lines: &[&str],
    start: usize,
    end: usize,
    name: &str,
) -> Result<toml_edit::Table, String> {
    let text = lines[start..end].join("\n");
    let doc: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e: toml_edit::TomlError| e.message().to_string())?;
    let t = doc
        .get("profiles")
        .and_then(|p| p.get(name))
        .and_then(|t| t.as_table())
        .ok_or("no table")?;
    let plain = |v: &toml_edit::Value| {
        matches!(
            v,
            toml_edit::Value::String(_)
                | toml_edit::Value::Integer(_)
                | toml_edit::Value::Float(_)
                | toml_edit::Value::Boolean(_)
        )
    };
    match t
        .iter()
        .find(|(_, item)| !item.as_value().is_some_and(plain))
    {
        Some((k, _)) => Err(format!("{k} is no text, number, true or false")),
        None => Ok(t.clone()),
    }
}

/// The line after the last line of `lines[start..end]` that is no comment and not blank: the
/// comments after it stay in the config, as they may be of the next table.
pub(super) fn last_setting(lines: &[&str], start: usize, end: usize) -> usize {
    (start..end)
        .rev()
        .find(|&i| !lines[i].trim().is_empty() && !lines[i].trim_start().starts_with('#'))
        .map_or(start + 1, |i| i + 1)
}

/// Each table `[profiles.<name>]` of `lines`, or why it cannot move.
pub(super) fn old_tables(lines: &[&str]) -> (Vec<Old>, Vec<(String, String)>) {
    let blocks = blocks_of(lines, &headers(lines));
    let names: Vec<Option<String>> = blocks
        .iter()
        .map(|b| b.name.as_ref().and_then(|_| profile_of(lines[b.start])))
        .collect();
    let raw = super::read::read_raw(&lines.join("\n"));
    let (mut old, mut kept) = (Vec::new(), Vec::new());
    for (b, name) in blocks.iter().zip(&names) {
        let Some(name) = name.clone() else { continue };
        let twice = places(lines, &blocks, &name) > 1;
        if twice && kept.iter().any(|(n, _)| *n == name) {
            continue;
        }
        match table_of(lines, &blocks, &raw, b, name) {
            Ok(o) => old.push(o),
            Err(k) => kept.push(k),
        }
    }
    let (twice, once) = alike_names(old, &names, &raw);
    kept.extend(twice.into_iter().map(|o| (o.name, TWICE.into())));
    let mut seen = HashSet::new();
    kept.retain(|(n, _)| seen.insert(n.clone()));
    (once, kept)
}

/// The table of the profile `name` in the block `b` that moves, or the name and why it stays.
fn table_of(
    lines: &[&str],
    blocks: &[Block],
    raw: &Raw,
    b: &Block,
    name: String,
) -> Result<Old, (String, String)> {
    let end = last_setting(lines, b.start, b.end);
    let why = match movable(lines, b.start, end, &name) {
        _ if places(lines, blocks, &name) > 1 => TWICE.to_string(),
        _ if torn(raw, &name) => "a line of it does not read".into(),
        _ if !plain(&name) => "its name is no name of a file".into(),
        _ if deeper(lines, blocks, &name) => "it has a table under it".into(),
        // As text: `nan` equals `nan`.
        Ok(_) if written(lines, b.start, end, &name) != read(raw, &name) => TWICE.to_string(),
        Ok(vars) => {
            let start = b.start;
            return Ok(Old {
                name,
                start,
                end,
                vars,
            });
        }
        Err(e) => e,
    };
    Err((name, why))
}

/// A table under the profile `name`, as `[profiles.<name>.more]`.
fn deeper(lines: &[&str], blocks: &[Block], name: &str) -> bool {
    blocks.iter().any(|b| {
        b.name.is_some()
            && matches!(header_path(lines[b.start]).as_slice(), [p, n, _, ..] if p == "profiles" && n == name)
    })
}

/// The profile as the reader reads the whole config, as text: another value than the table has
/// means a place that the lines do not show, as an inline table or an escaped name.
fn read(raw: &Raw, name: &str) -> Option<String> {
    raw.all
        .get("profiles")
        .and_then(|p| p.get(name))
        .map(|v| v.to_string())
}

/// The profile `name` as the lines `lines[start..end]` alone give it, as text.
fn written(lines: &[&str], start: usize, end: usize, name: &str) -> Option<String> {
    let mut t = lines[start..end].join("\n").parse::<toml::Table>().ok()?;
    t.remove("profiles")?
        .as_table_mut()?
        .remove(name)
        .map(|v| v.to_string())
}

/// A torn line of the profile `name`, or of all of them.
fn torn(raw: &Raw, name: &str) -> bool {
    raw.torn.contains_key(&format!("profiles.{name}")) || raw.torn.contains_key("profiles")
}

/// The tables of `old` whose name stands in more than one place, and the others: two tables of
/// one name, one with an escaped name, or of names that a file system of macOS may take for one
/// file: neither moves.
fn alike_names(old: Vec<Old>, names: &[Option<String>], raw: &Raw) -> (Vec<Old>, Vec<Old>) {
    // Every name of a profile: of a table, of an inline table, of a dotted key.
    let mut read_names: Vec<String> = raw
        .all
        .get("profiles")
        .and_then(toml::Value::as_table)
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default();
    // A profile with a line that does not read is not in the reading, only in its error.
    read_names.extend(
        raw.torn
            .keys()
            .filter_map(|k| k.strip_prefix("profiles."))
            .map(str::to_string),
    );
    old.into_iter().partition(|o| {
        names.iter().flatten().filter(|n| **n == o.name).count() > 1
            || names
                .iter()
                .flatten()
                .chain(&read_names)
                .any(|n| alike(n, &o.name))
    })
}

/// Two names that a file system that ignores case and Unicode forms, as on macOS, may take for one
/// file: the same in lower case, or one of them not ASCII, which zendo cannot compare without the
/// tables of Unicode, as `ſ` that folds to `s`.
pub(super) fn alike(a: &str, b: &str) -> bool {
    a != b && (a.to_lowercase() == b.to_lowercase() || !a.is_ascii() || !b.is_ascii())
}

/// A name of a profile that is a plain name of a file in the folder of the profiles.
fn plain(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

/// The places of `lines` that write the profile `name`: each of its tables, each line of its keys
/// under `[profiles]`, and each line of its keys before the first table, also with a line that
/// does not read.
fn places(lines: &[&str], blocks: &[Block], name: &str) -> usize {
    let ours = |k: &[String], at: usize| k.get(at).is_some_and(|n| n == name);
    let lines_of = |b: &Block, at: usize, first: Option<&str>| {
        b.body()
            .filter(|&i| {
                line_keys(lines[i]).is_some_and(|k| {
                    (first.is_none() || k.first().map(String::as_str) == first) && ours(&k, at)
                })
            })
            .count()
    };
    blocks
        .iter()
        .map(|b| {
            match b
                .name
                .as_ref()
                .map(|_| header_path(lines[b.start]))
                .as_deref()
            {
                Some([p, n]) if p == "profiles" && n == name => 1,
                Some([p]) if p == "profiles" => lines_of(b, 0, None),
                None => lines_of(b, 1, Some("profiles")),
                _ => 0,
            }
        })
        .sum()
}
