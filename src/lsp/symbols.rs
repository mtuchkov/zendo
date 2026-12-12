//! The answers of a language server about the symbols of the code (ADR 0037): the occurrences of a
//! name in its file (`textDocument/documentHighlight`, NAV-28), the calls of a function (the call
//! hierarchy, NAV-29, NAV-33) and the symbols of the project (`workspace/symbol`, NAV-29, NAV-37).
//! No JSON leaves this module but inside a `CallItem`, which the caller keeps whole.

use super::answers::{Lines, Place};
use super::position::{Encoding, from_server, path_of};
use serde_json::{Value, json};
use std::path::PathBuf;

/// How the name is used at an occurrence: the server may not know, and says text (NAV-28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Text,
    Read,
    Write,
}

/// An occurrence of a name in its file: its line from 0 and its chars `from..to` in the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub line: usize,
    pub from: usize,
    pub to: usize,
    pub access: Access,
}

/// An item of the call hierarchy of a server, kept whole: the next level of the calls asks the
/// server with it (NAV-33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallItem(String);

impl CallItem {
    pub(super) fn of(item: &Value) -> CallItem {
        CallItem(item.to_string())
    }

    /// An item of the function `name` alone, for the tests of the core.
    #[cfg(test)]
    pub fn for_test(name: &str) -> CallItem {
        CallItem::of(&json!({"name": name}))
    }

    /// The item as the server gave it.
    pub(super) fn value(&self) -> Value {
        serde_json::from_str(&self.0).unwrap_or(Value::Null)
    }
}

/// A symbol, a caller or a callee (NAV-29): the letter of its kind, its name, its container or its
/// signature, and its place; a call keeps the item of its function for the next level (NAV-33).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub kind: char,
    pub name: String,
    pub container: String,
    pub place: Place,
    pub item: Option<CallItem>,
}

/// The letter of a `SymbolKind` of the protocol: an upper case letter for a type or a module, a
/// lower case one for a member or a value, `·` for a kind that zendo does not name.
pub fn letter(kind: u64) -> char {
    match kind {
        1..=4 => 'M',
        5 | 23 | 19 => 'S',
        10 => 'E',
        11 => 'T',
        12 => 'F',
        6 | 9 => 'f',
        7 | 8 => 'p',
        13 => 'v',
        14 => 'C',
        22 => 'e',
        26 => 't',
        25 => 'o',
        _ => '·',
    }
}

/// The occurrences of the answer to `textDocument/documentHighlight`; `line` gives the text of a
/// line of the file, for the chars. A range over more than one line ends at the end of its first.
pub fn occurrences(result: &Value, encoding: Encoding, line: &dyn Fn(usize) -> Option<String>) -> Vec<Occurrence> {
    let list = result.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(|h| occurrence(h, encoding, line)).collect()
}

fn occurrence(h: &Value, encoding: Encoding, line: &dyn Fn(usize) -> Option<String>) -> Option<Occurrence> {
    let (start, end) = (&h["range"]["start"], &h["range"]["end"]);
    let n = usize::try_from(start["line"].as_u64()?).ok()?;
    let units = |v: &Value| u32::try_from(v["character"].as_u64().unwrap_or(0)).unwrap_or(u32::MAX);
    let to = if end["line"].as_u64() == Some(n as u64) { units(end) } else { u32::MAX };
    let text = line(n);
    let col = |u: u32| text.as_deref().map_or(u as usize, |t| from_server(t, u, encoding));
    let access = match h["kind"].as_u64() {
        Some(2) => Access::Read,
        Some(3) => Access::Write,
        _ => Access::Text,
    };
    let (from, to) = (col(units(start)), col(to));
    (to > from).then_some(Occurrence { line: n, from, to, access })
}

/// The first item of the answer to `textDocument/prepareCallHierarchy`: the function at the place.
/// The protocol allows more than one item, where several declarations share the place, as a name
/// that a macro or a `cfg` defines twice; rust-analyzer gives one, its definition. The calls of the
/// first item are the calls of the name that the user sees, and a merge of the calls of each item
/// would show a call once for each declaration, so zendo asks for the first.
pub fn first_item(result: &Value) -> Option<Value> {
    result.as_array()?.first().cloned()
}

/// A symbol before the chars of its column: its place counts in the units of the server.
pub(super) struct Raw {
    kind: u64,
    name: String,
    container: String,
    path: PathBuf,
    line: usize,
    units: u32,
    item: Option<Value>,
}

/// The symbols of the answer to `callHierarchy/incomingCalls`, `callHierarchy/outgoingCalls` of
/// the item `from` (where `from` is some), or `workspace/symbol` (where `calls` is none).
pub(super) fn raws(result: &Value, calls: Option<(bool, &Value)>) -> Vec<Raw> {
    let list = result.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter().filter_map(|v| raw(v, calls)).collect()
}

fn raw(v: &Value, calls: Option<(bool, &Value)>) -> Option<Raw> {
    let (item, uri, start) = match calls {
        // A call: the function that calls or is called, at the first place of the call, which is
        // in the file of the caller.
        Some((outgoing, from)) => {
            let item = if outgoing { &v["to"] } else { &v["from"] };
            let caller = if outgoing { from } else { item };
            match v["fromRanges"][0]["start"].as_object() {
                Some(_) => (Some(item), &caller["uri"], &v["fromRanges"][0]["start"]),
                None => (Some(item), &item["uri"], &item["selectionRange"]["start"]),
            }
        }
        None => (None, &v["location"]["uri"], &v["location"]["range"]["start"]),
    };
    let named = item.unwrap_or(v);
    let container = match item {
        Some(item) => item["detail"].as_str(),
        None => v["containerName"].as_str(),
    };
    Some(Raw {
        kind: named["kind"].as_u64().unwrap_or(0),
        name: named["name"].as_str()?.to_string(),
        container: container.unwrap_or_default().to_string(),
        path: path_of(uri.as_str()?)?,
        line: usize::try_from(start["line"].as_u64().unwrap_or(0)).ok()?,
        units: u32::try_from(start["character"].as_u64().unwrap_or(0)).ok()?,
        item: item.cloned(),
    })
}

/// The files of the places of the symbols, for the chars of their columns.
pub(super) fn files(raws: &[Raw]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = raws.iter().map(|r| r.path.clone()).collect();
    out.sort();
    out.dedup();
    out
}

/// The symbols with the chars of their columns; a place whose line zendo does not have keeps the
/// column of the server.
pub(super) fn symbols(raws: Vec<Raw>, encoding: Encoding, lines: &Lines) -> Vec<Symbol> {
    raws.into_iter()
        .map(|r| {
            let text = lines(&r.path, r.line);
            let column = text.as_deref().map_or(r.units as usize, |t| from_server(t, r.units, encoding));
            let place = Place { path: r.path, line: r.line, column, text: text.unwrap_or_default() };
            Symbol { kind: letter(r.kind), name: r.name, container: r.container, place, item: r.item.as_ref().map(CallItem::of) }
        })
        .collect()
}

/// The params of `workspace/symbol` for `query`: all the kinds of symbols, in the project, or with
/// its dependencies where `deps` (NAV-37). `searchScope` and `searchKind` are the extension of
/// rust-analyzer (`workspaceSymbolScopeKindFiltering`); a server without it reads the query alone.
pub fn symbol_params(query: &str, deps: bool) -> Value {
    let scope = if deps { "workspaceAndDependencies" } else { "workspace" };
    json!({"query": query, "searchScope": scope, "searchKind": "allSymbols"})
}

#[cfg(test)]
#[path = "symbols_tests.rs"]
mod tests;
