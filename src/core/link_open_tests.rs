//! The search of a link alone (COMP-4; docs/zendo/panes/links.md).
use super::*;

/// The agent session 0 with the document `doc` on the screen.
fn here(doc: Option<&str>) -> Here {
    (0, doc.map(PathBuf::from))
}

/// The ask of the link at the char `col` of `text` in the document `doc`.
fn ask(text: &str, col: usize, doc: Option<&str>, or: NoLink) -> Msg {
    Msg::Ask {
        texts: vec![(text.to_string(), col)],
        doc: doc.map(PathBuf::from),
        checkout: "/repo".into(),
        notes: "/notes".into(),
        or,
    }
}

/// The ticket of the search that an ask started.
fn asked(out: &[Out]) -> Ticket {
    let find = out.iter().find_map(|o| match o {
        Out::Do(Cmd::Find { ticket, .. }) => Some(*ticket),
        _ => None,
    });
    find.expect("a search of the link")
}

/// The answer of the search `ticket`, while the user is `there`.
fn found(link: &mut LinkOpen, ticket: Ticket, opening: Option<Opening>, there: Here) -> Vec<Out> {
    let or = NoLink::Write;
    let news = News::Found {
        ticket,
        or,
        opening,
    };
    link.update(Msg::News(news), there)
}

// LINK-7, LINK-8: an ask with a candidate asks the runtime for its target, in the folder of the
// document and then in the checkout of the session; the parent hears that a search goes.
#[test]
fn an_ask_with_a_candidate_asks_for_its_target() {
    let mut link = LinkOpen::default();
    let doc = Some("/repo/docs/a.md");
    let out = link.update(ask("see src/a.rs:3 here", 6, doc, NoLink::Write), here(doc));
    let [Out::Asked, Out::Do(Cmd::Find { or, ask, .. })] = &out[..] else {
        panic!("a search: {out:?}")
    };
    assert_eq!(*or, NoLink::Write);
    let dirs: Vec<PathBuf> = vec!["/repo/docs".into(), "/repo".into()];
    assert_eq!(ask.dirs, dirs);
    assert_eq!(ask.notes, PathBuf::from("/notes"));
    assert_eq!(ask.doc.as_deref(), Some(Path::new("/repo/docs/a.md")));
    assert!(
        matches!(&ask.found[..], [found] if !found.is_empty()),
        "{:?}",
        ask.found
    );
}

// LINK-8: where no text has a candidate, nothing is asked: `enter` does what it did before.
#[test]
fn an_ask_without_a_candidate_asks_nothing() {
    let mut link = LinkOpen::default();
    assert_eq!(
        link.update(ask("plain words", 2, None, NoLink::Write), here(None)),
        []
    );
}

// LINK-5: a note link counts in markdown and in the transcript, not in a file of code, where
// `[[bin]]` is TOML.
#[test]
fn a_note_link_counts_in_markdown_and_not_in_code() {
    let mut link = LinkOpen::default();
    let code = Some("/repo/Cargo.toml");
    assert_eq!(
        link.update(ask("[[bin]]", 3, code, NoLink::Nothing), here(code)),
        []
    );
    let note = Some("/notes/a.md");
    let out = link.update(ask("[[bin]]", 3, note, NoLink::Nothing), here(note));
    assert!(matches!(&out[..], [Out::Asked, Out::Do(_)]), "{out:?}");
    let out = link.update(ask("[[bin]]", 3, None, NoLink::Nothing), here(None));
    assert!(
        matches!(&out[..], [Out::Cancel(_), Out::Asked, Out::Do(_)]),
        "{out:?}"
    );
}

// TICKET-6, TICKET-1 (B4A-2): a new search cancels the one that waits, and only the answer of the
// new one counts.
#[test]
fn a_new_search_of_a_link_cancels_the_one_that_waits() {
    let mut link = LinkOpen::default();
    let first = asked(&link.update(ask("src/a.rs", 2, None, NoLink::Nothing), here(None)));
    let out = link.update(ask("src/b.rs", 2, None, NoLink::Nothing), here(None));
    assert!(
        matches!(out.first(), Some(Out::Cancel(t)) if *t == first),
        "{out:?}"
    );
    let second = asked(&out);
    let file = || Some(Opening::File("/repo/src/b.rs".into(), Some(3)));
    assert_eq!(found(&mut link, first, file(), here(None)), []);
    let opens = [Out::File("/repo/src/b.rs".into(), Some(3))];
    assert_eq!(found(&mut link, second, file(), here(None)), opens);
    assert_eq!(found(&mut link, second, file(), here(None)), [], "once");
}

// LINK-8, TICKET-1: an answer that comes when the user went to another document or agent session
// opens nothing.
#[test]
fn an_answer_after_the_user_went_elsewhere_opens_nothing() {
    let mut link = LinkOpen::default();
    let doc = Some("/repo/a.md");
    let ticket = asked(&link.update(ask("src/a.rs", 2, doc, NoLink::Nothing), here(doc)));
    let url = || Some(Opening::Url("https://example.com".into()));
    assert_eq!(
        found(&mut link, ticket, url(), here(Some("/repo/b.md"))),
        []
    );
    let ticket = asked(&link.update(ask("src/a.rs", 2, doc, NoLink::Nothing), here(doc)));
    assert_eq!(
        found(&mut link, ticket, url(), (1, doc.map(PathBuf::from))),
        []
    );
}

// LINK-2, LINK-4, LINK-11, LINK-8: the answer tells the parent what opens: a file at its line, a
// web address for the program of the system, a target that is not found, or no link, where the
// key does what it did before.
#[test]
fn the_answer_tells_what_the_link_opens() {
    let answer = |opening: Option<Opening>| {
        let mut link = LinkOpen::default();
        let ticket = asked(&link.update(ask("src/a.rs", 2, None, NoLink::Write), here(None)));
        found(&mut link, ticket, opening, here(None))
    };
    let file = answer(Some(Opening::File("/repo/a.rs".into(), None)));
    assert_eq!(file, [Out::File("/repo/a.rs".into(), None)]);
    let url = answer(Some(Opening::Url("https://example.com/x".into())));
    assert_eq!(url, [Out::Do(Cmd::Open("https://example.com/x".into()))]);
    let missing = answer(Some(Opening::Missing("[[gone]]".into())));
    assert_eq!(missing, [Out::Flash("[[gone]] is not found".into())]);
    assert_eq!(answer(None), [Out::NoLink(NoLink::Write)]);
}

// LINK-12: the failure of the program that opens a web address is said; its success says nothing.
#[test]
fn the_failure_of_the_program_is_said() {
    let mut link = LinkOpen::default();
    let target = "https://example.com/x".to_string();
    let failed = Msg::News(News::Opened {
        target: target.clone(),
        failure: Some("no program".into()),
    });
    let said = [Out::Flash(
        "could not open https://example.com/x: no program".into(),
    )];
    assert_eq!(link.update(failed, here(None)), said);
    let opened = Msg::News(News::Opened {
        target,
        failure: None,
    });
    assert_eq!(link.update(opened, here(None)), []);
}
