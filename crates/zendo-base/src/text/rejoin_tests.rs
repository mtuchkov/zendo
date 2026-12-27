//! The text of rows that the word wrap broke, as the source holds it.
use super::{Cont, Part, joined, joined_at, line_around};

fn cont(above: usize, lead: usize, space: bool) -> Option<Cont> {
    Some(Cont { above, lead, space })
}

// PANES-70: a break at a space joins with one space, a cut inside a word with nothing, and the lead
// of the wrap (the hang of a list item) is no text; a row with no continuation starts a new line.
#[test]
fn rows_join_as_the_wrap_broke_them() {
    let rows = [
        Part::whole("• see the file ", None),
        Part::whole("  /very/long/pa", cont(14, 2, true)),
        Part::whole("  th/of/a.md and", cont(15, 2, false)),
        Part::whole("  more", cont(16, 2, true)),
        Part::whole("next line", None),
    ];
    assert_eq!(
        joined(&rows),
        "• see the file /very/long/path/of/a.md and more\nnext line"
    );
}

// PANES-70: a cut inside code keeps the spaces of the text at the end of the row above, which a
// pad after them does not have.
#[test]
fn a_cut_keeps_the_spaces_of_the_text_and_drops_the_pad() {
    let rows = [
        Part::whole("  let x =   ", None),
        Part::whole("  5;      ", cont(11, 0, false)),
    ];
    assert_eq!(joined(&rows), "  let x =    5;");
}

// PANES-70: a selection that starts in the lead of a continued row starts at its text, and one
// that ends inside a row takes its chars up to there.
#[test]
fn a_selection_takes_its_chars_and_no_lead() {
    let rows = [
        Part {
            text: "  two three",
            cont: cont(4, 2, true),
            from: 0,
            to: usize::MAX,
        },
        Part {
            text: "  four five",
            cont: cont(11, 2, true),
            from: 0,
            to: 6,
        },
    ];
    assert_eq!(joined(&rows), "two three four");
}

// PANES-71: the char of a place in a continued row is found in the joined line, and the rows of the
// line around a row run from the row that starts it to the last row that continues it.
#[test]
fn a_place_in_a_row_is_found_in_its_line() {
    let rows = [
        Part::whole("open /a/b", None),
        Part::whole("/c/d.md", cont(9, 0, false)),
        Part::whole("/e.md", cont(7, 0, false)),
    ];
    assert_eq!(
        joined_at(&rows, (2, 1)),
        ("open /a/b/c/d.md/e.md".into(), 17)
    );
    let conts = [None, cont(9, 0, false), cont(7, 0, false), None];
    let of = |r: usize| conts[r];
    assert_eq!(line_around(1, 4, of), (0, 2));
    assert_eq!(line_around(0, 4, of), (0, 2));
    assert_eq!(line_around(3, 4, of), (3, 3));
}
