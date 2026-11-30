//! Save a record of the trust (docs/zendo/trust-records.md): zendo adds the record to the list
//! `trusted_dirs` of the config file in the form that the list has, and changes no other char of
//! the file (TRUST-5).

use super::trust::Trust;
use super::{CONFIG_HEAD, UserConfig};
use std::path::{Path, PathBuf};
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

const KEY: &str = "trusted_dirs";

/// Add a record of `user` for each of `folders` to `trusted_dirs` in the config file `path`, with
/// the time of now; all other content stays (TRUST-5, TRUST-9).
pub(super) fn save(path: &Path, folders: &[PathBuf], user: &str) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let unread = || format!("{} has an error, or a trusted_dirs that zendo cannot read whole, so zendo does not change it", path.display());
    let list = UserConfig::load_from(path).trusted_dirs;
    let mut doc = whole_list(&text, &list).ok_or_else(unread)?;
    let has = |dir: &String| list.iter().any(|r| r.dir() == dir && r.user() == user);
    let new: Vec<String> = folders.iter().map(|f| f.display().to_string()).filter(|d| !has(d)).collect();
    if new.is_empty() {
        return Ok(());
    }
    let since = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    let fields = |dir: &String| [("dir", dir.clone()), ("user", user.to_string()), ("since", since.clone())];
    let out = match doc.get_mut(KEY) {
        Some(Item::ArrayOfTables(tables)) => {
            new.iter().for_each(|d| tables.push(Table::from_iter(fields(d))));
            doc.to_string()
        }
        Some(Item::Value(Value::Array(array))) => {
            new.iter().for_each(|d| push(array, InlineTable::from_iter(fields(d))));
            doc.to_string()
        }
        Some(_) => return Err(unread()),
        // A file without settings before its first table, as a new one: the list goes after the
        // comments at its top. Else it goes after the last setting there.
        None => with_new_list(&text, doc, Array::from_iter(new.iter().map(|d| InlineTable::from_iter(fields(d))))),
    };
    // A file with the line ends of Windows keeps them in the new lines.
    let crlf = text.contains("\r\n") && !text.replace("\r\n", "").contains('\n');
    let out = if crlf { out.replace("\r\n", "\n").replace('\n', "\r\n") } else { out };
    let write = || {
        path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        crate::atomic::write(path, out)
    };
    write().map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The file `text` as a document, when zendo read its whole `trusted_dirs` into `list`: a new
/// record must not take the place of what zendo did not read, as the record of another user. None
/// for a file with an error, or with a list in a form that zendo does not read.
fn whole_list(text: &str, list: &[Trust]) -> Option<DocumentMut> {
    let written = text.parse::<toml::Table>().ok()?.get(KEY).cloned().unwrap_or_else(|| toml::Value::Array(Vec::new()));
    let read = toml::Value::try_from(list).ok()?;
    (written == read).then(|| text.parse::<DocumentMut>().ok()).flatten()
}

/// Add `record` to `array` as its elements stand: in a list over several lines, on a line of its
/// own with the indent of the last element and a comma after it.
fn push(array: &mut Array, record: InlineTable) {
    let before = array.iter().last().and_then(|v| v.decor().prefix()).and_then(|p| p.as_str()).unwrap_or("");
    let lines = before.contains('\n') || array.trailing().as_str().is_some_and(|t| t.contains('\n'));
    let mut value = Value::InlineTable(record);
    if lines {
        let indent = before.rsplit('\n').next().filter(|_| before.contains('\n')).unwrap_or("  ");
        value.decor_mut().set_prefix(format!("\n{indent}"));
        array.push_formatted(value);
        array.set_trailing_comma(true);
    } else {
        array.push(value);
    }
}

/// `text` with the new list `array` under the key `trusted_dirs`.
fn with_new_list(text: &str, mut doc: DocumentMut, array: Array) -> String {
    let line_end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let settings = doc.iter().any(|(_, item)| item.is_value());
    if settings {
        doc.insert(KEY, Item::Value(Value::Array(array)));
        return doc.to_string();
    }
    // No setting stands before the first table: the list goes above that table and the comment
    // lines that stand on it, after the comments at the top of the file.
    let line = format!("{KEY} = {array}{line_end}");
    let lines: Vec<(usize, &str)> = text.split_inclusive('\n').map(|l| (l.as_ptr() as usize - text.as_ptr() as usize, l.trim())).collect();
    let table = lines.iter().position(|(_, l)| l.starts_with('['));
    let above = |i: usize| lines[..i].iter().rev().take_while(|(_, l)| l.starts_with('#')).count();
    match table.map(|i| lines[i - above(i)].0) {
        // A comment at the very top is the head of the file, not the comment of the table.
        Some(0) | None if text.is_empty() => format!("{CONFIG_HEAD}{line}"),
        Some(0) => format!("{line}{line_end}{text}"),
        Some(at) => format!("{}{line}{line_end}{}", &text[..at], &text[at..]),
        None if text.ends_with('\n') => format!("{text}{line}"),
        None => format!("{text}{line_end}{line}"),
    }
}
