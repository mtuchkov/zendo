//! The semantic tokens of a file, from the answer of `textDocument/semanticTokens/full` and the
//! legend of the server (ADR 0037): the places of the comments of documentation come from the
//! tokens `comment` with the modifier `documentation`, so zendo keeps no table of comment forms
//! (FILES-119, FILES-120).

use crate::core::shared::lsp::position::{Encoding, from_server};
use crate::core::shared::lsp::values::Token;
use serde_json::Value;
use std::ops::Range;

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
        let names = |key: &str| {
            legend[key]
                .as_array()
                .map(|l| {
                    l.iter()
                        .map(|n| n.as_str().unwrap_or_default().to_string())
                        .collect()
                })
                .unwrap_or_default()
        };
        Legend {
            types: names("tokenTypes"),
            modifiers: names("tokenModifiers"),
        }
    }
}

/// The tokens of the data of a server, five numbers for each: the lines and the starts relative
/// to the token before, the length, the type and the bits of the modifiers. `line` gives the text
/// of a line of the file, for the chars; a line with no text keeps the units of the server. A
/// token of a type out of the legend is skipped.
pub fn decode(
    data: &[u32],
    legend: &Legend,
    encoding: Encoding,
    line: &dyn Fn(usize) -> Option<String>,
) -> Vec<Token> {
    let mut at = (0usize, 0u32);
    let mut text: (usize, Option<String>) = (usize::MAX, None);
    let mut out = Vec::new();
    for &[delta_line, delta_start, length, kind, bits] in data.as_chunks::<5>().0 {
        let (delta_line, kind) = (delta_line as usize, kind as usize);
        at = if delta_line == 0 {
            (at.0, at.1.saturating_add(delta_start))
        } else {
            (at.0.saturating_add(delta_line), delta_start)
        };
        let Some(kind) = legend.types.get(kind) else {
            continue;
        };
        if text.0 != at.0 {
            text = (at.0, line(at.0));
        }
        let chars = |units: u32| {
            text.1
                .as_deref()
                .map_or(units as usize, |t| from_server(t, units, encoding))
        };
        let (start, end) = (chars(at.1), chars(at.1.saturating_add(length)));
        let modifiers = legend
            .modifiers
            .iter()
            .enumerate()
            .filter(|(k, _)| *k < 32 && bits & (1 << k) != 0)
            .map(|(_, m)| m.clone())
            .collect();
        out.push(Token {
            line: at.0,
            start,
            length: end - start,
            kind: kind.clone(),
            modifiers,
        });
    }
    out
}

/// The lines of the comments of documentation of a text whose line `k` is `line(k)`: the runs of
/// lines with a token `comment` with the modifier `documentation` that starts the line, after its
/// indent at most, and after which no code follows on the line: the tokens of the comment reach
/// the end of the text of the line, or each token after it is of the comment or of the code of an
/// example in it (`injected`). So a comment after code, and code after the end of a comment, stay
/// as they are (FILES-119). The tokens come in the order of their lines.
pub fn comment_lines(
    tokens: &[Token],
    line: &dyn Fn(usize) -> Option<String>,
) -> Vec<Range<usize>> {
    let doc = |t: &Token| t.kind == "comment" && t.modifiers.iter().any(|m| m == "documentation");
    let of_comment = |t: &Token| doc(t) || t.modifiers.iter().any(|m| m == "injected");
    let mut out: Vec<Range<usize>> = Vec::new();
    for on_line in tokens.chunk_by(|a, b| a.line == b.line) {
        let Some(first) = on_line.iter().position(doc) else {
            continue;
        };
        let (k, text) = (
            on_line[first].line,
            line(on_line[first].line).unwrap_or_default(),
        );
        let indent = text.chars().take_while(|c| c.is_whitespace()).count();
        let reach = on_line[first..]
            .iter()
            .filter(|t| doc(t))
            .map(|t| t.start + t.length)
            .max()
            .unwrap_or(0);
        let alone =
            reach >= text.trim_end().chars().count() || on_line[first..].iter().all(of_comment);
        if on_line[first].start > indent || !alone {
            continue;
        }
        match out.last_mut() {
            Some(run) if run.end == k => run.end = k + 1,
            _ => out.push(k..k + 1),
        }
    }
    out
}

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tests;
