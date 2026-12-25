//! The search of a link alone (COMP-4; docs/zendo/panes/links.md).
use super::{
    Cmd, CodeLine, Here, LinkOpen, Msg, News, NoLink, Opening, Out, Path, PathBuf, Target, Ticket,
};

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
        code: None,
    }
}

/// The line 3 of the code file `/repo/src/a.rs`, with the ask for the highlight of its run.
fn line_3() -> CodeLine {
    CodeLine {
        lang: "rs".into(),
        every: true,
        line: 3,
        hashes: vec![7],
    }
}

/// The ask of the link at the char `col` of `text`, the line 3 of the code file `/repo/src/a.rs`,
/// whose highlight the parent gives (LINK-5).
fn ask_in_code(text: &str, col: usize, or: NoLink) -> Msg {
    Msg::Ask {
        texts: vec![(text.to_string(), col)],
        doc: Some("/repo/src/a.rs".into()),
        checkout: "/repo".into(),
        notes: "/notes".into(),
        or,
        code: Some(line_3()),
    }
}

/// The user on the code file `/repo/src/a.rs`.
fn in_code() -> Here {
    here(Some("/repo/src/a.rs"))
}

/// The ticket of the ask for the comments of the line that an ask started.
fn comments_asked(out: &[Out]) -> Ticket {
    let [Out::Asked, Out::Do(Cmd::Comments { ticket, code })] = out else {
        panic!("an ask for the comments of the line: {out:?}")
    };
    assert_eq!(*code, line_3());
    *ticket
}

/// The answer of the runtime with the chars of the comments of the line, each from and to, while
/// the user is `there`.
fn comments(
    link: &mut LinkOpen,
    ticket: Ticket,
    spans: &[(usize, usize)],
    there: Here,
) -> Vec<Out> {
    let news = News::Comments {
        ticket,
        spans: spans.iter().map(|&(from, to)| from..to).collect(),
    };
    link.update(Msg::News(news), there)
}

/// The targets of the candidates of a search of a link.
fn targets(out: &[Out]) -> Vec<Target> {
    let [Out::Do(Cmd::Find { ask, .. })] = out else {
        panic!("a search of the link: {out:?}")
    };
    ask.found
        .iter()
        .flatten()
        .map(|f| f.target.clone())
        .collect()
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

// LINK-5: a note link counts in markdown and in the transcript, with no ask for comments, also
// where the parent gives a highlight.
#[test]
fn a_note_link_counts_in_markdown_and_in_the_transcript() {
    let mut link = LinkOpen::default();
    let note = Some("/notes/a.md");
    let out = link.update(ask("[[bin]]", 3, note, NoLink::Nothing), here(note));
    assert!(
        matches!(&out[..], [Out::Asked, Out::Do(Cmd::Find { .. })]),
        "{out:?}"
    );
    let out = link.update(ask("[[bin]]", 3, None, NoLink::Nothing), here(None));
    assert!(
        matches!(
            &out[..],
            [Out::Cancel(_), Out::Asked, Out::Do(Cmd::Find { .. })]
        ),
        "{out:?}"
    );
    let mut link = LinkOpen::default();
    let Msg::Ask {
        texts,
        checkout,
        notes,
        or,
        code,
        ..
    } = ask_in_code("[[bin]]", 3, NoLink::Nothing)
    else {
        unreachable!()
    };
    let doc = note.map(PathBuf::from);
    let msg = Msg::Ask {
        texts,
        doc,
        checkout,
        notes,
        or,
        code,
    };
    let out = link.update(msg, here(note));
    assert_eq!(targets(&out[1..]), [Target::Note("bin".into())]);
}

// LINK-5: in a code file, a note link in a comment counts: the search asks for the comments of
// the line, and then for the target of the note link.
#[test]
fn a_note_link_in_a_comment_of_code_counts() {
    let mut link = LinkOpen::default();
    let text = "let x = 1; // see [[other]]";
    let ticket = comments_asked(&link.update(ask_in_code(text, 21, NoLink::Write), in_code()));
    let out = comments(&mut link, ticket, &[(11, 27)], in_code());
    assert_eq!(targets(&out), [Target::Note("other".into())]);
    let [Out::Do(Cmd::Find { or, .. })] = &out[..] else {
        unreachable!()
    };
    assert_eq!(*or, NoLink::Write);
}

// LINK-5: in a code file, a note link in a string or in code is no link: the key does what it did
// before.
#[test]
fn a_note_link_outside_a_comment_of_code_is_no_link() {
    let mut link = LinkOpen::default();
    let text = "let s = \"[[other]]\"; // x";
    let ticket = comments_asked(&link.update(ask_in_code(text, 12, NoLink::Write), in_code()));
    let out = comments(&mut link, ticket, &[(21, 25)], in_code());
    assert_eq!(out, [Out::NoLink(NoLink::Write)]);
    let half = "[[other]] // x";
    let ticket = comments_asked(&link.update(ask_in_code(half, 3, NoLink::Nothing), in_code()));
    assert_eq!(
        comments(&mut link, ticket, &[(5, 14)], in_code()),
        [Out::NoLink(NoLink::Nothing)]
    );
}

// LINK-5: without the highlight of the line, no note link of code counts, as before: where the
// parent has no highlight, and where the cache of the runtime has no kinds of the line yet.
// `[[bin]]` of TOML is no note link.
#[test]
fn a_note_link_in_code_without_its_highlight_is_no_link() {
    let mut link = LinkOpen::default();
    let code = Some("/repo/Cargo.toml");
    assert_eq!(
        link.update(ask("[[bin]]", 3, code, NoLink::Nothing), here(code)),
        []
    );
    let ticket =
        comments_asked(&link.update(ask_in_code("// [[bin]]", 5, NoLink::Write), in_code()));
    assert_eq!(
        comments(&mut link, ticket, &[], in_code()),
        [Out::NoLink(NoLink::Write)]
    );
}

// LINK-5: a path and a web address in code count as before, with no ask for comments; a path in
// the brackets of a note link outside a comment stays a link.
#[test]
fn a_path_and_a_web_address_in_code_need_no_comments() {
    let mut link = LinkOpen::default();
    let out = link.update(
        ask_in_code("see src/a.rs:3 here", 6, NoLink::Write),
        in_code(),
    );
    assert!(
        matches!(&out[..], [Out::Asked, Out::Do(Cmd::Find { .. })]),
        "{out:?}"
    );
    let out = link.update(
        ask_in_code("// https://example.com/x", 8, NoLink::Write),
        in_code(),
    );
    assert_eq!(
        targets(&out[2..]),
        [Target::Url("https://example.com/x".into())]
    );
    let text = "let s = \"[[src/a.rs]]\";";
    let ticket = comments_asked(&link.update(ask_in_code(text, 13, NoLink::Write), in_code())[1..]);
    let found = targets(&comments(&mut link, ticket, &[], in_code()));
    assert!(
        !found.is_empty() && found.iter().all(|t| matches!(t, Target::Path { .. })),
        "{found:?}"
    );
}

// LINK-5, TICKET-1: the comments of an older ask, or ones that come when the user went elsewhere,
// ask for nothing.
#[test]
fn late_comments_ask_for_nothing() {
    let mut link = LinkOpen::default();
    let text = "// see [[other]]";
    let first = comments_asked(&link.update(ask_in_code(text, 10, NoLink::Nothing), in_code()));
    let second =
        comments_asked(&link.update(ask_in_code(text, 10, NoLink::Nothing), in_code())[1..]);
    assert_eq!(comments(&mut link, first, &[(0, 16)], in_code()), []);
    assert_eq!(
        comments(&mut link, second, &[(0, 16)], here(Some("/repo/b.rs"))),
        []
    );
    assert_eq!(
        comments(&mut link, second, &[(0, 16)], in_code()),
        [],
        "once"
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
