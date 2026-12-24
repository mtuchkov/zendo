use super::Ask;
use crate::text::find_member::NEW_LINE;

// FIND-20: a query that has no word after its marks gives no mark of a match.
#[test]
fn an_ask_with_no_word_has_no_mark() {
    assert!(
        Ask::Lines("- ⏎foo".into()).mark().is_none(),
        "no empty mark"
    );
}

// FIND-20, FIND-49, FIND-62: the query of the path and whether a mode must take the text of a file
// come from the ask, for the core and the worker alike; a query across lines that starts with `#`
// is text.
#[test]
fn the_ask_gives_the_path_query_and_the_text() {
    let lines = Ask::Lines(format!("#zebra{}x", NEW_LINE));
    assert!(lines.text() && lines.path_query().is_some());
    let id = Ask::Id {
        word: "FIND-1".into(),
        patterns: Vec::new(),
    };
    assert!(!id.text() && id.path_query().is_none() && !Ask::Tag("t".into()).text());
    let re = Ask::Text {
        query: "a.c".into(),
        regex: true,
    }
    .path_query()
    .expect("a query of the path");
    assert!(re.matches("docs/abc.md") && !re.matches("docs/a-b.md"));
}
