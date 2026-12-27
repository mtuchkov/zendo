//! The `#` of base and of the core (CORE-1, ADR 0049): the check of the doc tests reads each
//! attribute as the text `#[` or `#![`, so each `#` starts an attribute at once. A `#` with a space
//! or a comment before its bracket (`# [doc …]`, which `#[rustfmt::skip]` keeps from rustfmt) is an
//! attribute that the text does not show, and a `#` that starts no attribute (`m!(# "…")`, `# $g`
//! in a rule of a macro) can become the `#` of an attribute that a macro writes.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// The lines, from 1, of the forms of `text` by which a `#` does not start an attribute at once:
/// a space or a comment before its bracket, or no bracket after it; line 1 when `text` is no Rust
/// tokens.
pub(super) fn loose_hashes(text: &str) -> Vec<(usize, &'static str)> {
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return vec![(1, "a text that is no Rust tokens")];
    };
    let mut found = Vec::new();
    in_tokens(tokens, &mut found);
    found
}

/// Each `#` of `tokens` that does not start an attribute at once, also in a group.
fn in_tokens(tokens: TokenStream, found: &mut Vec<(usize, &'static str)>) {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        match tree {
            TokenTree::Punct(hash) if hash.as_char() == '#' => {
                found.extend(loose(&list[at..]).map(|form| (hash.span().start().line, form)));
            }
            TokenTree::Group(group) => in_tokens(group.stream(), found),
            _ => {}
        }
    }
}

/// The form of the `#` at the start of `list` when it does not start an attribute at once: a
/// bracket group after it, or after its `!`, with nothing between them in the text. A doc comment
/// is such an attribute whose tokens each span the whole comment.
fn loose(list: &[TokenTree]) -> Option<&'static str> {
    let bang = matches!(list.get(1), Some(TokenTree::Punct(p)) if p.as_char() == '!');
    let head = &list[..list.len().min(2 + usize::from(bang))];
    let Some(TokenTree::Group(group)) = head.last().filter(|_| head.len() >= 2) else {
        return Some("a `#` that starts no attribute");
    };
    if group.delimiter() != Delimiter::Bracket {
        return Some("a `#` that starts no attribute");
    }
    let (first, last) = (head[0].span(), group.span());
    let comment = first.start() == last.start() && first.end() == last.end();
    let at_once = head
        .windows(2)
        .all(|pair| comment || pair[0].span().end() == pair[1].span().start());
    (!at_once).then_some("an attribute with a space or a comment after its `#`")
}

/// The lines of the forms that `loose_hashes` finds in `text`.
fn lines(text: &str) -> Vec<usize> {
    let found = loose_hashes(text).into_iter();
    found.map(|(line, _)| line).collect()
}

// CORE-1 (the plants C and D of the critic of R1): a `#` with a space, a line break or a comment
// before its bracket, also as `# ! [`, is found, and so is a `#` that starts no attribute, in a
// call or in a rule of a macro; `#[`, `#![`, a raw string, a raw identifier and `#` in a string
// or a comment are not.
#[test]
fn a_hash_that_does_not_start_an_attribute_at_once_is_found() {
    let text = "\
#[rustfmt::skip]
# [doc = \"x\"] pub fn d() {}
# ! [doc = \"y\"]
#/* c */[doc = \"z\"]
#
[doc = \"w\"]
#! [doc = \"v\"]
m!(# \"```\\nx\\n```\");
macro_rules! g { ($g:tt) => { # $g pub fn g() {} } }
#![allow(dead_code)]
#[derive(Debug)]
struct S(#[allow(unused)] u8);
const R: &str = r#\"# [x]\"#;
fn r#type() {}
// # [doc = \"x\"]
macro_rules! q { ($(#[$doc:meta])* $n:ident) => { $(#[$doc])* struct $n; } }
";
    assert_eq!(lines(text), [2, 3, 4, 5, 7, 8, 9]);
}

// CORE-1: a text that is no Rust tokens is found, at its first line.
#[test]
fn a_text_that_is_no_tokens_has_its_hashes_found() {
    assert_eq!(
        loose_hashes("fn f() {}\nconst S: &str = \"open;\n"),
        [(1, "a text that is no Rust tokens")]
    );
}
