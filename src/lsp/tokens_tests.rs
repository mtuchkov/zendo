//! The semantic tokens of a server, decoded with its legend, and the lines of the comments of
//! documentation (part of FILES-101, FILES-102: the server says where they are).

use super::*;
use serde_json::json;

fn legend() -> Legend {
    Legend::of(&json!({"semanticTokensProvider": {"legend": {
        "tokenTypes": ["keyword", "comment", "struct"],
        "tokenModifiers": ["declaration", "documentation"],
    }, "full": true}}))
}

const TEXT: [&str; 4] = ["/// é doc", "/// more", "// plain", "pub struct Store;"];

fn line(k: usize) -> Option<String> {
    TEXT.get(k).map(|s| s.to_string())
}

fn token(line: usize, start: usize, length: usize, kind: &str, modifiers: &[&str]) -> Token {
    Token { line, start, length, kind: kind.into(), modifiers: modifiers.iter().map(|m| m.to_string()).collect() }
}

/// The tokens of `TEXT` in UTF-8 bytes: two doc comments, a plain comment, a keyword, a struct
/// that is declared.
const DATA: [u32; 25] = [0, 0, 10, 1, 2, 1, 0, 8, 1, 2, 1, 0, 8, 1, 0, 1, 0, 3, 0, 0, 0, 11, 5, 2, 1];

#[test]
fn the_legend_comes_from_the_capabilities() {
    let l = legend();
    assert_eq!((l.types.len(), l.modifiers), (3, vec!["declaration".to_string(), "documentation".to_string()]));
    assert_eq!(Legend::of(&json!({})), Legend::default());
}

#[test]
fn tokens_decode_with_the_legend_in_chars() {
    let tokens = decode(&DATA, &legend(), Encoding::Utf8, &line);
    let want = [
        token(0, 0, 9, "comment", &["documentation"]),
        token(1, 0, 8, "comment", &["documentation"]),
        token(2, 0, 8, "comment", &[]),
        token(3, 0, 3, "keyword", &[]),
        token(3, 11, 5, "struct", &["declaration"]),
    ];
    assert_eq!(tokens, want, "10 bytes of the first line are 9 chars");
}

#[test]
fn a_token_with_a_type_out_of_the_legend_is_skipped() {
    let tokens = decode(&[0, 0, 2, 9, 0, 0, 4, 2, 0, 0], &legend(), Encoding::Utf16, &line);
    assert_eq!(tokens, [token(0, 4, 2, "keyword", &[])], "the start of the next token counts from the skipped one");
    assert_eq!(decode(&[0, 0, 2], &legend(), Encoding::Utf16, &line), [], "an incomplete token is no token");
}

#[test]
fn the_documentation_comments_are_ranges_of_lines() {
    let tokens = decode(&DATA, &legend(), Encoding::Utf8, &line);
    assert_eq!(doc_comments(&tokens), [0..=1]);
    let apart = [token(2, 0, 3, "comment", &["documentation"]), token(5, 4, 3, "comment", &["documentation"]), token(5, 9, 3, "comment", &["documentation"]), token(6, 0, 3, "comment", &["documentation"])];
    assert_eq!(doc_comments(&apart), [2..=2, 5..=6]);
}

#[test]
fn numbers_out_of_range_give_no_panic() {
    let tokens = decode(&[0, u32::MAX, u32::MAX, 0, 0, 0, 5, 1, 0, 0], &legend(), Encoding::Utf8, &line);
    assert_eq!(tokens, [token(0, 9, 0, "keyword", &[]), token(0, 9, 0, "keyword", &[])], "a start beyond the line is its end");
}

#[test]
fn a_token_of_a_line_with_no_text_keeps_the_units_of_the_server() {
    let tokens = decode(&[2, 4, 3, 0, 0], &legend(), Encoding::Utf8, &|_| None);
    assert_eq!(tokens, [token(2, 4, 3, "keyword", &[])]);
}
