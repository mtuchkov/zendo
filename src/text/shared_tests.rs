//! The shared text.
use super::Shared;

// BUDGET-1 (A6R-23): a clone and a view of the start share the bytes of the text; equal texts in
// two places are equal, and the view of a text with no new lines at its end is the same text.
#[test]
fn a_shared_text_is_one_text_in_one_place() {
    let text = Shared::new("# A\n\ntext\n\n".to_string());
    let trimmed = text.trim_new_lines();
    assert_eq!(&*trimmed, "# A\n\ntext");
    assert_eq!(trimmed.as_ptr(), text.as_ptr(), "the view shares the bytes");
    assert!(
        Shared::same(&text, &text.clone()),
        "a clone is the same text"
    );
    assert!(
        !Shared::same(&text, &trimmed),
        "a shorter view is another text"
    );
    assert!(
        Shared::same(&trimmed, &trimmed.trim_new_lines()),
        "a text with no new line at its end is its own view"
    );
    assert_eq!(
        trimmed,
        Shared::from("# A\n\ntext"),
        "an equal text in another place is equal"
    );
    assert!(!Shared::same(&trimmed, &Shared::from("# A\n\ntext")));
    assert_eq!(
        serde_json::to_string(&trimmed).unwrap(),
        "\"# A\\n\\ntext\"",
        "it is stored as its text"
    );
    let back: Shared = serde_json::from_str("\"# A\\n\\ntext\"").unwrap();
    assert_eq!(back, trimmed);
}

// BUDGET-1 (A6R-42): a text keeps the count of its lines that its maker knew, also in a view of the
// whole text; its bytes come back for a new text only when nothing else holds them; a text with no
// new line at its end gives the text with it, with no copy, when its bytes hold that new line.
#[test]
fn a_shared_text_keeps_its_lines_and_gives_its_bytes_back() {
    let text = Shared::counted("one\ntwo\n".to_string(), 2);
    assert_eq!(
        (
            text.lines(),
            text.start(text.len()).lines(),
            text.trim_new_lines().lines()
        ),
        (Some(2), Some(2), None)
    );
    assert_eq!(Shared::from("one").lines(), None);
    let without = text.trim_new_lines();
    let with = without
        .and_new_line(2)
        .expect("the bytes hold the new line");
    assert!(Shared::same(&with, &text) && with.place() == text.place() && with.lines() == Some(2));
    assert!(
        Shared::from("one").and_new_line(1).is_none(),
        "no new line after the text"
    );
    let place = text.place();
    drop((without, with));
    assert!(
        text.clone().reuse().is_none(),
        "another part holds the text"
    );
    let bytes = text.reuse().expect("nothing else holds the text");
    assert_eq!(
        (bytes.as_str(), bytes.as_ptr() as usize),
        ("", place),
        "the bytes, emptied"
    );
}
