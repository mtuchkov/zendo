//! Save a record of the trust (docs/zendo/trust-records.md): zendo puts the record into the text
//! of the config file, in the form that the list `trusted_dirs` has, and changes no other char
//! of the file (TRUST-5).

use super::CONFIG_HEAD;
use super::trust::Trust;
use super::write::{same, same_list, same_table};
use std::path::{Path, PathBuf};
use toml_edit::{Document, Item, Table, Value};
use std::str;
use std::cmp::Reverse;

const KEY: &str = "trusted_dirs";
const BOM: char = '\u{feff}';

/// A new record of the list `key`: its fields, each a text, as its folder, its user and its time.
pub(super) struct Record<'a> {
    pub key: &'static str,
    pub fields: Vec<(&'static str, &'a str)>,
}

impl Record<'_> {
    fn fields(&self) -> Vec<(&'static str, String)> {
        self.fields.iter().map(|(k, v)| (*k, quoted(v))).collect()
    }

    /// `{ dir = "…", user = "…", since = "…" }`
    fn inline(&self) -> String {
        format!("{{ {} }}", self.fields().iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", "))
    }

    /// The lines of a `[[trusted_dirs]]` table.
    fn table(&self, nl: &str) -> String {
        format!("[[{}]]{nl}{}", self.key, self.fields().iter().map(|(k, v)| format!("{k} = {v}{nl}")).collect::<String>())
    }

    /// The value `v` of the list is this record.
    fn is(&self, v: &toml::Value) -> bool {
        self.fields.iter().all(|(k, text)| v.get(*k) == Some(&toml::Value::from(*text)))
    }
}

/// `text` with `record` at the end of its list, in the form of the list, and no other change; None
/// when zendo cannot put it in so (TRUST-5, REPO-5).
pub(super) fn insert(text: &str, record: &Record) -> Option<String> {
    let list = written(text, record.key)?;
    with_record(text, &list, record)
}

/// Add a record of `user` for each of `folders` to `trusted_dirs` in the config file `path`, with
/// the time of now; all other content stays (TRUST-5, TRUST-9). The write is in place, with a
/// backup, under the lock of the file in `locks` (ADR 0029).
pub(super) fn save(locks: &Path, path: &Path, folders: &[PathBuf], user: &str) -> Result<(), String> {
    // A record names its folder as a text.
    if let Some(odd) = folders.iter().find(|f| f.to_str().is_none()) {
        return Err(format!("the path of {} is no text, so zendo cannot write a record for it", odd.display()));
    }
    // The records go into the text that is there under the lock (WRITE-17).
    super::change_in_folder(locks, path, |bytes| {
        let before = str::from_utf8(bytes.unwrap_or_default()).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        with_records(path, before, folders, user).map(|text| text.map(String::into_bytes))
    })
}

/// The config text `before` of the file `path` with a record of `user` for each of `folders` that
/// has none; none when each has one.
fn with_records(path: &Path, before: &str, folders: &[PathBuf], user: &str) -> Result<Option<String>, String> {
    let unread = || format!("zendo cannot add a record to {} with no other change in what it reads there (the file has an error, or a form that zendo reads in another way), so zendo does not change it", path.display());
    let mut text = before.to_string();
    let list = super::read::read_text(before).0.trusted_dirs;
    let has = |dir: &String| list.iter().any(|r| r.dir() == dir && r.user() == user);
    let new: Vec<String> = folders.iter().map(|f| f.display().to_string()).filter(|d| !has(d)).collect();
    let since = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    if new.is_empty() {
        return Ok(None);
    }
    // zendo and a TOML reader read the same list, else a record of the file would not count.
    let mut written = written(&text, KEY).filter(|w| values(&list).is_some_and(|read| same_list(&read, w))).ok_or_else(unread)?;
    for dir in &new {
        text = with_record(&text, &written, &Record { key: KEY, fields: vec![("dir", dir), ("user", user), ("since", &since)] }).ok_or_else(unread)?;
        written = self::written(&text, KEY).ok_or_else(unread)?;
    }
    // zendo reads the new text as the old one with the new records at the end of the list: else
    // it would ask and add a record at every start, or a text of the file would become settings.
    if !same_reading(before, &text, &new, user) {
        return Err(unread());
    }
    Ok(Some(text))
}

/// zendo reads `after` as `before`, with a record of `user` for each folder of `new` at the end of
/// its list: the same other settings, and the same errors.
fn same_reading(before: &str, after: &str, new: &[String], user: &str) -> bool {
    let read = |text: &str| {
        let (cfg, problems) = super::read::read_text(text);
        let mut settings = toml::Table::try_from(&cfg).ok()?;
        settings.remove(KEY);
        let errors: Vec<String> = problems.into_iter().map(|p| p.error).collect();
        Some((cfg.trusted_dirs, settings, errors))
    };
    let (Some((old, was, errors)), Some((now, is, errors_now))) = (read(before), read(after)) else { return false };
    let kept = now.len() == old.len() + new.len() && values(&now[..old.len()]).zip(values(&old)).is_some_and(|(a, b)| same_list(&a, &b));
    let added = kept && now[old.len()..].iter().zip(new).all(|(r, d)| r.dir() == d && r.user() == user);
    added && same_table(&was, &is) && errors == errors_now
}

/// The records of `list` as TOML values, to compare them with `same_list`.
fn values(list: &[Trust]) -> Option<Vec<toml::Value>> {
    toml::Value::try_from(list).ok()?.as_array().cloned()
}

/// `text` as a TOML string in double quotes, on one line, with no quote between them: zendo reads
/// its config line by line, counts the quotes of a line without their escapes, and takes three
/// quotes for the start or the end of a text over several lines (TRUST-5). So a quote of either
/// kind is an escape of its code, as a control char is.
fn quoted(text: &str) -> String {
    let char_of = |c: char| match c {
        '"' => "\\u0022".to_string(),
        '\\' => "\\\\".to_string(),
        '\'' => "\\u0027".to_string(),
        c if c.is_control() => format!("\\u{:04X}", u32::from(c)),
        c => c.to_string(),
    };
    format!("\"{}\"", text.chars().map(char_of).collect::<String>())
}

/// The list `key` of the file `text`, as `trusted_dirs`, as a TOML reader reads it. None for a file with an
/// error, or with another value than a list there. One byte order mark can stand at the start.
fn written(text: &str, key: &str) -> Option<Vec<toml::Value>> {
    let list = body(text).parse::<toml::Table>().ok()?.remove(key).unwrap_or_else(|| toml::Value::Array(Vec::new()));
    list.as_array().cloned()
}

/// `text` without the byte order mark at its start.
fn body(text: &str) -> &str {
    text.strip_prefix(BOM).unwrap_or(text)
}

/// `text` with `record` at the end of its list, as `trusted_dirs`, which holds `list`. None when the
/// new text is not the old settings with the one new record: zendo then changes nothing.
fn with_record(text: &str, list: &[toml::Value], record: &Record) -> Option<String> {
    // The spans of the document count from the first char after a byte order mark.
    let body = body(text);
    let start = text.len() - body.len();
    let nl = if body.find('\n').is_some_and(|i| body[..i].ends_with('\r')) { "\r\n" } else { "\n" };
    let doc = Document::parse(body).ok()?;
    let key = record.key;
    let mut puts = match doc.get(key) {
        Some(Item::Value(Value::Array(array))) => into_list(body, array, record, nl)?,
        Some(Item::ArrayOfTables(tables)) => {
            let last = tables.iter().last()?;
            let from = ends(last).into_iter().chain(last.span().map(|s| s.end)).max()?;
            vec![after_line(body, from, nl, &record.table(nl), headers(doc.as_table()).into_iter().filter(|h| *h > from).min())]
        }
        Some(_) => return None,
        None if body.is_empty() => vec![(0, format!("{CONFIG_HEAD}{key} = [{}]{nl}", record.inline()))],
        None => {
            let line = format!("{key} = [{}]{nl}", record.inline());
            let first = headers(doc.as_table()).into_iter().min();
            match root_values(doc.as_table()).into_iter().max() {
                // After the last setting that stands before the first table.
                Some(end) => vec![(line_end(body, end), with_line_end(body, end, nl, line))],
                None => vec![new_list(body, first, nl, line)],
            }
        }
    };
    puts.sort_by_key(|(at, _)| Reverse(*at));
    let mut out = body.to_string();
    puts.iter().for_each(|(at, put)| out.insert_str(*at, put));
    // The new text is the old settings with one more record, else zendo keeps the old text.
    let (old, mut new) = (body.parse::<toml::Table>().ok()?, out.parse::<toml::Table>().ok()?);
    let now = new.remove(key)?.as_array()?.clone();
    let added = now.len() == list.len() + 1 && same_list(&now[..list.len()], list) && now.last().is_some_and(|r| record.is(r));
    let rest = old.iter().filter(|(k, _)| *k != key).count() == new.len() && new.iter().all(|(k, v)| old.get(k).is_some_and(|w| same(v, w)));
    (added && rest).then(|| format!("{}{out}", &text[..start]))
}

/// Where the record goes into the list `array` of `body`, and the text that goes there. In a list
/// over several lines the record gets a line of its own before the line of the `]`, so a comment
/// after the element before it stays with that element; that element gets a comma when it has none.
fn into_list(body: &str, array: &toml_edit::Array, record: &Record, nl: &str) -> Option<Vec<(usize, String)>> {
    let span = array.span()?;
    let close = span.end.checked_sub(1).filter(|c| body[*c..].starts_with(']'))?;
    let last = array.iter().last().and_then(Value::span);
    let from = last.as_ref().map_or(span.start + 1, |l| l.end);
    // The comma after the last element, when it has one: only blanks stand between them.
    let comma = last.as_ref().and_then(|l| body[l.end..close].find(',').filter(|i| body[l.end..l.end + i].trim().is_empty()).map(|i| l.end + i));
    let needs_comma = last.as_ref().filter(|_| comma.is_none()).map(|l| (l.end, ",".to_string()));
    let line = body[..close].rfind('\n').map(|i| i + 1).filter(|l| *l >= from && body[*l..close].trim().is_empty());
    Some(match line {
        // The `]` stands on a line of its own.
        Some(line) => {
            let indent = last.as_ref().map(|l| &body[body[..l.start].rfind('\n').map_or(0, |i| i + 1)..l.start]).filter(|i| i.trim().is_empty()).unwrap_or("  ");
            needs_comma.into_iter().chain([(line, format!("{indent}{},{nl}", record.inline()))]).collect()
        }
        // A list in one line, or a `]` after the last element.
        None => match (last, comma) {
            (None, _) => vec![(span.start + 1, record.inline())],
            (Some(_), Some(comma)) => vec![(comma + 1, format!(" {}", record.inline()))],
            (Some(l), None) => vec![(l.end, format!(", {}", record.inline()))],
        },
    })
}

/// The ends of the values of the table `t`, with the values of its dotted keys.
fn ends(t: &Table) -> Vec<usize> {
    t.iter().flat_map(|(_, item)| match item {
        Item::Value(v) => v.span().map(|s| s.end).into_iter().collect(),
        Item::Table(sub) if sub.is_dotted() => ends(sub),
        _ => Vec::new(),
    })
    .collect()
}

/// The ends of the settings that stand before the first table header.
fn root_values(root: &Table) -> Vec<usize> {
    ends(root)
}

/// The starts of the table headers of the document.
fn headers(t: &Table) -> Vec<usize> {
    let of = |sub: &Table| sub.span().map(|s| s.start).into_iter().chain(headers(sub)).collect::<Vec<_>>();
    t.iter().flat_map(|(_, item)| match item {
        Item::Table(sub) if !sub.is_dotted() => of(sub),
        Item::ArrayOfTables(tables) => tables.iter().flat_map(of).collect(),
        Item::Table(sub) => headers(sub),
        _ => Vec::new(),
    })
    .collect()
}

/// The start of the line after the one that holds `at`; the end of the text without one.
fn line_end(body: &str, at: usize) -> usize {
    body[at..].find('\n').map_or(body.len(), |i| at + i + 1)
}

/// `put` for the place after the line of `at`: with a line end before it when that line has none.
fn with_line_end(body: &str, at: usize, nl: &str, put: String) -> String {
    if body[at..].contains('\n') {
        return put;
    }
    // The last line of the file: the new line goes after it, and the file keeps no line end at its
    // end when it had none.
    format!("{nl}{}", put.strip_suffix(nl).unwrap_or(&put))
}

/// The start of the comment lines that stand on the table header at `header`, without a line
/// between them, not before `from`.
fn above(body: &str, header: usize, from: usize) -> usize {
    let mut at = body[..header].rfind('\n').map_or(0, |i| i + 1);
    while at > from {
        let line = body[..at - 1].rfind('\n').map_or(0, |i| i + 1);
        if line < from || !body[line..at].trim_start().starts_with('#') {
            break;
        }
        at = line;
    }
    at
}

/// A new table `table` after the line of `from`, the end of the last table of the list: before
/// the next table header `next` and its comment lines, or at the end of the text.
fn after_line(body: &str, from: usize, nl: &str, table: &str, next: Option<usize>) -> (usize, String) {
    let line = line_end(body, from);
    match next {
        Some(next) => {
            let at = above(body, next, line).max(line);
            let blank = body[..at].ends_with(&format!("{nl}{nl}"));
            (at, format!("{}{table}{nl}", if blank { "" } else { nl }))
        }
        None if body.ends_with('\n') => (body.len(), format!("{nl}{table}")),
        // The file keeps no line end at its end when it had none.
        None => (body.len(), format!("{nl}{nl}{}", table.strip_suffix(nl).unwrap_or(table))),
    }
}

/// A new list `line` in a file without a setting before its first table at `first`: above that
/// table and its comment lines. A comment at the top of the file is the head of the file, so the
/// list goes after it.
fn new_list(body: &str, first: Option<usize>, nl: &str, line: String) -> (usize, String) {
    match first.map(|h| (h, above(body, h, 0))) {
        Some((header, 0)) => {
            let at = body[..header].rfind('\n').map_or(0, |i| i + 1);
            (at, format!("{line}{nl}"))
        }
        Some((_, at)) => (at, format!("{line}{nl}")),
        None if body.ends_with('\n') => (body.len(), line),
        None => (body.len(), format!("{nl}{}", line.strip_suffix(nl).unwrap_or(&line))),
    }
}
