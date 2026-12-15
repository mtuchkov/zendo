//! Read a config that a typo does not break (docs/zendo/cli/cli.md, CMD-17, CMD-18). Each table
//! header starts a block; a block with an error is read setting by setting, so a line with an
//! error costs only its own setting.

use super::UserConfig;
use super::merge::{Lists, Path, header_keys, merge, row_of};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::{iter, mem};
use std::fmt::Display;
use std::ops::Range;

/// A line of the config with an error (CMD-18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The line, from 1; None when the file cannot be read at all.
    pub line: Option<usize>,
    /// The error, on one line.
    pub error: String,
}

/// The lines of one block: from a table header to the next, or the settings before the first.
pub(super) struct Block {
    pub start: usize,
    pub end: usize,
    /// The name of the header: `notes` for `[notes]`, `keys.read` for `[keys.read]`; None for the
    /// settings before the first table.
    pub name: Option<String>,
}

impl Block {
    /// The lines of the settings: without the header.
    pub fn body(&self) -> Range<usize> {
        self.start + usize::from(self.name.is_some())..self.end
    }

    /// The setting of the block: `keys` for `[keys.read]`.
    pub fn key(&self) -> Option<&str> {
        self.name.as_deref().map(|n| n.split('.').next().unwrap_or(n))
    }
}

pub(super) use super::scan::headers;

/// The name of a header line: `keys.read` for `[keys.read]`, `name_models` for `[name_models`.
fn header_name(line: &str) -> String {
    let name = line.trim().trim_start_matches('\u{feff}').trim_start_matches('[');
    let name = name.split(']').next().unwrap_or(name);
    name.split('.').map(|s| s.trim().trim_matches(['"', '\''])).collect::<Vec<_>>().join(".")
}

/// The blocks of `lines`, whose table headers are `is`.
pub(super) fn blocks_of(lines: &[&str], is: &[bool]) -> Vec<Block> {
    let starts: Vec<usize> = iter::once(0).chain((1..lines.len()).filter(|&i| is[i])).collect();
    let ends = starts.iter().skip(1).copied().chain(iter::once(lines.len()));
    let name = |s: usize| is.get(s).copied().unwrap_or(false).then(|| header_name(lines[s]));
    starts.iter().zip(ends).map(|(&start, end)| Block { start, end, name: name(start) }).collect()
}

/// The setting of a line: `sound` for `sound = true`, `notes` for `notes.path = "/n"`.
pub(super) fn line_key(line: &str) -> Option<String> {
    line_path(line).map(|p| p.split('.').next().unwrap_or(&p).to_string())
}

/// The whole name of the setting of a line: `notes.path` for `notes.path = "/n"`.
pub(super) fn line_path(line: &str) -> Option<String> {
    let name = line.split_once('=')?.0.trim();
    let path: Vec<&str> = name.split('.').map(|s| s.trim().trim_matches(['"', '\''])).collect();
    (!name.is_empty() && !name.starts_with('#') && path.iter().all(|s| !s.is_empty())).then(|| path.join("."))
}

/// The setting that a line that does not read costs, from the keys of its name: the first key, as
/// `notes` for `notes.path`; for an older profile, its table, as `profiles.work` (PROFILE-14).
fn torn_of(keys: &[String]) -> Option<String> {
    match keys {
        [first, name, ..] if first == "profiles" => Some(format!("profiles.{name}")),
        [first, ..] => Some(first.clone()),
        [] => None,
    }
}

/// The keys of a name that may not read, up to the char `end` outside quotes: split at each `.`
/// outside quotes, as `["profiles", "a.b"]` for `profiles."a.b"`. None when no `end` comes.
fn keys_until(name: &str, end: char) -> Option<Vec<String>> {
    let (mut keys, mut key, mut quote) = (Vec::new(), String::new(), None);
    for c in name.chars() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, c) if c == end => {
                keys.push(key);
                return Some(keys.into_iter().filter(|k| !k.is_empty()).collect());
            }
            (None, '.') => keys.push(mem::take(&mut key)),
            (None, ' ' | '\t') => {}
            _ => key.push(c),
        }
    }
    None
}

/// The keys of a header that may not read, as `["profiles", "a.b"]` for `[profiles."a.b"`.
pub(super) fn header_path(line: &str) -> Vec<String> {
    let name = line.trim().trim_start_matches('\u{feff}').trim_start_matches('[');
    keys_until(&format!("{name}]"), ']').unwrap_or_default()
}

/// The keys of the name of a setting line, with quotes: `["profiles", "a.b", "A"]` for
/// `profiles."a.b".A = "1`; None for a line without `=`, or a comment.
pub(super) fn line_keys(line: &str) -> Option<Vec<String>> {
    let line = line.trim_start().trim_start_matches('\u{feff}');
    (!line.starts_with('#')).then(|| keys_until(line, '=')).flatten().filter(|k| !k.is_empty())
}

/// What the reader found so far.
#[derive(Default)]
struct Reader {
    all: toml::Table,
    problems: Vec<Problem>,
    /// The first line of each setting, and of each key of a table, as `env.A`.
    at: HashMap<String, usize>,
    /// The settings with a line or a header that does not read, and the first such problem.
    torn: BTreeMap<String, Problem>,
    /// The number of lines of the setting that starts at each line of the file.
    sizes: Vec<usize>,
    /// The keys of the lists of tables that headers as `[[trusted_dirs]]` made so far.
    rows: HashSet<Vec<String>>,
    /// The keys of the header of the block that the reader reads.
    header: Option<Vec<String>>,
}

/// The header line `line` starts a table of a list, as `[[trusted_dirs]]`.
fn row_header(line: &str) -> bool {
    line.trim_start_matches('\u{feff}').trim_start().starts_with("[[")
}

impl Reader {
    fn problem(&mut self, line: usize, error: impl Display) {
        let error = error.to_string();
        self.problems.push(Problem { line: Some(line), error: error.lines().next().unwrap_or("").trim().to_string() });
    }

    /// The setting that the line `line` of the block with the header `head` costs when it does not
    /// read; None for the header itself: from the keys of the header as TOML reads them, else as
    /// its text gives them. Under `[profiles]`, a line costs the profile of its key (PROFILE-14).
    fn block_key(&self, head: &str, line: Option<&str>) -> Option<String> {
        let keys = self.header.clone().unwrap_or_else(|| header_path(head));
        match keys.as_slice() {
            [first] if first == "profiles" => line.and_then(line_keys).and_then(|k| torn_of(&[[first.clone()].as_slice(), &k].concat())).or(Some(first.clone())),
            [first, name, ..] if first == "profiles" => Some(format!("profiles.{name}")),
            [first, ..] => Some(first.clone()),
            [] => None,
        }
    }

    /// A line of the setting `key` that does not read: a problem, and an error of the setting
    /// (PROFILE-14).
    fn torn(&mut self, line: usize, key: Option<String>, error: impl Display) {
        self.problem(line, error);
        if let (Some(k), Some(p)) = (key, self.problems.last().cloned()) {
            self.torn.entry(k).or_insert(Problem { error: format!("line {line} does not read: {}", p.error), ..p });
        }
    }

    /// Take the settings of `t`, which start at `line`; a setting that was there already is a
    /// problem, and the last one counts.
    fn take(&mut self, t: toml::Table, line: usize) {
        let mut twice = Vec::new();
        let Reader { all, rows, header, .. } = self;
        merge(all, t, &Path::default(), &mut twice, &Lists { rows, header: header.as_deref() });
        if !twice.is_empty() {
            self.problem(line, format!("{} set twice; zendo uses the last", twice.join(", ")));
        }
    }

    fn block(&mut self, lines: &[&str], b: &Block) {
        // The keys of the header as TOML reads them; a header that does not read has none.
        self.header = b.name.as_ref().and_then(|_| header_keys(lines[b.start]));
        match lines[b.start..b.end].join("\n").parse::<toml::Table>() {
            Ok(t) => self.take(t, b.start + 1),
            Err(_) => self.settings(lines, b),
        }
        if let Some(keys) = self.header.clone().filter(|_| row_header(lines[b.start])) {
            self.rows.insert(keys);
        }
    }

    /// A block with an error, setting by setting: a list or a text over lines stays one setting,
    /// and a setting with an error is a problem at its line.
    fn settings(&mut self, lines: &[&str], b: &Block) {
        let head = b.name.as_ref().map(|_| format!("{}\n", lines[b.start]));
        if let Some(Err(e)) = head.as_ref().map(|h| h.parse::<toml::Table>()) {
            return self.torn(b.start + 1, self.block_key(lines[b.start], None), e.message());
        }
        let head = head.unwrap_or_default();
        let parse = |i: usize, j: usize| format!("{head}{}", lines[i..j].join("\n")).parse::<toml::Table>();
        // The settings of a table of a list, as `[[trusted_dirs]]`, make one table of the list.
        let mut row = (b.name.is_some() && row_header(lines[b.start])).then(|| head.parse::<toml::Table>().unwrap_or_default());
        let mut i = b.body().start;
        while i < b.end {
            let size = self.sizes.get(i).copied().unwrap_or(1).clamp(1, b.end - i);
            match (parse(i, i + size), row.as_mut()) {
                (Ok(mut t), Some(all)) => self.add_to_row(all, &mut t, i + 1, b.name.as_deref().unwrap_or("")),
                (Ok(t), None) => self.take(t, i + 1),
                (Err(e), _) => {
                    let key = if b.name.is_some() { self.block_key(lines[b.start], Some(lines[i])) } else { line_keys(lines[i]).and_then(|k| torn_of(&k)) };
                    self.torn(i + 1, key, e.message());
                }
            }
            i += size;
        }
        row.into_iter().for_each(|all| self.take(all, b.start + 1));
    }

    /// Put the settings of `t`, a table of a list with one setting, into the table of the list of
    /// `all`; a setting that was there already is a problem at `line`, and the last one counts.
    fn add_to_row(&mut self, all: &mut toml::Table, t: &mut toml::Table, line: usize, name: &str) {
        let mut twice = Vec::new();
        if let (Some(row), Some(new)) = (row_of(all), row_of(t)) {
            let path = Path { name: name.to_string(), keys: Vec::new() };
            merge(row, mem::take(new), &path, &mut twice, &Lists { rows: &HashSet::new(), header: None });
        }
        if !twice.is_empty() {
            self.problem(line, format!("{} set twice; zendo uses the last", twice.join(", ")));
        }
    }

    fn lines_of_settings(&mut self, lines: &[&str], blocks: &[Block]) {
        for b in blocks {
            let found: Vec<(String, usize)> = match b.key() {
                Some(k) => vec![(k.to_string(), b.start + 1)],
                None => b.body().filter_map(|i| line_key(lines[i]).map(|k| (k, i + 1))).collect(),
            };
            // The keys of a table, as `env.A` for `A = "1"` under `[env]`, at their own lines.
            let prefix = b.name.as_ref().map(|n| format!("{n}.")).unwrap_or_default();
            let keys = b.body().filter_map(|i| line_path(lines[i]).map(|p| (format!("{prefix}{p}"), i + 1)));
            for (k, n) in found.into_iter().chain(keys) {
                self.at.entry(k).or_insert(n);
            }
        }
    }
}

/// The settings of `text` without an error, and the lines with one (CMD-17, CMD-18).
pub fn read_text(text: &str) -> (UserConfig, Vec<Problem>) {
    let parts = super::parts::parts(read_raw(text), super::parts::Origin::Config);
    (parts.config(), parts.problems)
}

/// The settings of a file as TOML reads them block by block, before the check of each setting:
/// the settings, the problems so far, and the first line of each setting.
#[derive(Clone)]
pub(super) struct Raw {
    pub all: toml::Table,
    pub problems: Vec<Problem>,
    pub at: HashMap<String, usize>,
    /// The settings with a line that does not read (PROFILE-14).
    pub torn: BTreeMap<String, Problem>,
}

/// The settings of `text`, block by block (CMD-17).
pub(super) fn read_raw(text: &str) -> Raw {
    // CRLF line endings read as LF: a bare `\r` at the end of a line is no error.
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let is = headers(&lines);
    let blocks = blocks_of(&lines, &is);
    let mut r = Reader { sizes: super::sizes::sizes(&lines, &is), ..Reader::default() };
    for b in &blocks {
        r.block(&lines, b);
    }
    r.lines_of_settings(&lines, &blocks);
    Raw { all: r.all, problems: r.problems, at: r.at, torn: r.torn }
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
