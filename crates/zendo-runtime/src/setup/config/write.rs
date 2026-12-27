//! Save settings into a config of the user (docs/zendo/cli/cli.md, CMD-19): only the line of each
//! setting that changed changes, or one line comes in; every other line stays, also in a file with
//! an error, with CRLF line endings, or with bytes that are not UTF-8.

use super::UserConfig;
use super::read::{Block, blocks_of, headers, line_key, line_path};
use super::sizes::sizes;
use std::collections::BTreeSet;
use std::ops::Range;
use std::{slice, str};

/// One setting that changed: its path, as `["notes", "machine"]`, and its new value; None removes
/// it.
struct Change {
    path: Vec<String>,
    value: Option<toml::Value>,
}

/// The settings as TOML; an error that says why where they have no TOML form, as a JSON null in
/// the options of a server (FAIL-2).
fn table(cfg: &UserConfig) -> Result<toml::Table, String> {
    toml::Table::try_from(cfg).map_err(|e| format!("the settings have no TOML form: {e}"))
}

/// A copy of `cfg`, to compare with after a change.
pub fn copy(cfg: &UserConfig) -> UserConfig {
    table(cfg)
        .ok()
        .and_then(|t| toml::Value::Table(t).try_into().ok())
        .unwrap_or_default()
}

/// `a` and `b` are the same value. A `nan` is equal to a `nan`, also in a list and in a table, so
/// a setting with one is no change (CMD-19). zendo reads a date as its text, so a date and its
/// text are the same value.
pub(super) fn same(a: &toml::Value, b: &toml::Value) -> bool {
    use toml::Value::{Array, Datetime, Float, String, Table};
    match (a, b) {
        (Float(x), Float(y)) => x == y || (x.is_nan() && y.is_nan()),
        (Datetime(d), String(s)) | (String(s), Datetime(d)) => d.to_string() == *s,
        (Array(x), Array(y)) => same_list(x, y),
        (Table(x), Table(y)) => same_table(x, y),
        _ => a == b,
    }
}

pub(super) fn same_list(a: &[toml::Value], b: &[toml::Value]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y))
}

pub(super) fn same_table(a: &toml::Table, b: &toml::Table) -> bool {
    a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
}

/// The settings that differ from `old` to `new`, down to the values in the tables.
fn changes(old: &toml::Table, new: &toml::Table, path: &[String], out: &mut Vec<Change>) {
    let empty = toml::Table::new();
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    for k in keys {
        let path = [path, slice::from_ref(k)].concat();
        match (old.get(k), new.get(k)) {
            (Some(a), Some(b)) if same(a, b) => {}
            (None, None) => {}
            (Some(toml::Value::Table(a)), Some(toml::Value::Table(b))) => changes(a, b, &path, out),
            (None, Some(toml::Value::Table(b))) => changes(&empty, b, &path, out),
            (_, b) => out.push(Change {
                path,
                value: b.cloned(),
            }),
        }
    }
}

/// The file `bytes` with the settings that differ from `old` to `new` (CMD-19). A file without an
/// error changes through `toml_edit`, which keeps the comments and the format; a file with one
/// changes line by line.
pub fn edit_bytes(bytes: &[u8], old: &UserConfig, new: &UserConfig) -> Result<Vec<u8>, String> {
    let mut list = Vec::new();
    changes(&table(old)?, &table(new)?, &[], &mut list);
    if list.is_empty() {
        return Ok(bytes.to_vec());
    }
    // A byte order mark stays the first char of the file: the edit is of the text after it.
    const BOM: &[u8] = "\u{feff}".as_bytes();
    if let Some(rest) = bytes.strip_prefix(BOM) {
        return Ok([BOM, &edit_bytes(rest, old, new)?].concat());
    }
    let crlf = bytes.windows(2).any(|w| w == b"\r\n");
    let lf = if crlf {
        replace(bytes, b"\r\n", b"\n")
    } else {
        bytes.to_vec()
    };
    let doc = str::from_utf8(&lf)
        .ok()
        .and_then(|s| s.parse::<toml_edit::DocumentMut>().ok());
    let out = match doc {
        Some(doc) => edit_doc(doc, &list).into_bytes(),
        None => edit_lines(&lf, &list),
    };
    Ok(if crlf {
        replace(&out, b"\n", b"\r\n")
    } else {
        out
    })
}

fn replace(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(i) = rest.windows(from.len()).position(|w| w == from) {
        out.extend_from_slice(&rest[..i]);
        out.extend_from_slice(to);
        rest = &rest[i + from.len()..];
    }
    out.extend_from_slice(rest);
    out
}

/// A value as `toml_edit` writes it.
fn value(v: &toml::Value) -> Option<toml_edit::Value> {
    v.to_string().parse().ok()
}

fn edit_doc(mut doc: toml_edit::DocumentMut, list: &[Change]) -> String {
    for c in list {
        edit_table(
            doc.as_table_mut(),
            &c.path,
            c.value.as_ref().and_then(value),
        );
    }
    doc.to_string()
}

/// Set the value at `path` in `t`, or remove it; a table on the way that is not there comes in.
fn edit_table(t: &mut dyn toml_edit::TableLike, path: &[String], new: Option<toml_edit::Value>) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        return set_value(t, first, new);
    }
    if new.is_none() && !t.contains_key(first) {
        return;
    }
    let mut table = toml_edit::Table::new();
    table.set_implicit(true);
    if let Some(next) = t
        .entry(first)
        .or_insert(toml_edit::Item::Table(table))
        .as_table_like_mut()
    {
        edit_table(next, rest, new);
    }
}

fn set_value(t: &mut dyn toml_edit::TableLike, leaf: &str, new: Option<toml_edit::Value>) {
    let Some(new) = new else {
        t.remove(leaf);
        return;
    };
    match t.get_mut(leaf).and_then(toml_edit::Item::as_value_mut) {
        // The comment after the old value stays.
        Some(old) => {
            let decor = old.decor().clone();
            *old = new;
            *old.decor_mut() = decor;
        }
        None => drop(t.insert(leaf, toml_edit::Item::Value(new))),
    }
}

/// A key as TOML writes it: bare when it can be, else quoted with TOML escapes.
fn key(k: &str) -> String {
    toml_edit::Key::new(k).display_repr().into_owned()
}

/// A dotted name as TOML writes it: `notes.machine`.
fn dotted(path: &[String]) -> String {
    path.iter().map(|k| key(k)).collect::<Vec<_>>().join(".")
}

fn edit_lines(bytes: &[u8], list: &[Change]) -> Vec<u8> {
    let mut lines: Vec<Vec<u8>> = bytes.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
    for c in list {
        apply(&mut lines, c);
    }
    let mut out = lines.join(&b'\n');
    // The line end at the end of the file stays, also when its last table goes.
    if bytes.ends_with(b"\n") && !out.is_empty() && !out.ends_with(b"\n") {
        out.push(b'\n');
    }
    out
}

/// The lines of a file as text: their blocks, the number of lines of the setting that starts at
/// each line, and the lines that go on with a setting of a line before, which are no settings.
struct Lines {
    text: Vec<String>,
    blocks: Vec<Block>,
    size: Vec<usize>,
    inner: Vec<bool>,
}

impl Lines {
    /// The line `i` starts a setting with the key `leaf`.
    fn has_key(&self, i: usize, leaf: &str) -> bool {
        !self.inner[i] && line_key(&self.text[i]).as_deref() == Some(leaf)
    }

    /// The whole name of the setting that starts at the line `i`.
    fn path(&self, i: usize) -> Option<String> {
        (!self.inner[i]).then(|| line_path(&self.text[i])).flatten()
    }
}

fn scan(lines: &[Vec<u8>]) -> Lines {
    let text: Vec<String> = lines
        .iter()
        .map(|l| String::from_utf8_lossy(l).into_owned())
        .collect();
    let refs: Vec<&str> = text.iter().map(String::as_str).collect();
    let is = headers(&refs);
    let (blocks, size) = (blocks_of(&refs, &is), sizes(&refs, &is));
    let mut inner = vec![false; text.len()];
    size.iter()
        .enumerate()
        .for_each(|(i, n)| inner[i + 1..i + n].iter_mut().for_each(|x| *x = true));
    Lines {
        text,
        blocks,
        size,
        inner,
    }
}

/// Set the setting that starts at the line `i` to `line`: its other lines go.
fn set_setting(lines: &mut Vec<Vec<u8>>, l: &Lines, i: usize, line: Vec<u8>) {
    lines[i] = line;
    (i + 1..i + l.size[i])
        .rev()
        .for_each(|j| drop(lines.remove(j)));
}

fn apply(lines: &mut Vec<Vec<u8>>, c: &Change) {
    let Some((leaf, tables)) = c.path.split_last() else {
        return;
    };
    let name = tables.join(".");
    let l = scan(lines);
    let top = l
        .blocks
        .iter()
        .find(|b| b.name.is_none())
        .map_or(0..0, Block::body);
    // The last block of a table written twice: the one that zendo reads.
    let body = match name.is_empty() {
        true => Some(top.clone()),
        false => l
            .blocks
            .iter()
            .rev()
            .find(|b| b.name.as_deref() == Some(name.as_str()))
            .map(Block::body),
    };
    // A dotted setting before the first table, as `notes.machine = "m"`, keeps its form.
    let full = c.path.join(".");
    let path_of = |i: &usize| l.path(*i);
    let dot = (!name.is_empty())
        .then(|| {
            top.clone()
                .find(|i| path_of(i).as_deref() == Some(full.as_str()))
        })
        .flatten();
    // A new setting of a table that is dotted goes after its last dotted line.
    let sibling = (!name.is_empty())
        .then(|| {
            top.clone()
                .rev()
                .find(|i| path_of(i).is_some_and(|p| p.starts_with(&format!("{name}."))))
        })
        .flatten();
    let line = |v: &toml::Value| format!("{} = {v}", dotted(&c.path)).into_bytes();
    match (&c.value, body, dot.or(sibling)) {
        (None, body, _) => remove(lines, &l, &c.path, body.into_iter().flatten().chain(dot)),
        (Some(v), _, Some(i)) if dot.is_some() => set_setting(lines, &l, i, line(v)),
        (Some(v), None, Some(i)) => lines.insert(i + l.size[i], line(v)),
        (Some(v), Some(body), _) => set_in(lines, &l, body, leaf, &format!("{} = {v}", key(leaf))),
        (Some(v), None, None) => append(
            lines,
            &format!("[{}]\n{} = {v}\n", dotted(tables), key(leaf)),
        ),
    }
}

/// Set the setting `leaf` in `range` to `line`: the first one changes, with all its lines, and later
/// ones go; without one, the line comes after the last line of the range that is not empty.
fn set_in(lines: &mut Vec<Vec<u8>>, l: &Lines, range: Range<usize>, leaf: &str, line: &str) {
    let found: Vec<usize> = range.clone().filter(|&i| l.has_key(i, leaf)).collect();
    let Some((&first, later)) = found.split_first() else {
        let after = range
            .clone()
            .rev()
            .find(|&i| !l.text[i].trim().is_empty())
            .map_or(range.start, |i| i + 1);
        return lines.insert(after, line.as_bytes().to_vec());
    };
    let gone: Vec<usize> = later.iter().flat_map(|&i| i..i + l.size[i]).collect();
    gone.iter().rev().for_each(|&i| drop(lines.remove(i)));
    set_setting(lines, l, first, line.as_bytes().to_vec());
}

/// Remove the setting at `path`: its lines among `body`, the block of its table, and the blocks of the
/// tables in it. The comments before the next table stay with that table.
fn remove(lines: &mut Vec<Vec<u8>>, l: &Lines, path: &[String], body: impl Iterator<Item = usize>) {
    let (name, text, blocks) = (path.join("."), &l.text, &l.blocks);
    let leaf = path.last().map_or("", String::as_str);
    let own = |i: &usize| l.has_key(*i, leaf) || l.path(*i).as_deref() == Some(name.as_str());
    let mut gone: Vec<usize> = body.filter(own).flat_map(|i| i..i + l.size[i]).collect();
    let inside = |b: &&Block| {
        b.name
            .as_deref()
            .is_some_and(|n| n == name || n.starts_with(&format!("{name}.")))
    };
    for b in blocks.iter().filter(inside) {
        let last = (b.start..b.end)
            .rev()
            .find(|&i| !text[i].trim().is_empty() && !text[i].trim_start().starts_with('#'))
            .unwrap_or(b.start);
        let blank = (last + 1..b.end)
            .take_while(|&i| text[i].trim().is_empty())
            .count();
        gone.extend(b.start..last + 1 + blank);
    }
    gone.sort_unstable();
    gone.dedup();
    gone.into_iter().rev().for_each(|i| drop(lines.remove(i)));
}

/// Add a table at the end of the file, after an empty line.
fn append(lines: &mut Vec<Vec<u8>>, table: &str) {
    while lines
        .last()
        .is_some_and(|l| l.iter().all(u8::is_ascii_whitespace))
    {
        lines.pop();
    }
    if !lines.is_empty() {
        lines.push(Vec::new());
    }
    lines.extend(table.lines().map(|l| l.as_bytes().to_vec()));
    lines.push(Vec::new());
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod tests;
