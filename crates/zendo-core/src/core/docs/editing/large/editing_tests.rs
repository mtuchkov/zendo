use super::{Edits, file_span};

// DOC-28, DOC-32: the reads of a view of the edited document are the lines of the file that it
// shows: from the first to the last line of the file in it, or the line after the edits before it.
#[test]
fn the_view_reads_the_lines_of_the_file_that_it_shows() {
    let mut edits = Edits::new(100);
    assert_eq!(file_span(&edits, 10..20), 10..20);
    edits.replace(10..12, vec!["a".into(), "b".into(), "c".into()]);
    assert_eq!(
        file_span(&edits, 0..11),
        0..10,
        "the added lines show no line of the file"
    );
    assert_eq!(
        file_span(&edits, 10..13),
        10..11,
        "only added lines: the line after them"
    );
    assert_eq!(file_span(&edits, 11..20), 12..19);
    edits.replace(0..edits.lines(), Vec::new());
    assert_eq!(
        file_span(&edits, 0..10),
        0..1,
        "no line: the first line of the file"
    );
}
