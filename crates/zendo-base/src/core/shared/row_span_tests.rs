use super::{cursor_span, spans, spans_at};
use std::slice;
use std::time::Duration;
use zendo_test_support::testing;

fn lines(s: &str) -> Vec<String> {
    s.lines().map(String::from).collect()
}

// NOTE-32: a row holds the end of one source line and the start of the next.
#[test]
fn a_row_spans_two_source_lines() {
    let src = lines("aaa bbb\nccc **ddd**\neee\n\n#tag");
    let starts = [(0, (0, 0), 0), (1, (1, 4), 0), (2, (3, 0), 0)];
    let rows = [0, 0, 0, 2, 3];
    let s = spans(&src, 0, &starts, &rows);
    assert_eq!(s[0].text(), "aaa bbb ccc");
    assert_eq!(s[1].text(), "**ddd** eee", "not into the blank line");
    assert_eq!(s[1].end, (2, 3));
    assert_eq!(
        s[2].text(),
        "",
        "the blank line, not the hidden tag line after it"
    );
    assert_eq!(cursor_span(&s, (1, 2)), Some(0));
    assert_eq!(cursor_span(&s, (1, 4)), Some(1));
    assert_eq!(cursor_span(&s, (2, 3)), Some(1), "the end of a line");
    assert_eq!(s[1].x_of((2, 1)), 9);
    assert_eq!(s[0].at_x(5), (0, 5));
    assert_eq!(
        s[0].at_x(40),
        (1, 3),
        "past the end: the space before the next row"
    );
    assert_eq!(s[1].at_x(40), (2, 3));
}

// BUDGET-1: the spans of the rows of a long line take linear time: the chars of a line are made
// once, not for each char of it.
#[test]
fn the_spans_of_a_long_line_take_linear_time() {
    let line = "word ".repeat(40_000);
    let starts: Vec<(usize, (usize, usize), usize)> =
        (0..2_500).map(|k| (k, (0, k * 80), 0)).collect();
    // A bound on the time of a run: the first of at most three runs within it counts (AGENTS.md,
    // Tests).
    testing::within_three_runs_now(|| {
        let started = testing::now();
        let spans = spans(slice::from_ref(&line), 0, &starts, &[0]);
        assert_eq!(spans.len(), 2_500);
        testing::over(
            "the spans of a long line",
            testing::since(started),
            Duration::from_secs(2),
        )
    });
}

// NAV-1: a ctrl-click asks only for a char of the row that is no space: none in the indent, on a
// space, or past the end of the row.
#[test]
fn only_a_char_that_is_no_space_is_under_the_pointer() {
    let src = lines("    let 漢 = x;");
    let s = spans(&src, 0, &[(0, (0, 0), 0)], &[0]);
    assert_eq!(s[0].char_at(4), Some((0, 4)));
    assert_eq!(
        s[0].char_at(8),
        Some((0, 8)),
        "a wide char takes two columns"
    );
    assert_eq!(s[0].char_at(9), Some((0, 8)));
    assert_eq!(
        (s[0].char_at(1), s[0].char_at(7), s[0].char_at(10)),
        (None, None, None),
        "the indent and spaces"
    );
    assert_eq!(s[0].char_at(15), None, "past the end of the row");
    assert_eq!(
        s[0].at_x(15),
        (0, 14),
        "where a click past the end puts the cursor"
    );
}

// BUDGET-1, NOTE-32 (#87): the spans of some of the rows are the spans that all the rows have for
// them, also for a row that holds the end of one source line and the start of the next, and for
// the rows of the middle of a long line.
#[test]
fn the_spans_of_kept_rows_are_their_spans_of_all_rows() {
    let src = lines(&format!(
        "aaa bbb\nccc **ddd**\neee\n\n#tag\n{}",
        "word ".repeat(400)
    ));
    let mut starts = vec![(0, (0, 0), 0), (1, (1, 4), 0), (2, (3, 0), 0)];
    starts.extend((0..25).map(|k| (3 + k, (5, k * 80), 0)));
    let rows = [0, 0, 0, 2, 3, 3];
    let all = spans(&src, 0, &starts, &rows);
    let keeps = [
        vec![0],
        vec![1],
        vec![2],
        vec![0, 2],
        vec![1, 12, 13, 14],
        vec![20, 27],
        (0..starts.len()).collect(),
    ];
    for keep in keeps {
        let kept = spans_at(&src, 0, (&starts, &rows), &keep);
        let want: Vec<_> = keep.iter().map(|&k| all[k].clone()).collect();
        assert_eq!(kept, want, "the rows {keep:?}");
    }
}

// NOTE-32 (#74): the spans go by the rows on the screen, and the title of a note with front
// matter is in the head, above the rows of the front matter that come before it in the source:
// the span of the cursor is the one that starts last at or before it, wherever it is in the list.
#[test]
fn the_span_of_the_cursor_is_the_last_start_before_it_in_the_source() {
    let src = lines("---\na: b\n---\n# zendo\ntext");
    let title = spans(&src, 0, &[(0, (3, 0), 0)], &[2, 3, 4, 0, 5]);
    let line_rows = [2, 3, 4, usize::MAX, 5];
    let body = spans(
        &src,
        0,
        &[
            (2, (0, 0), 0),
            (3, (1, 0), 0),
            (4, (2, 0), 0),
            (5, (4, 0), 0),
        ],
        &line_rows,
    );
    let s: Vec<_> = title.into_iter().chain(body).collect();
    assert_eq!(s[0].text(), "# zendo");
    assert_eq!(
        s[3].text(),
        "---",
        "the end of the front matter holds no char of the title"
    );
    assert_eq!(
        cursor_span(&s, (3, 0)),
        Some(0),
        "the title row of the head"
    );
    assert_eq!(cursor_span(&s, (3, 4)), Some(0));
    assert_eq!(cursor_span(&s, (2, 1)), Some(3));
    assert_eq!(cursor_span(&s, (4, 2)), Some(4));
    assert_eq!(cursor_span(&s, (0, 0)), Some(1));
}
