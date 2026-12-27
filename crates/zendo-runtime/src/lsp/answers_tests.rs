//! The answers of a server as zendo types: places with char columns (part of NAV-2) and the
//! markdown of a hover (part of NAV-11, NAV-17).

use super::{Encoding, Place, files, hover_text, places};
use serde_json::json;
use std::path::{Path, PathBuf};

/// The lines of the files of the tests: `b.rs` has `漢` before its names.
fn lines(path: &Path, line: usize) -> Option<String> {
    (path == Path::new("/r/b.rs"))
        .then(|| ["fn main() {}", "    漢 Store"][line.min(1)].to_string())
}

fn at(path: &str, line: usize, column: usize) -> Place {
    Place {
        path: path.into(),
        line,
        column,
        text: lines(Path::new(path), line).unwrap_or_default(),
    }
}

fn range(line: u32, character: u32) -> serde_json::Value {
    json!({"start": {"line": line, "character": character}, "end": {"line": line, "character": character + 5}})
}

#[test]
fn a_location_is_a_place_with_a_char_column() {
    let one = json!({"uri": "file:///r/b.rs", "range": range(1, 8)});
    assert_eq!(
        places(&one, Encoding::Utf8, &lines),
        [at("/r/b.rs", 1, 6)],
        "8 bytes are 6 chars"
    );
    let one = json!({"uri": "file:///r/b.rs", "range": range(1, 6)});
    assert_eq!(places(&one, Encoding::Utf16, &lines), [at("/r/b.rs", 1, 6)]);
}

#[test]
fn a_location_link_is_the_place_of_its_selection() {
    let link = json!([{
        "targetUri": "file:///r/b.rs",
        "targetRange": range(0, 0),
        "targetSelectionRange": range(1, 8),
    }]);
    assert_eq!(places(&link, Encoding::Utf8, &lines), [at("/r/b.rs", 1, 6)]);
}

#[test]
fn a_list_of_locations_gives_each_place_in_order() {
    let list = json!([
        {"uri": "file:///r/c.rs", "range": range(3, 4)},
        {"uri": "not a file", "range": range(3, 4)},
        {"uri": "file:///r/b.rs", "range": range(0, 3)},
    ]);
    assert_eq!(
        places(&list, Encoding::Utf16, &lines),
        [at("/r/c.rs", 3, 4), at("/r/b.rs", 0, 3)],
        "a file with no text keeps the column"
    );
}

#[test]
fn no_answer_is_no_place() {
    assert_eq!(places(&json!(null), Encoding::Utf8, &lines), []);
    assert_eq!(places(&json!([]), Encoding::Utf8, &lines), []);
    assert_eq!(places(&json!({"x": 1}), Encoding::Utf8, &lines), []);
}

#[test]
fn markup_content_is_its_markdown() {
    let hover = json!({"contents": {"kind": "markdown", "value": "```rust\npub struct Store\n```\nThe store."}});
    assert_eq!(
        hover_text(&hover).as_deref(),
        Some("```rust\npub struct Store\n```\nThe store.")
    );
    let plain = json!({"contents": {"kind": "plaintext", "value": "a *b*"}});
    assert_eq!(
        hover_text(&plain).as_deref(),
        Some("```text\na *b*\n```"),
        "plain text shows as it is, with no colors of a language (NAV-17)"
    );
    let ticks = json!({"contents": {"kind": "plaintext", "value": "x ``` y"}});
    assert_eq!(
        hover_text(&ticks).as_deref(),
        Some("````text\nx ``` y\n````"),
        "the fence is longer than any run of backticks"
    );
}

#[test]
fn marked_strings_become_code_blocks_and_text() {
    let hover = json!({"contents": [{"language": "rust", "value": "pub struct Store"}, "The store of the notes."]});
    assert_eq!(
        hover_text(&hover).as_deref(),
        Some("```rust\npub struct Store\n```\n\nThe store of the notes.")
    );
    assert_eq!(
        hover_text(&json!({"contents": "*a*"})).as_deref(),
        Some("*a*")
    );
}

#[test]
fn a_hover_with_nothing_is_none() {
    assert_eq!(hover_text(&json!(null)), None);
    assert_eq!(hover_text(&json!({"contents": ""})), None);
    assert_eq!(hover_text(&json!({"contents": []})), None);
    assert_eq!(
        hover_text(&json!({"contents": {"kind": "markdown", "value": "  "}})),
        None
    );
}

// NAV-6: the Symbols tab shows the text of the line of each place, also of a place at the column 0.
#[test]
fn the_files_of_the_places_give_the_text_of_their_lines() {
    let list = json!([
        {"uri": "file:///r/c.rs", "range": range(3, 4)},
        {"uri": "file:///r/d.rs", "range": range(1, 0)},
        {"targetUri": "file:///r/c.rs", "targetSelectionRange": range(2, 2)},
    ]);
    assert_eq!(
        files(&list),
        [PathBuf::from("/r/c.rs"), PathBuf::from("/r/d.rs")]
    );
    let one = json!({"uri": "file:///r/b.rs", "range": range(1, 0)});
    assert_eq!(places(&one, Encoding::Utf8, &lines)[0].text, "    漢 Store");
}
