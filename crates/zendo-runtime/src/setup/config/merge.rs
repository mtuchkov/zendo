//! The merge of the blocks of a config file (docs/zendo/cli/cli.md, CMD-17, CMD-18): zendo reads
//! each block alone and puts its settings together, as TOML reads the whole file.

use std::collections::HashSet;

/// The table of the list in `t`, a table read from a header `[[name]]` and its settings.
pub(super) fn row_of(t: &mut toml::Table) -> Option<&mut toml::Table> {
    match t.iter_mut().next()?.1 {
        toml::Value::Array(list) => list.first_mut()?.as_table_mut(),
        toml::Value::Table(inner) => row_of(inner),
        _ => None,
    }
}

/// The lists of tables that headers made, and the name of the header of the block of the settings
/// that the reader puts in.
pub(super) struct Lists<'a> {
    pub(super) rows: &'a HashSet<Vec<String>>,
    pub(super) header: Option<&'a [String]>,
}

/// Where `merge` is: the dotted name of the setting, for a problem, and its keys.
#[derive(Default)]
pub(super) struct Path {
    pub(super) name: String,
    pub(super) keys: Vec<String>,
}

impl Path {
    fn and(&self, k: &str) -> Path {
        let name = if self.name.is_empty() {
            k.to_string()
        } else {
            format!("{}.{k}", self.name)
        };
        Path {
            name,
            keys: [self.keys.as_slice(), &[k.to_string()]].concat(),
        }
    }
}

/// The keys of a header line as TOML reads them: `["x", "y"]` for `[[ x . "y" ]]`; None when the
/// line does not read.
pub(super) fn header_keys(line: &str) -> Option<Vec<String>> {
    let mut t = format!("{}\n", line.trim_start_matches('\u{feff}'))
        .parse::<toml::Table>()
        .ok()?;
    let mut keys = Vec::new();
    while let Some((k, v)) = t.into_iter().next() {
        keys.push(k);
        t = match v {
            toml::Value::Table(inner) => inner,
            _ => break,
        };
    }
    Some(keys)
}

/// Put the settings of `from` into `into`: the tables of one setting, as `[keys.read]` and
/// `[keys.write]`, go together; a value that was there already goes into `twice`.
pub(super) fn merge(
    into: &mut toml::Table,
    from: toml::Table,
    path: &Path,
    twice: &mut Vec<String>,
    lists: &Lists,
) {
    for (k, v) in from {
        let here = path.and(&k);
        if let (Some(toml::Value::Table(a)), toml::Value::Table(b)) = (into.get_mut(&k), &v) {
            merge(a, b.clone(), &here, twice, lists);
            continue;
        }
        // Only a list that headers as `[[trusted_dirs]]` made takes more: a header under it, as
        // `[trusted_dirs.meta]` or `[[trusted_dirs.more]]`, puts its table into the last table of the
        // list, and another header of the list puts a table at its end, as TOML reads them.
        let made = lists.rows.contains(&here.keys);
        let under = made
            && lists
                .header
                .is_some_and(|h| h.len() > here.keys.len() && h.starts_with(&here.keys));
        if let (true, Some(toml::Value::Array(a)), toml::Value::Table(b)) =
            (under, into.get_mut(&k), &v)
            && let Some(toml::Value::Table(last)) = a.last_mut()
        {
            merge(last, b.clone(), &here, twice, lists);
            continue;
        }
        if let (true, Some(toml::Value::Array(a)), toml::Value::Array(b)) =
            (made && !under, into.get_mut(&k), &v)
        {
            a.extend(b.clone());
            continue;
        }
        if into.insert(k, v).is_some() {
            twice.push(here.name);
        }
    }
}
