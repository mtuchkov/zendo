//! The line of a place through a change of the text (DOC-4).
use super::map_line;

fn lines(text: &str) -> Vec<String> {
    text.split('\n').map(str::to_string).collect()
}

// DOC-4: a line before the change keeps its number, a line after it moves by the lines that the
// change added or took, and a line in the change is found again there, nearest to its place.
#[test]
fn a_line_goes_through_a_change_of_the_text() {
    let old = lines("same\nmid\nsame\nend");
    let new = lines("a\nb\nc\nd\nsame\nmid\nsame\nend");
    assert_eq!(
        map_line(&old, &new, 2),
        6,
        "the second `same` stays the second"
    );
    assert_eq!(map_line(&old, &new, 3), 7);
    let old = lines("- [ ] todo\n- [ ] todo\n- [ ] todo\n- [ ] todo");
    let new = lines("new\n- [ ] todo\n- [ ] todo\n- [ ] todo\n- [ ] todo");
    assert_eq!(map_line(&old, &new, 2), 3, "the third item stays the third");
    let old = lines("alpha\nbeta\ngamma\ndelta");
    let new = lines("alpha\nbeta\ndelta");
    assert_eq!(
        map_line(&old, &new, 2),
        2,
        "a deleted line: the line after the change"
    );
    let old = lines("x\nalpha\nbeta");
    let new = lines("new\nlines\nx\nalpha edited\nbeta");
    assert_eq!(
        map_line(&old, &new, 1),
        3,
        "an edited line after added lines"
    );
    assert_eq!(map_line(&old, &[], 1), 0, "an empty text");
}
