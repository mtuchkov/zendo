use super::*;

fn here(doc: &str) -> Spot {
    Spot { session: 0, doc: Some(PathBuf::from(doc)), mode: Mode::Read, float: false, find: false, focus: Focus::Note, version: None }
}

// NAV-7: the answer of a request counts only where the user asked it; a new request takes the
// place of the one that waits, and a cancel ends it.
#[test]
fn an_answer_counts_only_where_the_request_was_asked() {
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, here("a.rs"), "Store".into()));
    assert_eq!(nav.update(Msg::Answer(here("b.rs"))), Out::Counts(None), "the user went to another document");
    assert_eq!(nav.waits(), None, "the request waits no more");
    nav.update(Msg::Ask(Kind::Definition, here("a.rs"), "Store".into()));
    nav.update(Msg::Ask(Kind::References, here("a.rs"), "x".into()));
    assert_eq!(nav.update(Msg::Answer(here("a.rs"))), Out::Counts(Some((Kind::References, "x".into()))));
    nav.update(Msg::Ask(Kind::Definition, here("a.rs"), "Store".into()));
    assert_eq!(nav.update(Msg::Cancel), Out::Cancelled(true));
    assert_eq!(nav.update(Msg::Cancel), Out::Cancelled(false));
    assert_eq!(nav.update(Msg::Answer(here("a.rs"))), Out::Counts(None), "a cancelled request has no answer");
}

// NAV-7: the request that waits ends when the document, the mode, the float, the focus or the text
// of write mode changes; it stays while nothing changes.
#[test]
fn a_change_of_the_mode_the_float_the_focus_or_the_text_ends_the_request() {
    let changes = [
        here("b.rs"),
        Spot { mode: Mode::Write, ..here("a.rs") },
        Spot { float: true, mode: Mode::Write, ..here("a.rs") },
        Spot { focus: Focus::Claude, ..here("a.rs") },
        Spot { session: 1, ..here("a.rs") },
        Spot { find: true, ..here("a.rs") },
    ];
    for there in changes {
        let mut nav = Nav::default();
        nav.update(Msg::Ask(Kind::Definition, here("a.rs"), "Store".into()));
        assert_eq!(nav.update(Msg::Follow(here("a.rs"))), Out::Cancelled(false));
        assert_eq!(nav.update(Msg::Follow(there.clone())), Out::Cancelled(true), "{there:?}");
        assert_eq!(nav.waits(), None);
    }
    // An edit in write mode: a new version of the text.
    let (before, after) = (Spot { mode: Mode::Write, version: Some(7), ..here("a.rs") }, Spot { mode: Mode::Write, version: Some(8), ..here("a.rs") });
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, before.clone(), "Store".into()));
    assert_eq!(nav.update(Msg::Follow(before)), Out::Cancelled(false));
    assert_eq!(nav.update(Msg::Follow(after)), Out::Cancelled(true), "an edit");
}

// NAV-33: the place where a call opened stays until the next place opens.
#[test]
fn the_place_of_a_call_stays_until_the_next_place() {
    let mut nav = Nav::default();
    let item = CallItem::for_test("open");
    let landed = Landed { path: PathBuf::from("/r/src/a.rs"), line: 3, column: 4, version: None, name: "open".into(), item };
    nav.update(Msg::Landed(Some(landed.clone())));
    nav.update(Msg::Follow(here("b.rs")));
    assert_eq!(nav.landed(), Some(&landed), "a move keeps it: the cursor tells where it is");
    nav.update(Msg::Landed(None));
    assert_eq!(nav.landed(), None);
}

// NAV-33: the place of a call counts for the name of the call, in the text where it opened: an edit
// of its file, or another name, asks the name under the cursor.
#[test]
fn the_place_of_a_call_counts_for_its_name_in_its_text() {
    let mut nav = Nav::default();
    let item = CallItem::for_test("open");
    let landed = Landed { path: PathBuf::from("/r/src/a.rs"), line: 3, column: 4, version: None, name: "open".into(), item };
    let path = std::path::Path::new("/r/src/a.rs");
    assert!(landed.under(path, 3, (4, 8)) && landed.under(path, 3, (2, 5)));
    assert!(!landed.under(path, 3, (9, 12)), "another name of the line");
    assert!(!landed.under(path, 4, (4, 8)) && !landed.under(std::path::Path::new("/r/src/b.rs"), 3, (4, 8)));
    nav.update(Msg::Landed(Some(landed)));
    nav.update(Msg::Text(Some((PathBuf::from("/r/src/b.rs"), 1))));
    nav.update(Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 7))));
    assert_eq!(nav.landed().and_then(|l| l.version), Some(7), "the text where it opened");
    nav.update(Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 7))));
    assert!(nav.landed().is_some());
    nav.update(Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 8))));
    assert_eq!(nav.landed(), None, "an edit ends it");
}
