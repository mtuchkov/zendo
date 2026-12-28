use super::{
    SAY_DIFFERENTLY, SAY_HERE, cursor_place, default_question, paragraph, paragraph_after,
    paragraph_before, say_context, say_label, with_the_idea,
};

const DOC: &str = "# T\n\nOne a.\nOne b.\n\nTwo.\n\n\nThree a.\nThree b.";

// NOTE-25: the mark takes the paragraph above and the paragraph below.
#[test]
fn paragraphs_around_a_line() {
    let lines: Vec<&str> = DOC.lines().collect();
    assert_eq!(paragraph(&lines, 3), Some((2, 3)));
    assert_eq!(paragraph(&lines, 4), None);
    assert_eq!(paragraph_before(&lines, 5), Some((2, 3)));
    assert_eq!(paragraph_after(&lines, 5), Some((8, 9)));
    assert_eq!(paragraph_after(&lines, 9), None);
}

// NOTE-25, NOTE-26: the context names the place, quotes the paragraphs and the selection.
#[test]
fn the_context_quotes_the_text_around_the_mark() {
    let lines: Vec<&str> = DOC.lines().collect();
    let c = say_context("a.md", &lines, (2, 2), None, false);
    assert!(
        c.contains("> One a.") && c.contains("> Two.") && c.contains("Turn the idea"),
        "{c}"
    );
    let c = say_context("a.md", &lines, (5, 5), Some("Two."), false);
    assert!(
        c.contains("> Two.")
            && c.contains("> One b.")
            && c.contains("> Three a.")
            && c.contains("replaces the selected text"),
        "{c}"
    );
}

// NOTE-25: say here tells the agent the line and the column of the cursor.
#[test]
fn say_here_names_the_line_and_the_column_of_the_cursor() {
    assert_eq!(
        cursor_place("a.md", (2, 4)),
        "The cursor is at line 3, column 5 of a.md."
    );
}

// NOTE-25: the context names the place only by the line of the cursor: no second line points
// elsewhere, as "after line 51" for a cursor at line 49.
#[test]
fn the_context_names_no_second_place() {
    let lines: Vec<&str> = DOC.lines().collect();
    let c = say_context("a.md", &lines, (2, 2), None, false);
    assert!(
        !c.contains("after line") && !c.contains("marks a place"),
        "{c}"
    );
}

// NOTE-44: in a code file the context quotes the code around the mark and asks for code that fits
// the code and the conventions of the file, in place of the task of a document.
#[test]
fn in_code_the_context_asks_for_code() {
    let lines: Vec<&str> = DOC.lines().collect();
    let c = say_context("a.rs", &lines, (2, 2), None, true);
    assert!(
        c.starts_with("The code above the mark:\n> One a.")
            && c.contains("The code below the mark:\n> Two."),
        "{c}"
    );
    assert!(
        c.contains("Turn the idea of the user into code for this place.")
            && c.contains("follow the conventions of the file")
            && c.contains("inserts the code at the mark"),
        "{c}"
    );
    assert!(!c.contains("paragraph") && !c.contains("style"), "{c}");
    let c = say_context("a.rs", &lines, (5, 5), Some("Two."), true);
    assert!(c.starts_with("The user selected this code in a.rs, about lines 6–6:\n> Two.\nThe code around it:\n> Two.\nThe code before it:\n> One a."), "{c}");
    assert!(
        c.contains("The code after it:\n> Three a.")
            && c.contains("Write the selected code again so that it does what the user wants.")
            && c.contains("replaces the selected code"),
        "{c}"
    );
    assert!(!c.contains("paragraph") && !c.contains("style"), "{c}");
}

// NOTE-44: the line of the idea follows the context with no blank line between them, also where
// the context ends with the new line of a quote.
#[test]
fn the_line_of_the_idea_follows_the_context() {
    assert_eq!(
        with_the_idea("> Three b.\n"),
        "> Three b.\nThe idea of the user is the question."
    );
    let lines: Vec<&str> = DOC.lines().collect();
    for selection in [None, Some("Two.")] {
        let c = with_the_idea(&say_context("a.rs", &lines, (5, 5), selection, true));
        assert!(
            !c.contains("\n\n")
                && c.ends_with("Change nothing else.\nThe idea of the user is the question."),
            "{c:?}"
        );
    }
}

// NOTE-33, NOTE-44: the default question that say here puts into the input is about code in a
// code file, and about text in a note.
#[test]
fn the_default_question_fits_the_file() {
    assert_eq!(default_question(false, false), SAY_HERE);
    assert_eq!(default_question(true, false), SAY_DIFFERENTLY);
    assert_eq!(
        default_question(false, true),
        "Write here the code that fits between the code above and the code below."
    );
    assert_eq!(
        default_question(true, true),
        "Write the selected code again, clearer and simpler."
    );
}

// NOTE-25, NOTE-26, CLAUDE-87: the label of the chip names its task and the place, line and
// column; with a selection also the first 15 chars of the selected text, as a text chip does.
#[test]
fn the_label_names_the_task_the_place_and_the_selection() {
    assert_eq!(say_label((11, 4), None), "write here :12:5");
    assert_eq!(
        say_label((11, 4), Some("IF a legal\n  hold applies.")),
        "rewrite this :12:5 IF a legal hold…"
    );
    assert_eq!(say_label((0, 0), Some("short")), "rewrite this :1:1 short");
    assert_eq!(say_label((0, 0), Some(" \n")), "rewrite this :1:1");
    // A backslash at the end would escape the close mark of the chip (CLAUDE-61).
    assert_eq!(
        say_label((0, 0), Some("dir\\\\\\")),
        "rewrite this :1:1 dir"
    );
}
