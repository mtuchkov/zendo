use super::*;

fn here(doc: &str) -> Spot {
    Spot { session: 0, doc: Some(PathBuf::from(doc)), mode: Mode::Read, float: false, focus: Focus::Note, version: None }
}

fn place(line: usize) -> Place {
    Place { path: PathBuf::from("/r/src/a.rs"), line, column: 0, text: format!("line {line}") }
}

// NAV-7: the answer of a request counts only where the user asked it; a new request takes the
// place of the one that waits, and a cancel ends it.
#[test]
fn an_answer_counts_only_where_the_request_was_asked() {
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, here("a.rs")));
    assert_eq!(nav.update(Msg::Answer(here("b.rs"))), Out::Counts(None), "the user went to another document");
    assert_eq!(nav.waits(), None, "the request waits no more");
    nav.update(Msg::Ask(Kind::Definition, here("a.rs")));
    nav.update(Msg::Ask(Kind::References, here("a.rs")));
    assert_eq!(nav.update(Msg::Answer(here("a.rs"))), Out::Counts(Some(Kind::References)));
    nav.update(Msg::Ask(Kind::Definition, here("a.rs")));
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
    ];
    for there in changes {
        let mut nav = Nav::default();
        nav.update(Msg::Ask(Kind::Definition, here("a.rs")));
        assert_eq!(nav.update(Msg::Follow(here("a.rs"))), Out::Cancelled(false));
        assert_eq!(nav.update(Msg::Follow(there.clone())), Out::Cancelled(true), "{there:?}");
        assert_eq!(nav.waits(), None);
    }
    // An edit in write mode: a new version of the text.
    let (before, after) = (Spot { mode: Mode::Write, version: Some(7), ..here("a.rs") }, Spot { mode: Mode::Write, version: Some(8), ..here("a.rs") });
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, before.clone()));
    assert_eq!(nav.update(Msg::Follow(before)), Out::Cancelled(false));
    assert_eq!(nav.update(Msg::Follow(after)), Out::Cancelled(true), "an edit");
}

// NAV-6: the list selects within its places, and gives the chosen one as it closes.
#[test]
fn the_list_gives_the_place_that_the_user_chooses() {
    let mut nav = Nav::default();
    nav.update(Msg::Show(Kind::References, vec![place(1), place(2), place(3)], here("a.rs")));
    nav.update(Msg::Step(-1));
    assert_eq!(nav.list().map(|l| l.selected), Some(0), "the first stays");
    nav.update(Msg::Step(5));
    assert_eq!(nav.list().map(|l| l.selected), Some(2), "the last stays");
    nav.update(Msg::Step(-1));
    let i = nav.list().map_or(0, |l| l.selected);
    assert_eq!(nav.update(Msg::Take(i)), Out::Chosen(Some(place(2))));
    assert!(nav.list().is_none(), "the list closed");
    nav.update(Msg::Show(Kind::References, vec![place(1)], here("a.rs")));
    nav.update(Msg::Close);
    assert!(nav.list().is_none());
    assert_eq!(nav.update(Msg::Take(0)), Out::Chosen(None));
}

// NAV-6, NAV-7: the list closes when the user goes to another tab or session; it stays while the
// user stays.
#[test]
fn the_list_closes_where_the_user_leaves_it() {
    let mut nav = Nav::default();
    nav.update(Msg::Show(Kind::References, vec![place(1), place(2)], here("a.rs")));
    nav.update(Msg::Follow(here("a.rs")));
    assert!(nav.list().is_some());
    nav.update(Msg::Follow(Spot { session: 2, ..here("a.rs") }));
    assert!(nav.list().is_none());
}
