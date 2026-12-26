//! Save a record of the consent to a repository file (docs/zendo/repo-consent.md): zendo removes the
//! records of the user for the folder, puts the new record into the text of the config in the form
//! of the list, as a record of the trust goes in (trust_save.rs), and changes no other line (REPO-5).

use super::trust_save::{Record, insert};
use super::write::{same, same_table};
use std::path::Path;
use std::str;
use toml_edit::{Array, DocumentMut, Item, Value};

const KEY: &str = "repo_consents";
const BOM: char = '\u{feff}';

/// A new record: the folder, the hash of the content, the user and the answer, `y` or `never`; the
/// home folder, for `~` in the folders of the records.
pub(super) struct Answer<'a> {
    pub dir: &'a Path,
    pub home: &'a Path,
    pub hash: &'a str,
    pub user: &'a str,
    pub answer: &'a str,
}

impl Answer<'_> {
    /// The record of the list is a record of this user for this folder: its folder names the same
    /// folder on the disk, as the reading of the records finds it (REPO-6).
    fn mine(&self, dir: Option<&str>, user: Option<&str>) -> bool {
        let at = |d: &str| super::agent_env::expand(d, self.home);
        user == Some(self.user)
            && dir.map(at).is_some_and(|d| {
                d.is_absolute() && super::trust::real(&d) == super::trust::real(self.dir)
            })
    }
}

/// Keep the record `a` in the config file `path`, with the time of now, in place of each record of
/// the user for the folder; all other content stays. The write is in place, with a backup, under
/// the lock of the file in `locks` (ADR 0029, FAIL-2).
pub(super) fn save(locks: &Path, path: &Path, a: &Answer) -> Result<(), String> {
    let dir = a.dir.to_str().ok_or_else(|| {
        format!(
            "the path of {} is no text, so zendo cannot write a record for it",
            a.dir.display()
        )
    })?;
    let since = chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    let hash = (a.answer == "y").then_some(("hash", a.hash));
    let fields = [("dir", dir)]
        .into_iter()
        .chain(hash)
        .chain([
            ("user", a.user),
            ("since", since.as_str()),
            ("answer", a.answer),
        ])
        .collect();
    let record = Record { key: KEY, fields };
    super::change_in_folder(locks, path, |bytes| {
        let before = str::from_utf8(bytes.unwrap_or_default())
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let unread = || {
            format!(
                "zendo cannot add a record to {} with no other change in what it reads there (the file has an error, or a form that zendo reads in another way), so zendo does not change it",
                path.display()
            )
        };
        let after = without_mine(before, a).and_then(|text| insert(&text, &record));
        after
            .filter(|after| same_reading(before, after, a, &record))
            .map(|t| Some(t.into_bytes()))
            .ok_or_else(unread)
    })
}

/// The config text `before` without the records of the user for the folder of `a`; the text as it
/// is when it has none. Its byte order mark, its line ends and its last line keep their form.
fn without_mine(before: &str, a: &Answer) -> Option<String> {
    let body = before.strip_prefix(BOM).unwrap_or(before);
    let list = body
        .parse::<toml::Table>()
        .ok()?
        .remove(KEY)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    if !list.iter().any(|v| {
        a.mine(
            v.get("dir").and_then(toml::Value::as_str),
            v.get("user").and_then(toml::Value::as_str),
        )
    }) {
        return Some(before.to_string());
    }
    let crlf = body.contains("\r\n");
    let lf = body.replace("\r\n", "\n");
    // Mixed line ends: zendo does not choose one.
    if crlf && (lf.contains('\r') || body.matches('\n').count() != body.matches("\r\n").count()) {
        return None;
    }
    let open = !lf.is_empty() && !lf.ends_with('\n');
    let text = if open { format!("{lf}\n") } else { lf };
    let mut doc: DocumentMut = text.parse().ok()?;
    // A text that the editor would not write back as it is: zendo does not change it.
    if doc.to_string() != text {
        return None;
    }
    let of = |dir: Option<&Value>, user: Option<&Value>| {
        a.mine(dir.and_then(Value::as_str), user.and_then(Value::as_str))
    };
    match doc.get_mut(KEY)? {
        Item::Value(Value::Array(list)) => drop_from(list, &|v| {
            v.as_inline_table()
                .is_some_and(|t| of(t.get("dir"), t.get("user")))
        }),
        Item::ArrayOfTables(tables) => tables.retain(|t| {
            !of(
                t.get("dir").and_then(Item::as_value),
                t.get("user").and_then(Item::as_value),
            )
        }),
        _ => return None,
    }
    let out = doc.to_string();
    // The last line keeps no line end when it had none.
    let out = match out.strip_suffix('\n') {
        Some(kept) if open => kept.to_string(),
        _ => out,
    };
    let out = if crlf { out.replace('\n', "\r\n") } else { out };
    Some(if before.starts_with(BOM) {
        format!("{BOM}{out}")
    } else {
        out
    })
}

/// `list` without the values of `mine`: the line of a removed value goes with it, so a comment
/// after it on its line, which the next value holds before itself, goes too; the lines before the
/// next value stay, a comment on a line of its own too (REPO-5).
fn drop_from(list: &mut Array, mine: &dyn Fn(&Value) -> bool) {
    let mut i = 0;
    while i < list.len() {
        if !list.get(i).is_some_and(mine) {
            i += 1;
            continue;
        }
        let gone = list.remove(i);
        let text = |v: Option<&toml_edit::RawString>| {
            v.and_then(toml_edit::RawString::as_str)
                .unwrap_or_default()
                .to_string()
        };
        if let Some(next) = list.get_mut(i) {
            let prefix = joined(&text(gone.decor().prefix()), &text(next.decor().prefix()));
            next.decor_mut().set_prefix(prefix);
        }
    }
}

/// The prefix of the next value after a removed value with the prefix `gone`, from its own prefix
/// `next`: the lines before the removed value stay, and the rest of its line goes. A next value on
/// the same line gets the prefix of the removed value; else the lines of `next` after the line of
/// the removed value stay.
fn joined(gone: &str, next: &str) -> String {
    let Some(end) = next.find('\n') else {
        return gone.to_string();
    };
    match gone.rfind('\n') {
        Some(last) => format!("{}{}", &gone[..=last], &next[end + 1..]),
        None => next[end..].to_string(),
    }
}

/// zendo reads `after` as `before`, with the records of the user for the folder of `a` replaced by
/// `record` at the end of the list: the same other settings, and the same errors.
fn same_reading(before: &str, after: &str, a: &Answer, record: &Record) -> bool {
    let read = |text: &str| {
        let (cfg, problems) = super::read::read_text(text);
        let mut settings = toml::Table::try_from(&cfg).ok()?;
        let list = settings
            .remove(KEY)
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        Some((
            list,
            settings,
            problems.into_iter().map(|p| p.error).collect::<Vec<_>>(),
        ))
    };
    let (Some((old, was, errors)), Some((now, is, errors_now))) = (read(before), read(after))
    else {
        return false;
    };
    let of = |v: &toml::Value| {
        a.mine(
            v.get("dir").and_then(toml::Value::as_str),
            v.get("user").and_then(toml::Value::as_str),
        )
    };
    let kept: Vec<&toml::Value> = old.iter().filter(|v| !of(v)).collect();
    let is_new = |v: &toml::Value| {
        record
            .fields
            .iter()
            .all(|(k, text)| v.get(*k).and_then(toml::Value::as_str) == Some(*text))
    };
    let added = now.len() == kept.len() + 1
        && kept.iter().zip(&now).all(|(a, b)| same(a, b))
        && now.last().is_some_and(is_new);
    added && same_table(&was, &is) && errors == errors_now
}
