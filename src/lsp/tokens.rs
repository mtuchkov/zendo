//! The semantic tokens of a file, from the answer of `textDocument/semanticTokens/full` and the
//! legend of the server (ADR 0037): the places of the comments of documentation come from the
//! tokens `comment` with the modifier `documentation`, so zendo keeps no table of comment forms
//! (FILES-111, FILES-112).

use super::position::{Encoding, from_server};
use serde_json::Value;
use std::ops::RangeInclusive;

/// The names of the types and of the modifiers of the tokens of a server, by their numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Legend {
    pub types: Vec<String>,
    pub modifiers: Vec<String>,
}

impl Legend {
    /// The legend of the capabilities of a server; an empty one when it has none.
    pub fn of(capabilities: &Value) -> Legend {
        let legend = &capabilities["semanticTokensProvider"]["legend"];
        let names = |key: &str| legend[key].as_array().map(|l| l.iter().map(|n| n.as_str().unwrap_or_default().to_string()).collect()).unwrap_or_default();
        Legend { types: names("tokenTypes"), modifiers: names("tokenModifiers") }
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

/// The tokens of the data of a server, five numbers for each: the lines and the starts relative
/// to the token before, the length, the type and the bits of the modifiers. `line` gives the text
/// of a line of the file, for the chars; a line with no text keeps the units of the server. A
/// token of a type out of the legend is skipped.
pub fn decode(data: &[u32], legend: &Legend, encoding: Encoding, line: &dyn Fn(usize) -> Option<String>) -> Vec<Token> {
    let mut at = (0usize, 0u32);
    let mut text: (usize, Option<String>) = (usize::MAX, None);
    let mut out = Vec::new();
    for t in data.chunks_exact(5) {
        let (delta_line, delta_start, length, kind, bits) = (t[0] as usize, t[1], t[2], t[3] as usize, t[4]);
        at = if delta_line == 0 { (at.0, at.1.saturating_add(delta_start)) } else { (at.0.saturating_add(delta_line), delta_start) };
        let Some(kind) = legend.types.get(kind) else { continue };
        if text.0 != at.0 {
            text = (at.0, line(at.0));
        }
        let chars = |units: u32| text.1.as_deref().map_or(units as usize, |t| from_server(t, units, encoding));
        let (start, end) = (chars(at.1), chars(at.1.saturating_add(length)));
        let modifiers = legend.modifiers.iter().enumerate().filter(|(k, _)| *k < 32 && bits & (1 << k) != 0).map(|(_, m)| m.clone()).collect();
        out.push(Token { line: at.0, start, length: end - start, kind: kind.clone(), modifiers });
    }
    out
}

/// The lines of the comments of documentation: each run of lines that hold a token `comment` with
/// the modifier `documentation`, as a range from its first line to its last.
pub fn doc_comments(tokens: &[Token]) -> Vec<RangeInclusive<usize>> {
    let doc = |t: &&Token| t.kind == "comment" && t.modifiers.iter().any(|m| m == "documentation");
    let mut out: Vec<RangeInclusive<usize>> = Vec::new();
    for line in tokens.iter().filter(doc).map(|t| t.line) {
        match out.last_mut() {
            Some(run) if line <= run.end() + 1 => *run = *run.start()..=line.max(*run.end()),
            _ => out.push(line..=line),
        }
    }
    out
}

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tests;
