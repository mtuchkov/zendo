//! The values of the answers of a language server as zendo types (ADR 0037): a place, a symbol,
//! an occurrence, an item of the call hierarchy, the progress and a token. The JSON that makes
//! them is in `lsp` (`lsp::answers`, `lsp::symbols`, `lsp::progress`, `lsp::tokens`).

use std::path::PathBuf;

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

/// An item of the call hierarchy of a server, kept whole as its JSON text: the next level of the
/// calls asks the server with it (NAV-33). The core does not read it; `lsp::symbols` makes it
/// (`call_item`) and reads it (`call_item_json`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallItem(String);

impl CallItem {
    /// An item that keeps the JSON `text` of the item of the server.
    pub fn new(text: String) -> CallItem {
        CallItem(text)
    }

    /// The JSON text of the item, as the server gave it.
    pub fn json_text(&self) -> &str {
        &self.0
    }

    /// An item of the function `name` alone, for the tests of the core.
    #[cfg(test)]
    pub fn for_test(name: &str) -> CallItem {
        CallItem(serde_json::json!({"name": name}).to_string())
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

/// The state of the works of a server: how many are open, and the title and the percentage of the
/// work that changed last. While a work is open, the server reads the code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub open: usize,
    pub title: Option<String>,
    pub percent: Option<u32>,
}

impl Progress {
    /// True while a work is open: the server reads the code (NAV-4).
    pub fn reading(&self) -> bool {
        self.open > 0
    }
}

/// A token: its line from 0, its start and its length in chars of the line, its type and its
/// modifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub line: usize,
    pub start: usize,
    pub length: usize,
    pub kind: String,
    pub modifiers: Vec<String>,
}
