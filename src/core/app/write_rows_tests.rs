use super::*;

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
    assert_eq!(s[2].text(), "", "the blank line, not the hidden tag line after it");
    assert_eq!(cursor_span(&s, (1, 2)), Some(0));
    assert_eq!(cursor_span(&s, (1, 4)), Some(1));
    assert_eq!(cursor_span(&s, (2, 3)), Some(1), "the end of a line");
    assert_eq!(s[1].x_of((2, 1)), 9);
    assert_eq!(s[0].at_x(5), (0, 5));
    assert_eq!(s[0].at_x(40), (1, 3), "past the end: the space before the next row");
    assert_eq!(s[1].at_x(40), (2, 3));
}

// BUDGET-1: the spans of the rows of a long line take linear time: the chars of a line are made
// once, not for each char of it.
#[test]
fn the_spans_of_a_long_line_take_linear_time() {
    let line = "word ".repeat(40_000);
    let starts: Vec<(usize, (usize, usize), usize)> = (0..2_500).map(|k| (k, (0, k * 80), 0)).collect();
    let started = std::time::Instant::now();
    let spans = spans(&[line], 0, &starts, &[0]);
    assert_eq!(spans.len(), 2_500);
    assert!(started.elapsed() < std::time::Duration::from_secs(2), "{:?}", started.elapsed());
}

// BUDGET-1, NOTE-32 (#87): the spans of some of the rows are the spans that all the rows have for
// them, also for a row that holds the end of one source line and the start of the next, and for
// the rows of the middle of a long line.
#[test]
fn the_spans_of_kept_rows_are_their_spans_of_all_rows() {
    let src = lines(&format!("aaa bbb\nccc **ddd**\neee\n\n#tag\n{}", "word ".repeat(400)));
    let mut starts = vec![(0, (0, 0), 0), (1, (1, 4), 0), (2, (3, 0), 0)];
    starts.extend((0..25).map(|k| (3 + k, (5, k * 80), 0)));
    let rows = [0, 0, 0, 2, 3, 3];
    let all = spans(&src, 0, &starts, &rows);
    for keep in [vec![0], vec![1], vec![2], vec![0, 2], vec![1, 12, 13, 14], vec![20, 27], (0..starts.len()).collect()] {
        let kept = spans_at(&src, 0, (&starts, &rows), &keep);
        assert_eq!(kept, keep.iter().map(|&k| all[k].clone()).collect::<Vec<_>>(), "the rows {keep:?}");
    }
}
