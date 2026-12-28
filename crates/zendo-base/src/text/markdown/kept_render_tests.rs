//! The rows that the model keeps for each block, written out: their text and the inks of their
//! pieces, with no theme (MODEL-7, DOC-1, VIEW-4). A step that must change no screen keeps this
//! text; the property tests of the windows compare the rows with the old path, not with a hue.
use super::Kept;
use crate::testing::filled;
use crate::testing::{assert_look, looks};
use crate::text::decor;
use crate::text::ink::Row;
use crate::text::markdown::plain;

/// The rows of all blocks of the model, in order.
/// The rows of the blocks of `kept` as the views draw them: with the highlight of code that the
/// runtime makes into the cache of the view; the model itself keeps no kind of code (DOC-3).
fn model_rows(kept: &Kept) -> Vec<Row> {
    let rows: Vec<Row> = (0..kept.block_count())
        .filter_map(|i| kept.view(i))
        .flat_map(|v| v.text.iter().cloned())
        .collect();
    let code: Vec<bool> = kept.code_rows();
    assert!(
        rows.iter()
            .zip(&code)
            .all(|(row, code)| !code || row.kinds.is_empty()),
        "the model keeps no kind of code"
    );
    decor::painted(kept, &filled(kept))
}

const NOTE: &str = "---\ntitle: A note\ntags: [one, two]\n---\n# One\n## Two\nA *walk* and **run** with `code`, a [link](http://a.b/c), #tag and 漢字の文字.\n\n- an item that wraps at the narrow width\n  - [x] a done task\n> a quote with ~~crossed~~ words\n\n| a | b |\n| - | -: |\n| a cell that wraps in the table | 22 |\n\n```rust\nlet x = \"s\"; // one\n```\n```\nno language\n```\n---\n";

const NOTE_LOOK: &str = r#"|---|
    0..3 Dim
|title: A note|
    0..5 Dim Name; 5..7 Dim; 7..13 Dim String
|tags: [one, two]|
    0..4 Dim Name; 4..7 Dim; 7..10 Dim String; 10..12 Dim; 12..15 Dim String; 15..16 Dim
|---|
    0..3 Dim
|One|
    0..3 Fg bold
|Two|
    0..3 Acc bold
|A walk and run with  code , a |
    0..2 Fg; 2..6 Fg italic; 6..11 Fg; 11..14 Fg bold; 14..20 Fg; 20..26 Fg on Panel; 26..30 Fg
|link, #tag and 漢字の文字.|
    0..4 Acc2 underline; 4..6 Fg; 6..10 Acc2; 10..21 Fg
||
|• an item that wraps at the |
    0..2 Dim; 2..28 Fg
|  narrow width|
    0..2 None; 2..14 Fg
|  ☑ a done task|
    0..4 Dim; 4..15 Fg
|│ a quote with ~~crossed~~ |
    0..2 Line; 2..27 Dim
|│ words|
    0..2 Line; 2..7 Dim
||
|┌───────────────────────┬────┐|
    0..30 Dim
|│ a                     │  b │|
    0..1 Dim; 1..2 None; 2..3 Fg bold; 3..24 None; 24..25 Dim; 25..27 None; 27..28 Fg bold; 28..29 None; 29..30 Dim
|├───────────────────────┼────┤|
    0..30 Dim
|│ a cell that wraps in  │ 22 │|
    0..1 Dim; 1..2 None; 2..22 Fg; 22..24 None; 24..25 Dim; 25..26 None; 26..28 Fg; 28..29 None; 29..30 Dim
|│ the table             │    │|
    0..1 Dim; 1..2 None; 2..11 Fg; 11..24 None; 24..25 Dim; 25..29 None; 29..30 Dim
|└───────────────────────┴────┘|
    0..30 Dim
||
| rust                         | fill None on Panel
    0..5 Dim; 5..30 None
|  let x = "s"; // one         | fill None on Panel
    0..2 Fg on Panel; 2..5 Fg on Panel Keyword; 5..8 Fg on Panel; 8..9 Fg on Panel Keyword; 9..10 Fg on Panel; 10..13 Fg on Panel String; 13..15 Fg on Panel; 15..21 Fg on Panel Comment; 21..30 None
|                              | fill None on Panel
    0..30 None
|                              | fill None on Panel
    0..30 None
|  no language                 | fill None on Panel
    0..13 Fg on Panel; 13..30 None
|                              | fill None on Panel
    0..30 None
|---|
    0..3 Fg
"#;

const CODE: &str =
    "/// A doc.\nfn main() {\n    let s = \"a string that is long enough to wrap\"; // a note\n}\n";

const CODE_LOOK: &str = r#"|/// A doc.|
    0..10 Fg Comment
|fn main() {|
    0..2 Fg Keyword; 2..3 Fg; 3..7 Fg Name; 7..11 Fg
|    let s = "a string that is |
    0..4 Fg; 4..7 Fg Keyword; 7..10 Fg; 10..11 Fg Keyword; 11..12 Fg; 12..30 Fg String
|long enough to wrap"; // a |
    0..20 Fg String; 20..22 Fg; 22..27 Fg Comment
|note|
    0..4 Fg Comment
|}|
    0..1 Fg
"#;

// MODEL-7, DOC-1, VIEW-4: the blocks of the model keep the rows of a note with their inks, as the
// render gives them: the front matter, the headings, a list, a task, a quote, a table with a
// wrapped cell, fences with and without a language, inline styles, a link, a tag and wide chars.
#[test]
fn the_model_keeps_the_inks_of_the_rows_of_a_note() {
    let mut kept = Kept::new(true);
    kept.update(&plain(NOTE), 30, None);
    assert_look(&looks(&model_rows(&kept)), NOTE_LOOK);
}

// MODEL-7, DOC-1, DOC-3, DOC-8, VIEW-4: the lines of a code file in the model keep their rows, and
// the view gives them the kinds of their pieces of code from its cache.
#[test]
fn the_model_keeps_the_inks_of_the_rows_of_a_code_file() {
    let mut kept = Kept::code("rs");
    kept.update(&plain(CODE), 30, None);
    assert_look(&looks(&model_rows(&kept)), CODE_LOOK);
}
