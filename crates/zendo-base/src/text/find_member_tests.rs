use super::{first_words, shown_of};
use std::path::{Path, PathBuf};

// FIND-20: the first line of a query across lines gives its words without the marks of lists and
// numbered lists, also for words that end with a letter outside ASCII.
#[test]
fn the_first_words_have_no_marks() {
    assert_eq!(
        first_words("10. привет мир⏎b").collect::<Vec<_>>(),
        ["привет", "мир"]
    );
    assert_eq!(
        first_words("- 3) a -b *p⏎c").collect::<Vec<_>>(),
        ["a", "-b", "*p"],
        "only the marks at the start of the line"
    );
    assert_eq!(first_words("café 2.⏎c").collect::<Vec<_>>(), ["café", "2."]);
}

// FIND-56: the walk matches the rules with the path from the root of the repository, and a note of
// a notes repo outside it as `notes/…`.
#[test]
fn the_walk_names_a_note_of_the_notes_repo_as_notes() {
    let roots = [PathBuf::from("/r/repo"), PathBuf::from("/r/notes")];
    assert_eq!(
        shown_of(&roots, Path::new("/r/repo/docs/a.md")),
        "docs/a.md"
    );
    assert_eq!(
        shown_of(&roots, Path::new("/r/notes/x/2026-a.md")),
        "notes/x/2026-a.md"
    );
}
