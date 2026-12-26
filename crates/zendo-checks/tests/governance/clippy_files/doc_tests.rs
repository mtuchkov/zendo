//! The doc tests of base and of the core (CORE-1, ADR 0049): rustdoc builds and runs each one as a
//! crate of its own, which the forbid of the lints of clippy in `lib.rs` does not cover and which
//! clippy does not lint. `doctest = false` keeps them out of `cargo test`, not out of
//! `cargo test --doc`. So the doc of either crate holds no form that can hold a doc test, by a rule
//! stricter than rustdoc's: no doc attribute, no block doc comment, no fence that is not `text`,
//! and no line of a doc comment indented four columns or more past the least indented line of its
//! doc block. As rustdoc, a doc block joins the doc lines of an item across its attributes, plain
//! comments and blank lines.

use super::code_only::{self, Kind};
use crate::core_source;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// The lines, from 1, of the forms of `text` that can hold a doc test, each with its form.
fn doc_test_forms(text: &str) -> Vec<(usize, &'static str)> {
    let line_of = |at: usize| text[..at].matches('\n').count() + 1;
    let spans = code_only::spans(text);
    let blocks = spans.iter().filter(|span| span.kind == Kind::BlockComment);
    let block_docs = blocks
        .filter(|span| block_doc(&text[span.start..span.end]))
        .map(|span| (line_of(span.start), "a block doc comment"));
    let docs: Vec<(usize, &str)> = spans
        .iter()
        .filter(|span| span.kind == Kind::LineComment)
        .filter_map(|span| Some((line_of(span.start), line_doc(&text[span.start..span.end])?)))
        .collect();
    let code = code_only::code_only(text);
    let mut found: Vec<(usize, &'static str)> = doc_attributes(&code)
        .into_iter()
        .map(|line| (line, "a doc attribute"))
        .chain(block_docs)
        .chain(doc_blocks(&docs, &code_lines(&code)).flat_map(|block| in_block(&block)))
        .collect();
    found.sort();
    found
}

/// Whether the block comment `comment` is a doc comment: `/**` but not `/***` or `/**/`, or `/*!`.
fn block_doc(comment: &str) -> bool {
    comment.starts_with("/*!")
        || (comment.starts_with("/**") && !comment.starts_with("/***") && comment != "/**/")
}

/// The text of the line comment `comment` after its mark when it is a doc comment: `///` but not
/// `////`, or `//!`.
fn line_doc(comment: &str) -> Option<&str> {
    comment.strip_prefix("//!").or_else(|| {
        comment
            .strip_prefix("///")
            .filter(|rest| !rest.starts_with('/'))
    })
}

/// The lines, from 1, where an attribute of the code `code` (no comment, no literal) names `doc`:
/// `#[doc …]`, `#![doc …]`, `#[cfg_attr(…, doc …)]`, also over lines.
fn doc_attributes(code: &str) -> Vec<usize> {
    let attributes = attributes(code).map(|at| (at, attribute(&code[at..])));
    let mut lines: Vec<usize> = attributes
        .filter(|(_, attribute)| names_doc(attribute))
        .map(|(at, _)| code[..at].matches('\n').count() + 1)
        .collect();
    lines.sort();
    lines
}

/// The places of the attributes of the code `code`, `#[…]` and `#![…]`, in their order.
fn attributes(code: &str) -> impl Iterator<Item = usize> {
    let rest = |at: usize| &code[at + 1..];
    code.match_indices('#')
        .map(|(at, _)| at)
        .filter(move |&at| rest(at).starts_with('[') || rest(at).starts_with("!["))
}

/// The lines, from 1, of the code `code` (no comment, no literal) that hold code other than an
/// attribute: rustdoc joins the doc lines of an item across the others, its attributes, its plain
/// comments and blank lines.
fn code_lines(code: &str) -> HashSet<usize> {
    let mut spans = attributes(code)
        .map(|at| (at, at + attribute(&code[at..]).len()))
        .peekable();
    let (mut line, mut attribute_end) = (1, 0);
    let mut lines = HashSet::new();
    for (at, c) in code.char_indices() {
        while let Some((_, end)) = spans.next_if(|&(start, _)| start <= at) {
            attribute_end = attribute_end.max(end);
        }
        if c == '\n' {
            line += 1;
        } else if at >= attribute_end && !c.is_whitespace() {
            lines.insert(line);
        }
    }
    lines
}

/// The attribute at the start of `rest`, up to its closing bracket.
fn attribute(rest: &str) -> &str {
    let mut depth = 0i32;
    let end = rest.char_indices().find(|&(_, c)| {
        depth += i32::from(c == '[') - i32::from(c == ']');
        c == ']' && depth == 0
    });
    end.map_or(rest, |(at, _)| &rest[..=at])
}

/// Whether the attribute `attribute` holds the word `doc`; a metavariable `$doc` of a macro that
/// passes the attributes of its call on is no doc attribute: the call holds them, as `///` lines
/// or as `#[doc …]`, and the check reads them there.
fn names_doc(attribute: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    attribute
        .match_indices("doc")
        .any(|(at, _)| !attribute[..at].ends_with(word) && !attribute[at + 3..].starts_with(word))
}

/// The doc blocks of the doc lines `docs`: each run of doc lines with no line of `code` between
/// them, as rustdoc joins the doc of an item across its attributes.
fn doc_blocks<'a>(
    docs: &[(usize, &'a str)],
    code: &HashSet<usize>,
) -> impl Iterator<Item = Vec<(usize, &'a str)>> {
    let mut blocks: Vec<Vec<(usize, &str)>> = Vec::new();
    let joined = |last: usize, line: usize| (last + 1..line).all(|gap| !code.contains(&gap));
    for &(line, text) in docs {
        match blocks.last_mut() {
            Some(block) if block.last().is_some_and(|&(last, _)| joined(last, line)) => {
                block.push((line, text));
            }
            _ => blocks.push(vec![(line, text)]),
        }
    }
    blocks.into_iter()
}

/// The columns of the indent of `text`, a tab as four.
fn indent(text: &str) -> usize {
    let lead = text.chars().take_while(|c| c.is_whitespace());
    lead.map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// The fence that the doc text `text` holds: its mark (`` ` `` or `~`), its length (three or more)
/// and the info string after it.
fn fence(text: &str) -> Option<(char, usize, &str)> {
    let text = text.trim_start();
    let mark = text.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = text.chars().take_while(|c| *c == mark).count();
    (len >= 3).then(|| (mark, len, text[len..].trim()))
}

/// The forms of a doc block that can hold a doc test: a fence that is not tagged `text`, and a
/// line outside a fence indented four columns or more past the least indented line of the block.
fn in_block(block: &[(usize, &str)]) -> Vec<(usize, &'static str)> {
    let filled = block.iter().filter(|(_, text)| !text.trim().is_empty());
    let least = filled.map(|(_, text)| indent(text)).min().unwrap_or(0);
    let mut open: Option<(char, usize)> = None;
    let mut found = Vec::new();
    for &(line, text) in block {
        match (open, fence(text)) {
            (Some((mark, len)), Some((m, l, ""))) if m == mark && l >= len => open = None,
            (Some(_), _) => {}
            (None, Some((mark, len, info))) => {
                open = Some((mark, len));
                if info != "text" {
                    found.push((line, "a fence that is not `text`"));
                }
            }
            (None, None) if !text.trim().is_empty() && indent(text) >= least + 4 => {
                found.push((line, "a doc line indented four columns past its block"));
            }
            (None, None) => {}
        }
    }
    found
}

// CORE-1, ADR 0049 (The standard library): the doc of base and of the core holds no form that can
// hold a doc test, which the forbid of their `lib.rs` would not cover.
#[test]
fn base_and_the_core_have_no_doc_test() {
    let mut files = Vec::new();
    for dir in ["crates/zendo-base/src", "crates/zendo-core/src"] {
        core_source::sources(Path::new(dir), &mut files);
    }
    let found: Vec<String> = files
        .iter()
        .flat_map(|file| {
            let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
            doc_test_forms(&text)
                .into_iter()
                .map(move |(line, form)| format!("{}:{line}: {form}", file.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the doc of base or the core holds a form that can hold a doc test: the forbid of the lints of clippy in lib.rs does not cover doc tests, and clippy does not lint them; write the doc with `///` or `//!`, tag each fence `text`, and indent no line four columns past the others (CORE-1, ADR 0049): {found:#?}"
    );
}

/// The lines of the forms that `doc_test_forms` finds in `text`.
fn lines(text: &str) -> Vec<usize> {
    doc_test_forms(text)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

// CORE-1 (form a): each doc attribute is found, also through `include_str!` or `cfg_attr` and over
// lines (the plant C of the critic of round 5); `doc` in a string, a comment, a name or the
// metavariable of a macro that passes attributes on is not.
#[test]
fn a_doc_attribute_is_found() {
    let text = "\
#![doc = include_str!(\"inc.md\")]
#[doc = \"```\\nassert!(true); // C doc attribute\\n```\"]
pub fn c() {}
#[cfg_attr(test, doc = \"x\")]
#[cfg_attr(
    test,
    doc = \"y\"
)]
const S: &str = \"#[doc = 1]\";
// #[doc = \"x\"]
fn doc(doc: u8) {}
#[derive(Debug)]
struct D;
macro_rules! m { ($(#[$doc:meta])* $n:ident) => { $(#[$doc])* struct $n; } }
";
    assert_eq!(lines(text), [1, 2, 4, 5]);
}

// CORE-1 (form b): a block doc comment, `/**` or `/*!`, is found (the plant D of the critic of
// round 5); a plain block comment, `/***/`, `/**/` and `/**` in a string or a line comment are not.
#[test]
fn a_block_doc_comment_is_found() {
    let text = "\
/*! Crate. */
/** Block doc.

```
assert!(true); // D block doc comment
```
*/
pub fn d() {}
/* plain */
/***/
/**/
const S: &str = \"/** x */\";
/// see `/** */`
";
    assert_eq!(lines(text), [1, 2]);
}

// CORE-1 (form c): a fence of a doc comment that is not tagged exactly `text` is found, with
// backticks or tildes; a `text` fence, its lines and its closing fence are not.
#[test]
fn a_fence_that_is_not_text_is_found() {
    let text = "\
/// ```text
/// ```rust
/// ```
/// ```
/// let _ = 1;
/// ```
//! ```toml
//! ```
/// ~~~
/// ~~~
/// ```text, should_panic
/// ```
/// ```ignore
/// ```
";
    assert_eq!(lines(text), [4, 7, 9, 11, 13]);
}

// CORE-1 (form d): a doc line indented four columns or more past the least indented line of its
// doc block is found: after a heading (the plant A of the critic of round 5), under marks with no
// space, after a closing fence, and in a lazy continuation (over-flagged); a list continuation and
// the lines inside a `text` fence are not.
#[test]
fn a_doc_line_indented_past_its_block_is_found() {
    let text = "\
/// # Examples
///     assert!(true); // A a heading then indented
pub fn a() {}
///Text with no space.
///
///    assert!(true); // B indented 4 after marks with no space
pub fn b() {}
/// ```text
///     x
/// ```
///     assert!(true); // F right after a fence
pub fn f() {}
/// Para
///     assert!(true); // I a lazy continuation
pub fn i() {}
/// - item
///   continued
///
///   more
pub fn j() {}
";
    assert_eq!(lines(text), [2, 6, 11, 14]);
}

// CORE-1 (form d, the plant L of the critic of round 6 of C6): rustdoc joins the doc lines of an
// item across its attributes, also over lines, across a plain comment and across a blank line, so
// a line indented past the doc before them is found; a line of code ends the block.
#[test]
fn a_doc_block_joins_across_the_attributes_of_its_item() {
    let text = "\
/// Text
///
#[allow(dead_code)]
///     assert!(true); // L after an attribute
pub fn l() {}
/// Text
#[cfg_attr(
    test,
    allow(dead_code)
)]
// a plain comment

///     assert!(true); // after an attribute over lines, a comment and a blank line
pub fn m() {}
/// Text
pub fn n() {}
///     Indented, the doc of the next item alone.
pub fn o() {}
";
    assert_eq!(lines(text), [4, 13]);
}
