//! The map between the rows of the read view and the source lines, with no model (NOTE-28).
use super::{shown_to_source_in, source_to_shown_in};
use crate::core::shared::row_texts::{LineRows, Texts};
use crate::core::shared::theme;
use crate::text::markdown::{Annotation, Kept, Mark};
use crate::text::{code, markdown};
use std::slice;

/// The source line and char under a cursor of the formatted text, with no code and no annotation.
fn shown_to_source<T: Texts + ?Sized, R: LineRows + ?Sized, S: AsRef<str>>(
    shown: &T,
    rows: &R,
    src: &[S],
    at: (usize, usize),
) -> (usize, usize) {
    shown_to_source_in(shown, rows, (&[][..], &[][..]), src, at)
}

/// The formatted row and char of a source line and char, with no code and no annotation.
fn source_to_shown<T: Texts + ?Sized, R: LineRows + ?Sized, S: AsRef<str>>(
    shown: &T,
    rows: &R,
    src: &[S],
    at: (usize, usize),
) -> (usize, usize) {
    source_to_shown_in(shown, rows, (&[][..], &[][..]), src, at)
}

// NOTE-25, DOC-19 (D28-4): the row of the say mark is a row of the text, under the rows of an
// annotation of its block: each char of its line is on the row of the line.
#[test]
fn the_say_mark_goes_under_an_annotation() {
    use crate::text::ink::{Ink, Row};
    let by_ann = |line: usize| Annotation::new(line, vec![Row::whole("by Ann", Ink::default())], 1);
    let mut kept = Kept::code("rs");
    kept.update(
        &(0..10)
            .map(|i| (format!("line {i}"), Mark::None))
            .collect::<Vec<_>>(),
        40,
        None,
    );
    kept.annotate(vec![by_ann(4)]);
    let rows: Vec<usize> = (0..=6)
        .map(|col| super::say_row(&kept, 2, (4, col)))
        .collect();
    assert_eq!(
        rows,
        [2 + kept.rows()[4]; 7],
        "each char of the line is on its row"
    );
}

// NOTE-28: a joined paragraph and a list item map char by char, both ways.
#[test]
fn the_same_char_in_both_views() {
    let src = ["# T", "", "One **bold** line", "goes on.", "", "- an item"];
    // Read mode: the title row, a blank, the joined paragraph wrapped in two rows, a blank, the item.
    let shown: Vec<String> = ["T", "", "One bold line goes", "on.", "", "• an item"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let rows = vec![0, 1, 2, 2, 4, 5];
    // "goes" is on the second source line and on the first shown row.
    assert_eq!(shown_to_source(&shown, &rows, &src, (2, 14)), (3, 0));
    assert_eq!(source_to_shown(&shown, &rows, &src, (3, 0)), (2, 14));
    // "on." is on the second shown row.
    assert_eq!(shown_to_source(&shown, &rows, &src, (3, 0)), (3, 5));
    assert_eq!(
        source_to_shown(&shown, &rows, &src, (2, 6)),
        (2, 4),
        "inside **bold**"
    );
    assert_eq!(
        shown_to_source(&shown, &rows, &src, (5, 2)),
        (5, 2),
        "the bullet: \"an\""
    );
}

// NOTE-28: the title and a blank line that read mode does not show share the row of the paragraph.
#[test]
fn hidden_lines_do_not_shift_the_cursor() {
    let src = ["# T", "", "Security wants every", "audit event."];
    let shown: Vec<String> = ["Security wants every audit", "event."]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let rows = vec![0, 0, 0, 0];
    assert_eq!(shown_to_source(&shown, &rows, &src, (0, 4)), (2, 4));
    assert_eq!(source_to_shown(&shown, &rows, &src, (3, 0)), (0, 21));
    assert_eq!(
        shown_to_source(&shown, &rows, &src, (1, 2)),
        (3, 8),
        "the second e of \"event\""
    );
}

#[test]
fn a_link_url_does_not_lose_the_way() {
    let src =
        ["See [the spec](https://example.com/a/very/long/path/to/the/spec) for more words here."];
    let shown: Vec<String> = ["See the spec for more words here."]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let rows = vec![0];
    let (_, c) = shown_to_source(&shown, &rows, &src, (0, 22));
    assert_eq!(&src[0][c..c + 5], "words");
}

// NOTE-28: a wrapped row that ends in its break space.
#[test]
fn a_row_with_a_trailing_space() {
    let src = [
        "# T",
        "",
        "Security wants every audit event kept long enough for an incident review,",
        "and finance wants the storage bill flat. The ingest service writes about",
        "40 GB of events a day, and nothing deletes them today.",
    ];
    let shown: Vec<String> = [
        "Security wants every audit event kept long enough for an incident review, ",
        "and finance wants the storage bill flat. The ingest service writes about 40 ",
        "GB of events a day, and nothing deletes them today.",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let rows = vec![0, 0, 0, 0, 0];
    assert_eq!(shown_to_source(&shown, &rows, &src, (2, 7)), (4, 10));
    assert_eq!(source_to_shown(&shown, &rows, &src, (4, 10)), (2, 7));
}

// FAIL-1, DOC-1: rows of a longer text than the source, and rows past the shown text, give a place
// in the text and no panic.
#[test]
fn a_shorter_source_or_shown_text_gives_a_place() {
    let shown: Vec<String> = ["one", "two", "three"].map(String::from).to_vec();
    let rows = [0, 1, 2, 3];
    let src = ["one", "two"];
    let _ = shown_to_source(&shown, &rows, &src, (2, 1));
    let _ = source_to_shown(&shown, &rows, &src, (1, 1));
    let _ = source_to_shown(&shown, &rows, &src, (3, 0));
    let _ = shown_to_source(&shown, &[0, 5], &src, (5, 0));
    let _ = source_to_shown(&shown, &[0, 5], &src, (1, 0));
}

// FAIL-1, DOC-4: a char past the end of its line, as a broken state file can give, maps to the end
// of the line, with no overflow.
#[test]
fn a_char_past_the_line_gives_its_end() {
    // Two source lines of one paragraph: the second starts after the first.
    let shown: Vec<String> = ["one two"].map(String::from).to_vec();
    let (row, col) = source_to_shown(&shown, &[0, 0], &["one", "two"], (1, usize::MAX));
    assert_eq!(row, 0);
    assert!(col <= 7, "{col}");
}

// FAIL-1: a column past every row, as a broken state can give, maps with no overflow.
#[test]
fn a_column_past_the_rows_maps_with_no_overflow() {
    // One source line on two rows: the second row starts after the first.
    let shown: Vec<String> = ["one", "two"].map(String::from).to_vec();
    let _ = shown_to_source(&shown, &[0], &["one two"], (1, usize::MAX));
}

/// The rows of read mode of `text` at `width`, and the row of each source line.
fn rows_of(text: &str, width: usize) -> (Vec<String>, Vec<usize>) {
    let r = markdown::render(&markdown::plain(text), width, &theme::THEMES[0], true);
    (
        r.lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect(),
        r.rows,
    )
}

// NOTE-28: in a quote, a char of a continuation line maps to its char after the `> ` of the
// line, and back; the first line keeps its `> `.
#[test]
fn a_quote_continuation_maps_past_its_mark() {
    let text = "> one two\n> three four";
    let (shown, rows) = rows_of(text, 80);
    let src: Vec<&str> = text.lines().collect();
    let row = shown.iter().position(|r| r.contains("three")).unwrap();
    let col = shown[row]
        .chars()
        .collect::<String>()
        .find("three")
        .unwrap();
    let col = shown[row][..col].chars().count();
    assert_eq!(
        shown_to_source(&shown, &rows, &src, (row, col)),
        (1, 2),
        "`three` after `> `"
    );
    assert_eq!(
        source_to_shown(&shown, &rows, &src, (1, 2)),
        (row, col),
        "and back"
    );
    let one = shown[row][..shown[row].find("one").unwrap()]
        .chars()
        .count();
    assert_eq!(
        source_to_shown(&shown, &rows, &src, (0, 2)),
        (row, one),
        "the first line keeps its mark"
    );
    // A continuation with a space before its mark, and one with two marks.
    for (text, word) in [
        ("> one two\n > five six", "five"),
        ("> one two\n>> six seven", "six"),
    ] {
        let (shown, rows) = rows_of(text, 80);
        let src: Vec<&str> = text.lines().collect();
        let row = shown.iter().position(|r| r.contains(word)).unwrap();
        let col = shown[row][..shown[row].find(word).unwrap()].chars().count();
        let (line, ch) = shown_to_source(&shown, &rows, &src, (row, col));
        assert!(
            src[line]
                .chars()
                .skip(ch)
                .collect::<String>()
                .starts_with(word),
            "{text:?}: {line}, {ch}"
        );
    }
}

// NOTE-31: the first row of a quote starts at its mark, the start of its line.
#[test]
fn the_first_row_of_a_quote_starts_at_its_mark() {
    let r = markdown::render_live(
        &markdown::plain("> one two\n> three"),
        80,
        &theme::THEMES[0],
        None,
    );
    assert_eq!(r.starts.first().copied().flatten(), Some((0, 0)));
}

// NOTE-28: in a nested quote, a `>` that the join keeps is text: the words after it map to
// their own chars.
#[test]
fn a_nested_quote_maps_its_words() {
    let text = "> Did we agree on it?\n> > Yes -> we ship it on Friday, after the tests pass";
    let (shown, rows) = rows_of(text, 30);
    let src: Vec<&str> = text.lines().collect();
    for word in ["Yes", "ship", "Friday", "tests"] {
        let row = shown.iter().position(|r| r.contains(word)).unwrap();
        let col = shown[row][..shown[row].find(word).unwrap()].chars().count();
        let (line, ch) = shown_to_source(&shown, &rows, &src, (row, col));
        assert!(
            src[line]
                .chars()
                .skip(ch)
                .collect::<String>()
                .starts_with(word),
            "{word}: {line}, {ch}"
        );
    }
}

/// The read row and column of `word` in `shown`.
fn place_of(shown: &[String], word: &str) -> (usize, usize) {
    let row = shown
        .iter()
        .position(|r| r.contains(word))
        .unwrap_or_else(|| panic!("no {word} in {shown:?}"));
    (
        row,
        shown[row][..shown[row].find(word).unwrap()].chars().count(),
    )
}

// NOTE-28: in an item and in a quote, a row after a link that closes a line maps its first word to
// its char, both ways: the hang and the bar of the row are no text.
#[test]
fn a_row_after_a_link_maps_its_first_word() {
    for (text, mark) in [
        (
            "- See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n  x\n  *it* see the end",
            2,
        ),
        (
            "> See the spec ([Undo and redo](../../zendo/panes/text-input/undo.md)).\n> x\n> *it* see the end",
            2,
        ),
    ] {
        let (shown, rows) = rows_of(text, 31);
        let src: Vec<&str> = text.lines().collect();
        let x = place_of(&shown, "x it");
        assert_eq!(
            shown_to_source(&shown, &rows, &src, x),
            (1, mark),
            "{text:?}"
        );
        assert_eq!(
            source_to_shown(&shown, &rows, &src, (1, mark)),
            x,
            "{text:?}"
        );
    }
}

// NOTE-28: in a code block, spaces and a `│` at the start of a wrapped row are text: the cursor on
// the `│` stays on it.
#[test]
fn a_wrapped_code_row_keeps_its_spaces() {
    let line = format!("{}   │ y", "x".repeat(18));
    let text = format!("```\n{line}\n```");
    let r = markdown::render(&markdown::plain(&text), 20, &theme::THEMES[0], true);
    let shown: Vec<String> = r
        .lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    let src: Vec<&str> = text.lines().collect();
    let bar = place_of(&shown, "│");
    let (l, c) = shown_to_source_in(&shown, &r.rows, (&r.code, &[]), &src, bar);
    assert_eq!(src[l].chars().nth(c), Some('│'), "{shown:?}");
}

// NOTE-28: a continuation with a space before its mark, and one with two marks, keep the `>` that
// is text.
#[test]
fn a_mark_that_is_text_maps_to_itself() {
    for text in ["> one\n > >= 5 MB", "> one\n>> >= 5 MB"] {
        let (shown, rows) = rows_of(text, 80);
        let src: Vec<&str> = text.lines().collect();
        assert_eq!(
            shown_to_source(&shown, &rows, &src, place_of(&shown, ">=")),
            (1, 3),
            "{text:?}"
        );
    }
    let r = markdown::render_live(
        &markdown::plain("> aaaa bbbb\n>>x cccc"),
        12,
        &theme::THEMES[0],
        None,
    );
    assert!(
        r.starts.contains(&Some((1, 2))),
        "the row of `x` starts after the marks: {:?}",
        r.starts
    );
}

// NOTE-28, NOTE-31: rows of code keep their text, also in a code file (no fence) and after a fence
// in the front matter, and in an indented fence; a wrapped code row starts at its own char.
#[test]
fn code_rows_are_code_wherever_they_are() {
    let line = format!("{}   │ y", "x".repeat(18));
    let t = &theme::THEMES[0];
    let file = code::render(slice::from_ref(&line), "rs", 20, t);
    let shown: Vec<String> = file
        .lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    let bar = place_of(&shown, "│");
    let (l, c) = shown_to_source_in(&shown, &file.rows, (&file.code, &[]), &[line.as_str()], bar);
    assert_eq!(line.chars().nth(c), Some('│'), "a code file: {l}, {c}");
    for text in [
        format!("  ```\n{line}\n  ```"),
        format!("---\nkey: ```\n---\n\n```\n{line}\n```"),
    ] {
        let r = markdown::render_live(&markdown::plain(&text), 20, t, None);
        let shown: Vec<String> = r
            .lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect();
        let src: Vec<&str> = text.lines().collect();
        let bar = place_of(&shown, "│");
        let (l, c) = shown_to_source_in(&shown, &r.rows, (&r.code, &[]), &src, bar);
        assert_eq!(src[l].chars().nth(c), Some('│'), "{text:?}");
        let row = shown.iter().position(|r| r.contains('│')).unwrap();
        let (l, c) = r.starts[row].expect("a start");
        assert_eq!(
            src[l].chars().nth(c),
            shown[row].chars().next(),
            "the code row starts at its own char: {:?}",
            r.starts
        );
    }
}
