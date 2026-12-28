//! The rows of a hover: its code in the colors of the language of the file, its documentation as
//! a note in read mode.
use super::{fenced, lay};
use crate::core::shared::ink;
use crate::core::shared::theme::THEMES;
use crate::text::markdown::FILE_FENCE;
use std::collections::HashSet;

// NAV-11: a fence that names no language gets the language of the file; each fence gets the
// colors of a whole file; the documentation stays as it is.
#[test]
fn a_fence_with_no_language_takes_the_language_of_the_file() {
    let text = "```\npub struct Store\n```\n\nThe store.\n\n````python\nx = 1\n````";
    let file = FILE_FENCE;
    assert_eq!(
        fenced(text, "rs"),
        format!(
            "```rs {file}\npub struct Store\n```\n\nThe store.\n\n````python {file}\nx = 1\n````"
        )
    );
}

// NAV-11, NAV-17: the signature shows in the colors of the language with no row of its fence, and
// the documentation as a note in read mode: its marks of markdown do not show.
#[test]
fn the_signature_has_the_colors_of_its_language_and_the_documentation_is_rendered() {
    let (rows, width) = lay(
        "```\npub struct Store\n```\n\nThe **store** of the notes.",
        "rs",
        40,
    )
    .expect("a hover");
    let text: Vec<&str> = rows.iter().map(|r| r.text.trim_end()).collect();
    assert_eq!(text, ["  pub struct Store", "", "The store of the notes."]);
    assert_eq!(
        width,
        "The store of the notes.".len(),
        "as wide as its widest row"
    );
    let sig = ink::lines(&rows[..1], &THEMES[0]).remove(0);
    let colors: HashSet<_> = sig
        .spans
        .iter()
        .filter(|s| !s.content.trim().is_empty())
        .map(|s| s.style.fg)
        .collect();
    assert!(
        colors.len() > 1,
        "the keywords and the name have their own colors: {sig:?}"
    );
}

// NAV-13, NAV-15: a long row wraps at the most width; an empty text lays no hover.
#[test]
fn a_hover_is_at_most_as_wide_as_it_may_be_and_an_empty_one_lays_nothing() {
    let (rows, width) = lay("a long line of the documentation of a name", "rs", 12).unwrap();
    assert!(width <= 12 && rows.len() > 1, "{width} {rows:?}");
    assert_eq!(lay(" \n", "rs", 40).map(|(r, _)| r.len()), None);
}

// NAV-17: a hover of plain text, which the client fences as `text`, shows as it is: no colors of
// the language of the file.
#[test]
fn plain_text_has_no_colors_of_the_language() {
    let (rows, _) = lay("```text\nfn main is the start\n```", "rs", 40).unwrap();
    assert!(
        rows.iter().any(|r| r.text.contains("fn main is the start")),
        "{rows:?}"
    );
    assert!(
        rows.iter().all(|r| r.kinds.is_empty()),
        "no keyword of rust: {rows:?}"
    );
}

// NAV-11, NAV-17, NOTE-54: a fence of three backticks in a block of four is code: its row shows, and
// only the rows of the fences of the block hide; a fence of tildes takes the language of the file.
#[test]
fn an_inner_fence_of_a_hover_is_code() {
    let file = FILE_FENCE;
    assert_eq!(
        fenced("````\n```\nlet a = 1;\n````\n~~~\nb\n~~~", "rs"),
        format!("````rs {file}\n```\nlet a = 1;\n````\n~~~rs {file}\nb\n~~~")
    );
    let (rows, _) = lay("````\n```\nlet a = 1;\n````", "rs", 40).expect("a hover");
    let text: Vec<&str> = rows.iter().map(|r| r.text.trim()).collect();
    assert_eq!(text, ["```", "let a = 1;"]);
}
