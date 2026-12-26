//! The semantic tokens of a server, decoded with its legend, and the lines of the comments of
//! documentation (part of FILES-119, FILES-120: the server says where they are).

use super::{Encoding, Legend, Token, comment_lines, decode};
use serde_json::json;
use std::iter;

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
    Token {
        line,
        start,
        length,
        kind: kind.into(),
        modifiers: modifiers.iter().map(|m| m.to_string()).collect(),
    }
}

/// The tokens of `TEXT` in UTF-8 bytes: two doc comments, a plain comment, a keyword, a struct
/// that is declared.
const DATA: [u32; 25] = [
    0, 0, 10, 1, 2, 1, 0, 8, 1, 2, 1, 0, 8, 1, 0, 1, 0, 3, 0, 0, 0, 11, 5, 2, 1,
];

#[test]
fn the_legend_comes_from_the_capabilities() {
    let l = legend();
    assert_eq!(
        (l.types.len(), l.modifiers),
        (
            3,
            vec!["declaration".to_string(), "documentation".to_string()]
        )
    );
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
    let tokens = decode(
        &[0, 0, 2, 9, 0, 0, 4, 2, 0, 0],
        &legend(),
        Encoding::Utf16,
        &line,
    );
    assert_eq!(
        tokens,
        [token(0, 4, 2, "keyword", &[])],
        "the start of the next token counts from the skipped one"
    );
    assert_eq!(
        decode(&[0, 0, 2], &legend(), Encoding::Utf16, &line),
        [],
        "an incomplete token is no token"
    );
}

// FILES-119, FILES-120: the lines of the comments of documentation are runs of lines whose token
// of documentation starts the line and reaches its end; a plain comment, a comment after code and
// code after a comment stay as they are; the code of an example in a comment is of the comment.
#[test]
fn the_documentation_comments_are_ranges_of_lines() {
    let tokens = decode(&DATA, &legend(), Encoding::Utf8, &line);
    assert_eq!(
        comment_lines(&tokens, &line),
        iter::once(0..2).collect::<Vec<_>>()
    );
    let text = [
        "/// a",
        "    /// b",
        "fn f() {}",
        "// c",
        "x(); /// d",
        "/** e */ fn g() {}",
        "/// let y = 1;",
        " * f",
        " */",
    ];
    let at = |k: usize| text.get(k).map(|s| s.to_string());
    let doc = ["documentation"];
    let tokens = [
        token(0, 0, 5, "comment", &doc),
        token(1, 4, 5, "comment", &doc),
        token(3, 0, 4, "comment", &[]),
        token(4, 5, 5, "comment", &doc),
        token(5, 0, 8, "comment", &doc),
        token(5, 9, 2, "keyword", &[]),
        token(6, 0, 3, "comment", &doc),
        token(6, 4, 3, "keyword", &["injected"]),
        token(6, 8, 1, "variable", &["injected"]),
        token(7, 0, 4, "comment", &doc),
        token(8, 0, 3, "comment", &doc),
    ];
    assert_eq!(comment_lines(&tokens, &at), [0..2, 6..9]);
    assert!(comment_lines(&[], &at).is_empty());
}

#[test]
fn numbers_out_of_range_give_no_panic() {
    let tokens = decode(
        &[0, u32::MAX, u32::MAX, 0, 0, 0, 5, 1, 0, 0],
        &legend(),
        Encoding::Utf8,
        &line,
    );
    assert_eq!(
        tokens,
        [
            token(0, 9, 0, "keyword", &[]),
            token(0, 9, 0, "keyword", &[])
        ],
        "a start beyond the line is its end"
    );
}

#[test]
fn a_token_of_a_line_with_no_text_keeps_the_units_of_the_server() {
    let tokens = decode(&[2, 4, 3, 0, 0], &legend(), Encoding::Utf8, &|_| None);
    assert_eq!(tokens, [token(2, 4, 3, "keyword", &[])]);
}
