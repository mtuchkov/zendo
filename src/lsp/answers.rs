//! The answers of a language server as zendo types (ADR 0037): the places of a definition, a type,
//! the implementations and the uses of a name, and the markdown of a hover. No JSON leaves this
//! module.

use super::position::{Encoding, from_server, path_of};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A place in a file: `line` counts from 0, as the lines of a text of zendo and of the protocol do,
/// and `column` is a char of the line, as the cursor of zendo is. `text` is the text of the line,
/// for the Symbols tab of the find panel (NAV-6, NAV-29): empty where zendo has no such line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub path: PathBuf,
    pub line: usize,
    pub column: usize,
    pub text: String,
}

/// The text of a line of a file, as zendo has it: the text of the note pane for an open file, else
/// the file on disk. None: zendo has no such line.
pub type Lines<'a> = dyn Fn(&Path, usize) -> Option<String> + 'a;

/// The places of the answer to a request of a definition, a type, the implementations or the uses:
/// a `Location`, a `LocationLink` (the place of its selection), a list of either, or null. A
/// place in a file that is not on disk keeps the column of the server.
pub fn places(result: &Value, encoding: Encoding, lines: &Lines) -> Vec<Place> {
    let one = |v: &Value| place(v, encoding, lines);
    match result {
        Value::Array(list) => list.iter().filter_map(one).collect(),
        other => one(other).into_iter().collect(),
    }
}

/// The files of the places of an answer: a column needs the text of its line, and the list of the
/// places shows the text of each line (NAV-6).
pub fn files(result: &Value) -> Vec<PathBuf> {
    let list = match result {
        Value::Array(list) => list.iter().collect(),
        other => vec![other],
    };
    let mut out: Vec<PathBuf> = list.into_iter().filter_map(spot).map(|(path, _, _)| path).collect();
    out.sort();
    out.dedup();
    out
}

/// The file, the line and the column of the server of a `Location` or a `LocationLink`.
fn spot(v: &Value) -> Option<(PathBuf, usize, u32)> {
    let (uri, start) = match v.get("targetUri") {
        Some(uri) => (uri, &v["targetSelectionRange"]["start"]),
        None => (v.get("uri")?, &v["range"]["start"]),
    };
    let path = path_of(uri.as_str()?)?;
    let line = usize::try_from(start["line"].as_u64()?).ok()?;
    let units = u32::try_from(start["character"].as_u64()?).ok()?;
    Some((path, line, units))
}

fn place(v: &Value, encoding: Encoding, lines: &Lines) -> Option<Place> {
    let (path, line, units) = spot(v)?;
    let text = lines(&path, line);
    let column = text.as_deref().map_or(units as usize, |text| from_server(text, units, encoding));
    Some(Place { path, line, column, text: text.unwrap_or_default() })
}

/// The markdown of a hover: a `MarkupContent` of markdown gives its value, one of plain text a
/// block of code with no language, so that it shows as it is (NAV-17), a `MarkedString` with a
/// language gives a block of code, and a list gives each part, with an empty line between. None:
/// the hover has nothing to show (NAV-15).
pub fn hover_text(result: &Value) -> Option<String> {
    let text = match &result["contents"] {
        Value::Array(parts) => parts.iter().filter_map(part).collect::<Vec<_>>().join("\n\n"),
        one => part(one)?,
    };
    (!text.trim().is_empty()).then_some(text)
}

fn part(v: &Value) -> Option<String> {
    if let Some(text) = v.as_str() {
        return Some(text.to_string());
    }
    let value = v["value"].as_str().filter(|t| !t.trim().is_empty())?;
    Some(match (v["language"].as_str(), v["kind"].as_str()) {
        (Some(language), _) => fenced(language, value),
        // Plain text shows as it is: a fence of `text` gets no colors of a language (NAV-17).
        (None, Some("plaintext")) => fenced("text", value),
        _ => value.to_string(),
    })
}

/// A block of code with a fence longer than each run of backticks of `value`.
fn fenced(language: &str, value: &str) -> String {
    let longest = value.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{language}\n{value}\n{fence}")
}

#[cfg(test)]
#[path = "answers_tests.rs"]
mod tests;
