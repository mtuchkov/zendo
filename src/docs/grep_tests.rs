use super::{Ask, Path, PathBuf, first_words, shown_of};
use crate::text::find_member::NEW_LINE;

// FIND-20: the first line of a query across lines gives its words without the marks of lists and
// numbered lists, also for words that end with a letter outside ASCII.
#[test]
fn the_first_words_have_no_marks() {
    assert_eq!(first_words("10. привет мир⏎b").collect::<Vec<_>>(), ["привет", "мир"]);
    assert_eq!(first_words("- 3) a -b *p⏎c").collect::<Vec<_>>(), ["a", "-b", "*p"], "only the marks at the start of the line");
    assert_eq!(first_words("café 2.⏎c").collect::<Vec<_>>(), ["café", "2."]);
    assert!(Ask::Lines("- ⏎foo".into()).mark().is_none(), "no empty mark");
}

// FIND-56: the walk matches the rules with the path from the root of the repository, and a note of
// a notes repo outside it as `notes/…`.
#[test]
fn the_walk_names_a_note_of_the_notes_repo_as_notes() {
    let roots = [PathBuf::from("/r/repo"), PathBuf::from("/r/notes")];
    assert_eq!(shown_of(&roots, Path::new("/r/repo/docs/a.md")), "docs/a.md");
    assert_eq!(shown_of(&roots, Path::new("/r/notes/x/2026-a.md")), "notes/x/2026-a.md");
}

// FIND-20, FIND-49, FIND-62: the query of the path and whether a mode must take the text of a file
// come from the ask, for the core and the worker alike; a query across lines that starts with `#`
// is text.
#[test]
fn the_ask_gives_the_path_query_and_the_text() {
    let lines = Ask::Lines(format!("#zebra{}x", NEW_LINE));
    assert!(lines.text() && lines.path_query().is_some());
    let id = Ask::Id { word: "FIND-1".into(), patterns: Vec::new() };
    assert!(!id.text() && id.path_query().is_none() && !Ask::Tag("t".into()).text());
    let re = Ask::Text { query: "a.c".into(), regex: true }.path_query().expect("a query of the path");
    assert!(re.matches("docs/abc.md") && !re.matches("docs/a-b.md"));
}
