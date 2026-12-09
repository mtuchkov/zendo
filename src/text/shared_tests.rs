//! The shared text.
use super::*;

// BUDGET-1 (A6R-23): a clone and a view of the start share the bytes of the text; equal texts in
// two places are equal, and the view of a text with no new lines at its end is the same text.
#[test]
fn a_shared_text_is_one_text_in_one_place() {
    let text = Shared::new("# A\n\ntext\n\n".to_string());
    let trimmed = text.trim_new_lines();
    assert_eq!(&*trimmed, "# A\n\ntext");
    assert_eq!(trimmed.as_ptr(), text.as_ptr(), "the view shares the bytes");
    assert!(Shared::same(&text, &text.clone()), "a clone is the same text");
    assert!(!Shared::same(&text, &trimmed), "a shorter view is another text");
    assert!(Shared::same(&trimmed, &trimmed.trim_new_lines()), "a text with no new line at its end is its own view");
    assert_eq!(trimmed, Shared::from("# A\n\ntext"), "an equal text in another place is equal");
    assert!(!Shared::same(&trimmed, &Shared::from("# A\n\ntext")));
    assert_eq!(serde_json::to_string(&trimmed).unwrap(), "\"# A\\n\\ntext\"", "it is stored as its text");
    let back: Shared = serde_json::from_str("\"# A\\n\\ntext\"").unwrap();
    assert_eq!(back, trimmed);
}
