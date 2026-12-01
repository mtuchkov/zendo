//! Read a config that a typo does not break (docs/zendo/cli/cli.md, CMD-17, CMD-18). Each table
//! header starts a block; a block with an error is read setting by setting, so a line with an
//! error costs only its own setting.

use super::UserConfig;
use std::collections::{HashMap, HashSet};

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
    pub fn body(&self) -> std::ops::Range<usize> {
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
    let starts: Vec<usize> = std::iter::once(0).chain((1..lines.len()).filter(|&i| is[i])).collect();
    let ends = starts.iter().skip(1).copied().chain(std::iter::once(lines.len()));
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

/// What the reader found so far.
#[derive(Default)]
struct Reader {
    all: toml::Table,
    problems: Vec<Problem>,
    /// The first line of each setting.
    at: HashMap<String, usize>,
    /// The number of lines of the setting that starts at each line of the file.
    sizes: Vec<usize>,
    /// The lists of tables that headers as `[[trusted_dirs]]` made so far.
    rows: HashSet<String>,
    /// The name of the header of the block that the reader reads.
    header: Option<String>,
}

/// The header line `line` starts a table of a list, as `[[trusted_dirs]]`.
fn row_header(line: &str) -> bool {
    line.trim_start_matches('\u{feff}').trim_start().starts_with("[[")
}

impl Reader {
    fn problem(&mut self, line: usize, error: impl std::fmt::Display) {
        let error = error.to_string();
        self.problems.push(Problem { line: Some(line), error: error.lines().next().unwrap_or("").trim().to_string() });
    }

    /// Take the settings of `t`, which start at `line`; a setting that was there already is a
    /// problem, and the last one counts.
    fn take(&mut self, t: toml::Table, line: usize) {
        let mut twice = Vec::new();
        let Reader { all, rows, header, .. } = self;
        merge(all, t, "", &mut twice, &Lists { rows, header: header.as_deref() });
        if !twice.is_empty() {
            self.problem(line, format!("{} set twice; zendo uses the last", twice.join(", ")));
        }
    }

    fn block(&mut self, lines: &[&str], b: &Block) {
        self.header = b.name.clone();
        match lines[b.start..b.end].join("\n").parse::<toml::Table>() {
            Ok(t) => self.take(t, b.start + 1),
            Err(_) => self.settings(lines, b),
        }
        if let Some(name) = b.name.clone().filter(|_| row_header(lines[b.start])) {
            self.rows.insert(name);
        }
    }

    /// A block with an error, setting by setting: a list or a text over lines stays one setting,
    /// and a setting with an error is a problem at its line.
    fn settings(&mut self, lines: &[&str], b: &Block) {
        let head = b.name.as_ref().map(|_| format!("{}\n", lines[b.start]));
        if let Some(Err(e)) = head.as_ref().map(|h| h.parse::<toml::Table>()) {
            return self.problem(b.start + 1, e.message());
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
                (Err(e), _) => self.problem(i + 1, e.message()),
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
            merge(row, std::mem::take(new), name, &mut twice, &Lists { rows: &HashSet::new(), header: None });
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
            for (k, n) in found {
                self.at.entry(k).or_insert(n);
            }
        }
    }

    /// Each setting on its own: a value of the wrong type costs only its setting.
    fn finish(mut self) -> (UserConfig, Vec<Problem>) {
        self.profile_values();
        let mut good = toml::Table::new();
        for (k, v) in std::mem::take(&mut self.all) {
            if k == "env" {
                // PROFILE-5: an older zendo kept variables outside a profile.
                let line = self.at.get(&k).copied().unwrap_or(0);
                self.problem(line, "[env] is not used: put the variables of the agents into a profile, [profiles.<name>]; for the CA certificates of the system, set system_ca = true");
                continue;
            }
            let one = toml::Table::from_iter([(k.clone(), v.clone())]);
            match toml::Value::Table(one).try_into::<UserConfig>() {
                Ok(_) => drop(good.insert(k, v)),
                Err(e) => {
                    let line = self.at.get(&k).copied().unwrap_or(0);
                    self.problem(line, format!("{k}: {}", e.message()));
                }
            }
        }
        self.problems.sort_by_key(|p| p.line);
        (toml::Value::Table(good).try_into().unwrap_or_default(), self.problems)
    }
}

impl Reader {
    /// PROFILE-9: a number, `true` or `false` in a profile is its text; a value of another kind
    /// costs only its own variable.
    fn profile_values(&mut self) {
        let line = self.at.get("profiles").copied().unwrap_or(0);
        let Some(toml::Value::Table(profiles)) = self.all.get_mut("profiles") else { return };
        let mut bad = Vec::new();
        profiles.retain(|name, v| {
            if !v.is_table() {
                bad.push(format!("profiles.{name}: a profile is a table, [profiles.{name}], so zendo skips it"));
            }
            v.is_table()
        });
        for (name, vars) in profiles.iter_mut().filter_map(|(n, v)| v.as_table_mut().map(|t| (n, t))) {
            vars.retain(|k, v| {
                let text = matches!(v, toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_)).then(|| v.to_string());
                let keep = text.is_some() || v.is_str();
                if let Some(t) = text {
                    *v = toml::Value::String(t);
                }
                if !keep {
                    bad.push(format!("profiles.{name}.{k}: a variable of a profile is a text, a number, true or false"));
                }
                keep
            });
        }
        for b in bad {
            self.problem(line, b);
        }
    }
}

/// The table of the list in `t`, a table read from a header `[[name]]` and its settings.
fn row_of(t: &mut toml::Table) -> Option<&mut toml::Table> {
    match t.iter_mut().next()?.1 {
        toml::Value::Array(list) => list.first_mut()?.as_table_mut(),
        toml::Value::Table(inner) => row_of(inner),
        _ => None,
    }
}

/// The lists of tables that headers made, and the name of the header of the block of the settings
/// that the reader puts in.
struct Lists<'a> {
    rows: &'a HashSet<String>,
    header: Option<&'a str>,
}

/// Put the settings of `from` into `into`: the tables of one setting, as `[keys.read]` and
/// `[keys.write]`, go together; a value that was there already goes into `twice`.
fn merge(into: &mut toml::Table, from: toml::Table, path: &str, twice: &mut Vec<String>, lists: &Lists) {
    for (k, v) in from {
        let name = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        if let (Some(toml::Value::Table(a)), toml::Value::Table(b)) = (into.get_mut(&k), &v) {
            merge(a, b.clone(), &name, twice, lists);
            continue;
        }
        // Only a list that headers as `[[trusted_dirs]]` made takes more: a header under it, as
        // `[trusted_dirs.meta]` or `[[trusted_dirs.more]]`, puts its table into the last table of the
        // list, and another header of the list puts a table at its end, as TOML reads them.
        let made = lists.rows.contains(&name);
        let under = made && lists.header.is_some_and(|h| h.starts_with(&format!("{name}.")));
        if let (true, Some(toml::Value::Array(a)), toml::Value::Table(b)) = (under, into.get_mut(&k), &v)
            && let Some(toml::Value::Table(last)) = a.last_mut()
        {
            merge(last, b.clone(), &name, twice, lists);
            continue;
        }
        if let (true, Some(toml::Value::Array(a)), toml::Value::Array(b)) = (made && !under, into.get_mut(&k), &v) {
            a.extend(b.clone());
            continue;
        }
        if into.insert(k, v).is_some() {
            twice.push(name);
        }
    }
}

/// The settings of `text` without an error, and the lines with one (CMD-17, CMD-18).
pub fn read_text(text: &str) -> (UserConfig, Vec<Problem>) {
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
    r.finish()
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
