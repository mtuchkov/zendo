use super::Note;
use crate::text::note_hash::{bytes_read, hash_text};
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

// BUDGET-1: the lines of a note are counted once, as `lines()` counts them, so a draw of a code
// file reads no text to size its line numbers.
#[test]
fn the_line_count_is_the_count_of_lines() {
    for body in [
        "",
        "a",
        "a\n",
        "a\nb",
        "a\nb\n",
        "a\r\nb\r\n",
        "\n",
        "\n\n",
        "a\n\n\n",
        "a\n\nb",
    ] {
        let note = Note::new(
            PathBuf::from("a.rs"),
            String::new(),
            None,
            testing::clock().1,
            body.to_string(),
        );
        assert_eq!(note.line_count(), body.lines().count(), "{body:?}");
    }
}

// BUDGET-1 (A6R-42): a note of a text of the model takes the count of lines that the text knows and
// makes no hash: it is asked for once, and only the hash of its own text fills it. A renamed note
// keeps its hash and its lines, and reads no byte of its text.
#[test]
fn a_note_of_the_model_waits_for_the_hash_of_the_runtime() {
    use crate::text::shared::Shared;
    let at = testing::clock().1;
    let body = Shared::counted("# A\n\none\n".to_string(), 3);
    let hash = hash_text(&body);
    let read = bytes_read();
    let mut note = Note::unhashed(Path::new("docs/2026-12-09-a.md"), body.clone(), at);
    assert_eq!(
        (
            note.text_hash(),
            note.line_count(),
            note.title.as_str(),
            bytes_read() - read
        ),
        (None, 3, "A", 0)
    );
    assert!(
        note.ask_hash() && !note.ask_hash(),
        "the hash is asked for once"
    );
    note.take_hash(&Shared::from("# A\n\none\n"), "another");
    assert_eq!(
        note.text_hash(),
        None,
        "the hash of an equal text in another place"
    );
    note.take_hash(&body, &hash);
    assert_eq!(note.text_hash(), Some(hash.as_str()));
    let renamed = note.renamed(Path::new("docs/2026-12-10-b.rs"));
    assert_eq!(
        (
            renamed.text_hash(),
            renamed.line_count(),
            renamed.title.as_str(),
            renamed.created,
            bytes_read() - read
        ),
        (
            Some(hash.as_str()),
            3,
            "2026-12-10-b.rs",
            chrono::NaiveDate::from_ymd_opt(2026, 12, 10),
            0
        )
    );
    assert_eq!(
        Note::of(Path::new("a.md"), "a\nb", at).text_hash(),
        Some(hash_text("a\nb").as_str()),
        "a note that the runtime reads has its hash"
    );
}
