//! The doc tests of base and of the core (CORE-1, ADR 0049): rustdoc builds and runs each one as a
//! crate of its own, which the forbid of the lints of clippy in `lib.rs` does not cover and which
//! clippy does not lint. `doctest = false` keeps them out of `cargo test`, not out of
//! `cargo test --doc`. So the doc of either crate holds no form that can hold a doc test, by a rule
//! stricter than rustdoc's: no doc attribute, no block doc comment, no fence that is not `text`,
//! also in a list item, no fence in a block quote, no fence left open, and no line of a doc comment
//! indented four columns or more past the least indented line of its doc block or past the mark of
//! its block quote or list item. As rustdoc, a doc block joins the doc lines of an item across its
//! attributes, plain comments and blank lines, but not from `//!` to `///`. And no rule of a macro
//! writes an attribute that its call does not hold (`doc_macros`), and each `#` starts an attribute
//! at once (`hashes`). The check reads the unit tests too.

use super::code_only::{self, Kind};
use super::{doc_macros, hashes, outside_src};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// The lines, from 1, of the forms of `text` that can hold a doc test, each with its form.
pub(super) fn doc_test_forms(text: &str) -> Vec<(usize, &'static str)> {
    let line_of = |at: usize| text[..at].matches('\n').count() + 1;
    let spans = code_only::spans(text);
    let blocks = spans.iter().filter(|span| span.kind == Kind::BlockComment);
    let block_docs = blocks
        .filter(|span| block_doc(&text[span.start..span.end]))
        .map(|span| (line_of(span.start), "a block doc comment"));
    let docs: Vec<Doc> = spans
        .iter()
        .filter(|span| span.kind == Kind::LineComment)
        .filter_map(|span| {
            let (inner, doc) = line_doc(&text[span.start..span.end])?;
            Some((line_of(span.start), inner, doc))
        })
        .collect();
    let code = code_only::code_only(text);
    let mut found: Vec<(usize, &'static str)> = doc_attributes(&code)
        .into_iter()
        .map(|line| (line, "a doc attribute"))
        .chain(block_docs)
        .chain(doc_blocks(&docs, &code_lines(&code)).flat_map(|block| in_block(&block)))
        .chain(doc_macros::written_attributes(text))
        .chain(hashes::loose_hashes(text))
        .collect();
    found.sort();
    found
}

/// Whether the block comment `comment` is a doc comment: `/**` but not `/***` or `/**/`, or `/*!`.
fn block_doc(comment: &str) -> bool {
    comment.starts_with("/*!")
        || (comment.starts_with("/**") && !comment.starts_with("/***") && comment != "/**/")
}

/// A doc line: its line, from 1, whether it is an inner doc (`//!`), and its text after the mark.
type Doc<'a> = (usize, bool, &'a str);

/// Whether the line comment `comment` is an inner doc comment, and its text after its mark, when
/// it is a doc comment: `///` but not `////`, or `//!`.
fn line_doc(comment: &str) -> Option<(bool, &str)> {
    let outer = || {
        comment
            .strip_prefix("///")
            .filter(|rest| !rest.starts_with('/'))
    };
    let inner = comment.strip_prefix("//!");
    inner
        .map(|doc| (true, doc))
        .or_else(|| Some((false, outer()?)))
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

/// Whether the attribute `attribute` holds the word `doc`; a metavariable `$doc` is no doc
/// attribute here: `doc_macros` judges each metavariable in an attribute.
fn names_doc(attribute: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    attribute
        .match_indices("doc")
        .any(|(at, _)| !attribute[..at].ends_with(word) && !attribute[at + 3..].starts_with(word))
}

/// The doc blocks of the doc lines `docs`: each run of doc lines of one kind, `//!` or `///`, with
/// no line of `code` between them, as rustdoc joins the doc of an item across its attributes; the
/// inner doc of a module and the outer doc of its first item are two docs.
fn doc_blocks<'a>(
    docs: &[Doc<'a>],
    code: &HashSet<usize>,
) -> impl Iterator<Item = Vec<(usize, &'a str)>> {
    let mut blocks: Vec<(bool, Vec<(usize, &str)>)> = Vec::new();
    let joined = |last: usize, line: usize| (last + 1..line).all(|gap| !code.contains(&gap));
    for &(line, inner, text) in docs {
        match blocks.last_mut() {
            Some((kind, block))
                if *kind == inner && block.last().is_some_and(|&(last, _)| joined(last, line)) =>
            {
                block.push((line, text));
            }
            _ => blocks.push((inner, vec![(line, text)])),
        }
    }
    blocks.into_iter().map(|(_, block)| block)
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

/// Where a doc line stands: in the block itself, in a block quote, or in a list item whose text
/// starts at the column it holds.
#[derive(Clone, Copy, PartialEq)]
enum Within {
    Block,
    Quote,
    List(usize),
}

/// The doc text `text` past the marks of its block quotes (`>`) and list items (`-`, `*`, `+`,
/// `1.`, `1)`), each with one space after it, and where its text stands.
fn unmarked(text: &str) -> (&str, Within) {
    let (mut rest, mut within) = (text, Within::Block);
    loop {
        let trimmed = rest.trim_start();
        if let Some(after) = trimmed.strip_prefix('>') {
            (rest, within) = (after.strip_prefix(' ').unwrap_or(after), Within::Quote);
        } else if let Some(after) = list_marker(trimmed) {
            rest = &after[1..];
            if within != Within::Quote {
                within = Within::List(text.len() - rest.len());
            }
        } else {
            return (rest, within);
        }
    }
}

/// The text after the mark of a list item at the start of `text`, with the space or tab that
/// follows the mark.
fn list_marker(text: &str) -> Option<&str> {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let after = match digits {
        0 => text.strip_prefix(['-', '*', '+'])?,
        1..=9 => text[digits..].strip_prefix(['.', ')'])?,
        _ => return None,
    };
    after.starts_with([' ', '\t']).then_some(after)
}

/// Where a fence on the doc text `text` stands, with `item`, the column of the text of the last
/// list item of the block: a line with no mark indented to that column is a continuation line of
/// the item, so a fence on it stands in the item, also after a lazy line.
fn continued(within: Within, text: &str, item: &mut Option<usize>) -> Within {
    match within {
        Within::List(column) => {
            *item = Some(column);
            within
        }
        Within::Block => item
            .filter(|&column| indent(text) >= column)
            .map_or(Within::Block, Within::List),
        Within::Quote => within,
    }
}

/// Whether the doc text `text` holds text indented four columns or more past `least`.
fn indented(text: &str, least: usize) -> bool {
    !text.trim().is_empty() && indent(text) >= least + 4
}

/// A fence that is open in a doc block: its mark, its length, the line where it opened, and
/// where it stands.
#[derive(Clone, Copy)]
struct Open {
    mark: char,
    len: usize,
    line: usize,
    within: Within,
}

impl Open {
    /// Whether the doc text `text` stays in the block quote or the list item of the fence: in a
    /// quote each line starts with `>`, in a list item each line that holds text is indented to
    /// the text of the item.
    fn keeps(self, text: &str) -> bool {
        match self.within {
            Within::Block => true,
            Within::Quote => text.trim_start().starts_with('>'),
            Within::List(column) => text.trim().is_empty() || indent(text) >= column,
        }
    }

    /// Whether `fence`, the fence of a line, closes the fence: the same mark, as long or longer,
    /// and no info string.
    fn closed_by(self, fence: Option<(char, usize, &str)>) -> bool {
        fence.is_some_and(|(mark, len, info)| {
            mark == self.mark && len >= self.len && info.is_empty()
        })
    }
}

/// The forms of a doc block that can hold a doc test: a fence that is not tagged `text`, also in
/// a block quote or a list item, or on a continuation line of a list item; a fence in a block
/// quote, where a list in the quote or a quote in a list hides the line that ends it; a fence
/// that is still open at the end of the block; a line that leaves the block quote or the list item
/// of its fence, and so closes it, as for rustdoc; and a line outside a fence indented four
/// columns or more past the least indented line of the block, or past the mark of its block quote
/// or list item. A fence indented so is no fence but text of an indented code block.
fn in_block(block: &[(usize, &str)]) -> Vec<(usize, &'static str)> {
    let filled = block.iter().filter(|(_, text)| !text.trim().is_empty());
    let least = filled.map(|(_, text)| indent(text)).min().unwrap_or(0);
    let (mut open, mut item): (Option<Open>, Option<usize>) = (None, None);
    let mut found = Vec::new();
    for &(line, text) in block {
        let (content, within) = unmarked(text);
        let code = indented(text, least) || (within != Within::Block && indented(content, 0));
        let fence = fence(content).filter(|_| !code);
        if open.is_some_and(|fenced| !fenced.keeps(text)) {
            found.push((
                line,
                "a line that leaves the list item or block quote of its fence",
            ));
            open = None;
        }
        match open {
            Some(fenced) if fenced.closed_by(fence) => open = None,
            Some(_) => {}
            None => match fence {
                Some((mark, len, info)) => {
                    open = Some(Open {
                        mark,
                        len,
                        line,
                        within: continued(within, text, &mut item),
                    });
                    if info != "text" {
                        found.push((line, "a fence that is not `text`"));
                    }
                    if within == Within::Quote {
                        found.push((line, "a fence in a block quote"));
                    }
                }
                None if code => {
                    found.push((line, "a doc line indented four columns past its block"))
                }
                None => _ = continued(within, text, &mut item),
            },
        }
    }
    found.extend(open.map(|fenced| (fenced.line, "an open fence")));
    found
}

// CORE-1, ADR 0049 (The standard library): the doc of base and of the core holds no form that can
// hold a doc test, which the forbid of their `lib.rs` would not cover. The check reads each Rust
// file of `src`, the unit tests too: a `_tests.rs` file that a module names with no `cfg(test)`
// (the plant G2 of the critic of R1) is code of the lib, and its doc tests run.
#[test]
fn base_and_the_core_have_no_doc_test() {
    let mut files = Vec::new();
    for dir in ["crates/zendo-base/src", "crates/zendo-core/src"] {
        outside_src::files(Path::new(dir), &mut files);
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
        "the doc of base or the core holds a form that can hold a doc test: the forbid of the lints of clippy in lib.rs does not cover doc tests, and clippy does not lint them; write the doc with `///` or `//!`, tag each fence `text`, close it and keep it out of a block quote, indent no line four columns past the others, start each attribute with `#[` or `#![`, and let a macro write only the attributes of its call, bound as `#[$x:meta]` (CORE-1, ADR 0049): {found:#?}"
    );
}

/// The lines of the forms that `doc_test_forms` finds in `text`.
fn lines(text: &str) -> Vec<usize> {
    doc_test_forms(text)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

// CORE-1 (form a): each doc attribute is found, also through `include_str!` or `cfg_attr`, over
// lines (the plant C of the critic of round 5), and with a space after its `#` (the plant D of the
// critic of R1); `doc` in a string, a comment, a name or the metavariable of a macro that passes
// attributes on is not.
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
# [doc = \"x\"]
# ! [doc = \"y\"]
";
    assert_eq!(lines(text), [1, 2, 4, 5, 15, 16]);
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
// a line indented past the doc before them is found; a line of code ends the block, and so does a
// change from `//!` to `///` (the plant A of the critic of R1): the doc of the module and the doc
// of its first item are two docs, so the fence of the item opens a fence of its own.
#[test]
fn a_doc_block_joins_across_the_attributes_of_its_item() {
    let text = "\
//! ```text
//! x

/// ```
/// assert!(true); // A the doc of the item after the open text fence of the module
pub fn a() {}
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
    assert_eq!(lines(text), [1, 4, 4, 10, 19]);
}

// CORE-1 (form c, the plants M and N2 of the critic of round 6 of C6, and B of the critic of R1):
// a fence after the mark of a list item, or on a continuation line of a list item, is a fence of
// the item: one that is not `text` is found, and so is a fence still open at the end of its block
// and a line that leaves the item of its fence; a closed `text` fence in an item is not. Each fence
// in a block quote is found, by a rule stricter than rustdoc's: a list in a quote or a quote in a
// list (Q1, Q2) hides the line that ends the fence.
#[test]
fn a_fence_in_a_block_quote_or_a_list_item_is_found() {
    let text = "\
/// > ```
/// > assert!(true); // M a fence in a block quote
/// > ```
pub fn m() {}
/// - ```
///   assert!(true); // N2 an open fence in a list item
pub fn n() {}
/// 1. ```text
///    x
///    ```
/// > ```text
/// > x
/// > ```
pub fn t() {}
/// - ```text
/// x
/// ```
/// assert!(true); // the fence of the item ends at `x`, and the next one is open
pub fn u() {}
/// > ```text
///
/// > ```
pub fn v() {}
/// Text
/// ```text
pub fn w() {}
/// - item
///   ```text
/// ```
/// assert!(true); // B a fence on a continuation line of a list item, left by the next line
pub fn b() {}
/// - item
///
///   ```text
///   x
///   ```
pub fn c() {}
/// > - item
/// >   ```text
/// > ```
/// > assert!(true); // Q1 a list in a block quote
pub fn q1() {}
/// - > ```text
///   > x
/// > ```
/// > assert!(true); // Q2 a block quote in a list
pub fn q2() {}
";
    assert_eq!(
        lines(text),
        [
            1, 1, 5, 5, 11, 16, 17, 17, 20, 21, 22, 22, 22, 25, 29, 29, 29, 39, 43
        ]
    );
}

// CORE-1 (form d): a fence indented four columns past its block is the text of an indented code
// block, and a line indented four columns past the mark of its block quote or list item is an
// indented code block too: each is found.
#[test]
fn an_indented_fence_or_an_indented_line_in_a_quote_or_an_item_is_found() {
    let text = "\
/// Text
///
///     ```text
///     assert!(true); // an indented code block that holds a fence
///     ```
pub fn a() {}
/// >     assert!(true); // indented code in a block quote
pub fn b() {}
/// -     assert!(true); // indented code in a list item
pub fn c() {}
";
    assert_eq!(lines(text), [3, 4, 5, 7, 9]);
}
