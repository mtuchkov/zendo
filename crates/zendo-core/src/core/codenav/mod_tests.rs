//! The tests of the code group (COMP-4): each gives the group a message and checks its outs and
//! what it shows, with no other component. Each moved route between the servers and navigation
//! has its test (COMP-8).
use super::{Cmd, CodeNav, Msg, Out, Sub};
use crate::core::codenav::lsp::{Looked, LspCmd, News, Run};
use crate::core::codenav::nav;
use crate::core::codenav::nav::hover::PAUSE;
use crate::core::codenav::nav::occ::REST;
use crate::core::shared::Focus;
use crate::core::shared::lsp::client::{
    self, Access, Answer, Event, Kind, Occurrence, Place, Symbol,
};
use crate::core::shared::lsp::{Language, Listed};
use crate::core::shared::nav::{At, Here, Mark, Name, Spot};
use crate::core::times;
use crate::testing::call_item;
use crate::text::ink::Row;
use std::path::{Path, PathBuf};
use std::time::Instant;

const ROOT: &str = "/r";
const FILE: &str = "/r/src/main.rs";

/// The user is in the document `doc` of the note pane, in read mode.
fn spot(doc: &str) -> Spot {
    Spot {
        session: 0,
        doc: Some(PathBuf::from(doc)),
        writes: false,
        float: false,
        find: false,
        focus: Focus::Note,
        version: None,
    }
}

fn here(doc: &str) -> Here {
    Here {
        spot: spot(doc),
        scroll: 0,
        width: 80,
    }
}

/// The start of the server of the group that runs.
fn run(code: &CodeNav) -> Run {
    let Sub::Server(wanted) = code.subs().remove(0);
    wanted.run
}

/// The group with the server of `rust` ready in the checkout `/r`, and the time of its start.
fn ready() -> (CodeNav, Instant) {
    let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    let lang = Language {
        name: "rust".into(),
        command: list(&["/usr/bin/rust-analyzer"]),
        extensions: list(&["rs"]),
        detect: list(&["Cargo.toml"]),
        on: list(&[ROOT]),
        ..Default::default()
    };
    let (mut code, t0, at) = (CodeNav::new(vec![lang]), times::now().instant, spot(FILE));
    let follow = || {
        Msg::servers(
            t0,
            true,
            PathBuf::from(ROOT),
            Some(PathBuf::from(ROOT)),
            None,
        )
    };
    code.update(follow(), t0, &at);
    let listed = vec![(
        "rust".to_string(),
        Listed {
            on: vec![PathBuf::from(ROOT)],
            off: Vec::new(),
        },
    )];
    let looked = Looked {
        main: Some(PathBuf::from(ROOT)),
        listed,
        has: list(&["rust"]),
    };
    code.update(
        Msg::News(News::Found {
            checkout: PathBuf::from(ROOT),
            looked,
        }),
        t0,
        &at,
    );
    code.update(follow(), t0, &at);
    let ready = Event::Ready {
        encoding: Default::default(),
    };
    code.update(Msg::News(News::Event(run(&code), ready)), t0, &at);
    assert!(
        code.ready(Path::new(FILE)),
        "the server of the file is ready"
    );
    (code, t0)
}

/// The commands for the server in `outs`.
fn sent(outs: &[Out]) -> Vec<client::Cmd> {
    let sent = |o: &Out| match o {
        Out::Ask(Cmd::Lsp(LspCmd::Send(_, c))) => Some(c.clone()),
        _ => None,
    };
    outs.iter().filter_map(sent).collect()
}

/// The ticket of the request in `outs`.
fn ticket(outs: &[Out]) -> u64 {
    let of = |c: &client::Cmd| match c {
        client::Cmd::Ask { ticket, .. }
        | client::Cmd::Tokens { ticket, .. }
        | client::Cmd::Calls { ticket, .. } => Some(*ticket),
        _ => None,
    };
    sent(outs).iter().find_map(of).expect("a request went")
}

/// The server answers the request `ticket` at `t`, while the user is `at`.
fn answer(code: &mut CodeNav, (ticket, answer): (u64, Answer), t: Instant, at: &Spot) -> Vec<Out> {
    let event = Event::Answer { ticket, answer };
    code.update(Msg::News(News::Event(run(code), event)), t, at)
}

/// Ask the definition of `x` at the line 1, char 4 of the file.
fn ask(code: &mut CodeNav, t: Instant) -> Vec<Out> {
    code.update(
        Msg::ask(Kind::Definition, PathBuf::from(FILE), (1, 4), t, "x".into()),
        t,
        &spot(FILE),
    )
}

// NAV-7, COMP-8: the request of navigation that waits and is not wanted any more ends at its
// server: on a cancel, and when the user goes elsewhere; with none that waits, nothing goes.
#[test]
fn a_request_that_is_not_wanted_any_more_ends_at_its_server() {
    let (mut code, t0) = ready();
    let outs = ask(&mut code, t0);
    assert!(outs.contains(&Out::Asked { indexing: None }), "{outs:?}");
    let sent_ask = client::Cmd::Ask {
        ticket: ticket(&outs),
        kind: Kind::Definition,
        path: PathBuf::from(FILE),
        line: 1,
        column: 4,
    };
    assert_eq!(sent(&outs), [sent_ask]);
    assert_eq!(code.waits(), Some(Kind::Definition));
    let cancel = client::Cmd::Cancel {
        ticket: ticket(&outs),
    };
    let outs = code.update(Msg::cancel(), t0, &spot(FILE));
    assert_eq!(
        (sent(&outs), outs.last()),
        (vec![cancel], Some(&Out::Cancelled))
    );
    assert_eq!(
        code.update(Msg::cancel(), t0, &spot(FILE)),
        [],
        "none waits"
    );
    let outs = ask(&mut code, t0);
    let cancel = client::Cmd::Cancel {
        ticket: ticket(&outs),
    };
    let outs = code.update(Msg::follow(), t0, &spot("/r/src/b.rs"));
    assert_eq!(sent(&outs), [cancel], "the user went to another document");
    assert_eq!(code.waits(), None);
}

// NAV-6, NAV-7, COMP-8: the answer of the request of navigation goes to the root with its kind and
// its name while the user is where it was asked; elsewhere it is dropped quietly.
#[test]
fn the_answer_of_a_request_goes_out_where_the_user_asked_it() {
    let (mut code, t0) = ready();
    let place = Place {
        path: PathBuf::from("/r/src/lib.rs"),
        line: 3,
        column: 2,
        text: "struct X;".into(),
    };
    let found = Answer::Places(vec![place]);
    let t = ticket(&ask(&mut code, t0));
    let outs = answer(&mut code, (t, found.clone()), t0, &spot(FILE));
    assert_eq!(
        outs,
        [Out::Places {
            kind: Kind::Definition,
            name: "x".into(),
            answer: found.clone()
        }]
    );
    assert_eq!(code.waits(), None, "the request waits no more");
    let t = ticket(&ask(&mut code, t0));
    assert_eq!(
        answer(&mut code, (t, found), t0, &spot("/r/src/b.rs")),
        [],
        "the user left"
    );
}

// NAV-11, NAV-14, NAV-15, COMP-8: a pause of the pointer on a name asks its hover at the server
// of the document; the answer goes to the root to lay, comes back and shows; a close while the
// request waits ends it at its server.
#[test]
fn a_pause_on_a_name_asks_its_hover_at_the_server() {
    let (mut code, t0) = ready();
    let name = Name {
        line: 2,
        from: 4,
        to: 9,
        row: 2,
        x: 4,
    };
    let moved = Msg::moved(Some((name.clone(), 5)), false, t0, here(FILE));
    assert_eq!(code.update(moved, t0, &spot(FILE)), []);
    let outs = code.update(Msg::due(t0 + PAUSE), t0 + PAUSE, &spot(FILE));
    let asked = client::Cmd::Ask {
        ticket: ticket(&outs),
        kind: Kind::Hover,
        path: PathBuf::from(FILE),
        line: 2,
        column: 5,
    };
    assert_eq!(sent(&outs), [asked]);
    let outs = answer(
        &mut code,
        (ticket(&outs), Answer::Hover(Some("fn f()".into()))),
        t0 + PAUSE,
        &spot(FILE),
    );
    assert_eq!(outs, [Out::Hovered(Some("fn f()".into()))]);
    let laid = Some((vec![Row::default(); 2], 6));
    assert_eq!(
        code.update(Msg::hovered(laid, here(FILE)), t0 + PAUSE, &spot(FILE)),
        []
    );
    assert_eq!(
        code.view(None).hover.map(|h| (h.row, h.x, h.width)),
        Some((2, 4, 6)),
        "the hover shows"
    );
    let outs = code.update(
        Msg::hover(PathBuf::from(FILE), (2, 5), t0, name, here(FILE)),
        t0,
        &spot(FILE),
    );
    let cancel = client::Cmd::Cancel {
        ticket: ticket(&outs),
    };
    let outs = code.update(Msg::close_hover(), t0, &spot(FILE));
    assert_eq!(
        (sent(&outs), outs.last()),
        (vec![cancel], Some(&Out::HoverClosed)),
        "the hover went, and its request"
    );
}

// NAV-28, NAV-31, COMP-8: the rest of the cursor on a name asks its occurrences at the server of
// the document once it is over, and the answer marks each other occurrence in the text.
#[test]
fn the_rest_of_the_cursor_asks_the_occurrences_and_their_answer_marks_the_text() {
    let (mut code, t0) = ready();
    let seen = Some((PathBuf::from(FILE), 1, false, (2, 5)));
    assert_eq!(
        code.update(Msg::seen(seen.clone(), t0, true), t0, &spot(FILE)),
        [Out::Look]
    );
    let on = At {
        doc: PathBuf::from(FILE),
        version: 1,
        line: 2,
        from: 4,
        to: 9,
    };
    assert_eq!(
        code.update(
            Msg::looked(seen.clone(), Some(on), t0, true),
            t0,
            &spot(FILE)
        ),
        []
    );
    assert_eq!(code.occ_due_at(Some(Path::new(FILE))), Some(t0 + REST));
    let outs = code.update(Msg::seen(seen, t0 + REST, true), t0 + REST, &spot(FILE));
    let asked = client::Cmd::Ask {
        ticket: ticket(&outs),
        kind: Kind::Highlights,
        path: PathBuf::from(FILE),
        line: 2,
        column: 4,
    };
    assert_eq!(sent(&outs), [asked]);
    let other = Occurrence {
        line: 7,
        from: 1,
        to: 6,
        access: Access::Write,
    };
    assert_eq!(
        answer(
            &mut code,
            (ticket(&outs), Answer::Occurrences(vec![other])),
            t0 + REST,
            &spot(FILE)
        ),
        []
    );
    let marks = code.view(Some((Path::new(FILE), 1))).marks;
    assert_eq!(
        marks,
        [Mark {
            line: 7,
            from: 1,
            to: 6,
            writes: true
        }]
    );
}

// FILES-119, FILES-120, COMP-8: the comments of a text whose places the document lacks are asked
// once at its server; their answer comes back with the text that the note pane holds, and its
// lines go to the document; while the server does not run, the comments show as they are.
#[test]
fn the_comments_ask_the_tokens_once_and_give_their_lines_to_the_document() {
    let (mut code, t0) = ready();
    let follow = || Msg::comments(Some((PathBuf::from(FILE), 1)), (true, true), None, false);
    let outs = code.update(follow(), t0, &spot(FILE));
    assert_eq!(
        sent(&outs),
        [client::Cmd::Tokens {
            ticket: ticket(&outs),
            path: PathBuf::from(FILE)
        }]
    );
    assert_eq!(
        sent(&code.update(follow(), t0, &spot(FILE))),
        [],
        "asked once"
    );
    let lines = vec![0..2, 5..6];
    let outs = answer(
        &mut code,
        (ticket(&outs), Answer::Comments(lines.clone())),
        t0,
        &spot(FILE),
    );
    assert_eq!(outs, [Out::Tokens(Some(lines.clone()))]);
    let outs = code.update(
        Msg::tokens(Some(lines.clone()), Some((PathBuf::from(FILE), 1))),
        t0,
        &spot(FILE),
    );
    assert_eq!(
        outs,
        [Out::Comments {
            path: PathBuf::from(FILE),
            version: Some(1),
            lines
        }]
    );
    let off = Msg::comments(
        Some((PathBuf::from(FILE), 1)),
        (false, false),
        Some(1),
        true,
    );
    let outs = code.update(off, t0, &spot(FILE));
    assert_eq!(
        outs,
        [Out::Comments {
            path: PathBuf::from(FILE),
            version: None,
            lines: Vec::new()
        }]
    );
}

// NAV-33, COMP-8: the callers of the name of the call where a call opened ask the next level of
// the calls at the server, from the function of that call; another name leaves it to the root.
#[test]
fn the_calls_of_the_name_of_a_call_ask_the_next_level() {
    let (mut code, t0) = ready();
    let item = call_item("open");
    let place = Place {
        path: PathBuf::from(FILE),
        line: 3,
        column: 4,
        text: "open();".into(),
    };
    let row = Symbol {
        kind: 'ƒ',
        name: "open".into(),
        container: String::new(),
        place,
        item: Some(item.clone()),
    };
    assert_eq!(code.update(Msg::landed(row), t0, &spot(FILE)), []);
    let outs = code.update(
        Msg::call(Kind::Callers, PathBuf::from(FILE), 3, (4, 8)),
        t0,
        &spot(FILE),
    );
    assert_eq!(
        sent(&outs),
        [client::Cmd::Calls {
            ticket: ticket(&outs),
            item,
            outgoing: false
        }]
    );
    assert_eq!(
        (outs.last(), code.waits()),
        (Some(&Out::Asked { indexing: None }), Some(Kind::Callers))
    );
    let outs = code.update(
        Msg::call(Kind::Callers, PathBuf::from(FILE), 3, (9, 12)),
        t0,
        &spot(FILE),
    );
    assert_eq!(outs, [Out::NoLevel], "another name of the line");
}

// COMP-8, SKILL §11: navigation gives `Counts` and `Call` only to the answer and to the calls,
// which the group sends itself; the same message from outside is a defect, not an out to drop.
// A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "only the group sends")]
fn an_answer_of_navigation_from_outside_the_group_is_a_defect() {
    let (mut code, t0) = ready();
    code.update(Msg::Nav(nav::Msg::Answer), t0, &spot(FILE));
}

// NAV-33, SKILL §11: `Msg::Call` carries the calls of a name, and no other message of navigation.
// A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "the calls of a name")]
fn a_call_with_another_message_of_navigation_is_a_defect() {
    let (mut code, t0) = ready();
    let call = Msg::Call {
        call: nav::Msg::Follow,
        kind: Kind::Callers,
    };
    code.update(call, t0, &spot(FILE));
}
