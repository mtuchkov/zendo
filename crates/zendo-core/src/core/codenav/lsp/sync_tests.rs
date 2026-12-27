//! The documents of the servers and their requests in the core (LSP-17, TICKET-1, TICKET-6).
use super::super::tests::{
    active, at, checkout, event, failed, found, key, lsp, reading, ready, seen, sent,
};
use super::{Answer, Held, Lsp, LspCmd, Other, Out, PathBuf, Want, client};
use crate::core::codenav::lsp::msgs::Msg;
use crate::core::codenav::lsp::msgs::Seen;
use crate::core::shared::lsp::client::Kind;

fn main_rs() -> PathBuf {
    checkout(0).join("src/main.rs")
}

/// A step at `secs` in checkout 0 that holds `main.rs` at `version`, with the text when the
/// servers want it.
fn step(l: &mut Lsp, secs: u64, version: Option<u64>) -> Vec<Out> {
    step_on(l, secs, version.map(|v| (main_rs(), v)))
}

/// A step at `secs` in checkout 0 that holds `held`, a file at its version.
fn step_on(l: &mut Lsp, secs: u64, held: Option<(PathBuf, u64)>) -> Vec<Out> {
    let held = held.map(|(path, version)| Held {
        text: l
            .wants_text(&path, version)
            .then(|| format!("text {version}")),
        path,
        version,
    });
    l.update(Msg::Follow(Seen {
        held,
        ..seen(secs, Some(0))
    }))
}

fn ready_rust() -> Lsp {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust", "toy"]);
    ready(&mut l, &key(0, "rust"));
    l
}

// LSP-17: the server gets the text of zendo of the file that shows, and each new version of it,
// as in write mode; the same version goes once.
#[test]
fn a_shown_file_opens_with_the_text_of_zendo_and_changes_with_it() {
    let mut l = ready_rust();
    let out = step(&mut l, 1, Some(4));
    assert_eq!(
        sent(&out),
        [client::Cmd::Open {
            path: main_rs(),
            text: "text 4".into()
        }]
    );
    assert!(!l.wants_text(&main_rs(), 4), "the server has this version");
    assert!(step(&mut l, 2, Some(4)).is_empty());
    let out = step(&mut l, 3, Some(5));
    assert_eq!(
        sent(&out),
        [client::Cmd::Change {
            path: main_rs(),
            text: "text 5".into()
        }]
    );
}

// LSP-17: the server has only the document of the note pane: a document that the note pane holds
// no more closes, so that the server reads a change of its file on disk; a file of no language, or
// of a server that did not start, is not given.
#[test]
fn a_file_that_the_note_pane_holds_no_more_closes() {
    let mut l = ready_rust();
    step(&mut l, 1, Some(1));
    let other = checkout(0).join("src/other.rs");
    let out = step_on(&mut l, 2, Some((other.clone(), 7)));
    assert_eq!(
        sent(&out),
        [
            client::Cmd::Close { path: main_rs() },
            client::Cmd::Open {
                path: other.clone(),
                text: "text 7".into()
            }
        ]
    );
    let out = step(&mut l, 3, None);
    assert_eq!(sent(&out), [client::Cmd::Close { path: other }]);
    assert!(!l.wants_text(&checkout(0).join("a.md"), 1), "no language");
    assert!(
        !l.wants_text(&checkout(0).join("a.toy"), 1),
        "the server of toy has not answered yet"
    );
}

// LSP-16, LSP-17: a new start of the server gets the documents again, after its first event.
#[test]
fn a_new_start_gets_the_documents_again() {
    let mut l = ready_rust();
    step(&mut l, 1, Some(1));
    event(&mut l, &key(0, "rust"), failed(), 2);
    assert!(
        sent(&step(&mut l, 2, Some(1))).is_empty(),
        "the new start has no event yet"
    );
    ready(&mut l, &key(0, "rust"));
    let out = step(&mut l, 3, Some(1));
    assert_eq!(
        sent(&out),
        [client::Cmd::Open {
            path: main_rs(),
            text: "text 1".into()
        }]
    );
}

// TICKET-1, TICKET-2: a request goes to the server of its file with a ticket, and the answer of the
// latest request of its kind goes to the parent with its kind.
#[test]
fn a_request_goes_to_the_server_of_its_file_and_its_answer_goes_to_the_parent() {
    let mut l = ready_rust();
    let out = l.update(Msg::Ask {
        kind: Kind::Definition,
        path: main_rs(),
        line: 3,
        column: 7,
        at: at(1),
    });
    let [
        client::Cmd::Ask {
            ticket,
            kind: Kind::Definition,
            line: 3,
            column: 7,
            ..
        },
    ] = sent(&out)[..]
    else {
        panic!("{out:?}")
    };
    assert!(l.waiting(Want::Places));
    let answer = Answer::Places(Vec::new());
    let out = event(
        &mut l,
        &key(0, "rust"),
        client::Event::Answer {
            ticket,
            answer: answer.clone(),
        },
        2,
    );
    assert_eq!(out, [Out::Answered(Want::Places, answer)]);
    let hover = l.update(Msg::Ask {
        kind: Kind::Hover,
        path: main_rs(),
        line: 0,
        column: 0,
        at: at(3),
    });
    assert!(
        matches!(sent(&hover)[..], [client::Cmd::Ask { ticket: t, .. }] if t != ticket),
        "each kind has its own tickets"
    );
}

// TICKET-6, NAV-7: a new request cancels the one of the same kind that waits; a late answer to
// it does not count (TICKET-3).
#[test]
fn a_new_request_cancels_the_one_that_waits() {
    let mut l = ready_rust();
    let first = sent(&l.update(Msg::Ask {
        kind: Kind::Definition,
        path: main_rs(),
        line: 0,
        column: 0,
        at: at(1),
    }));
    let [client::Cmd::Ask { ticket: one, .. }] = first[..] else {
        panic!()
    };
    let second = sent(&l.update(Msg::Ask {
        kind: Kind::References,
        path: main_rs(),
        line: 0,
        column: 0,
        at: at(2),
    }));
    assert!(
        matches!(&second[..], [client::Cmd::Cancel { ticket }, client::Cmd::Ask { .. }] if *ticket == one),
        "{second:?}"
    );
    let late = event(
        &mut l,
        &key(0, "rust"),
        client::Event::Answer {
            ticket: one,
            answer: Answer::Places(Vec::new()),
        },
        3,
    );
    assert!(late.is_empty() && l.waiting(Want::Places));
}

// LSP-4: no request goes to a server that does not run, nor for a file of no language.
#[test]
fn no_request_without_a_server_that_runs() {
    let mut l = ready_rust();
    assert!(
        l.update(Msg::Ask {
            kind: Kind::Definition,
            path: checkout(0).join("a.toy"),
            line: 0,
            column: 0,
            at: at(1)
        })
        .is_empty()
    );
    assert!(
        l.update(Msg::Ask {
            kind: Kind::Definition,
            path: checkout(0).join("a.md"),
            line: 0,
            column: 0,
            at: at(1)
        })
        .is_empty()
    );
    event(&mut l, &key(0, "rust"), failed(), 2);
    assert!(
        l.update(Msg::Ask {
            kind: Kind::Definition,
            path: main_rs(),
            line: 0,
            column: 0,
            at: at(3)
        })
        .is_empty()
    );
    assert!(!l.waiting(Want::Places));
}

// LSP-17: the held document is open only on its own server: when the server of the held file
// changes, as when the worktree that holds it gets its server, the server before closes it.
#[test]
fn the_held_document_moves_to_its_new_server() {
    let wt = checkout(1).join("src/a.rs");
    let mut l = ready_rust();
    let mut all = Vec::new();
    let mut step = |l: &mut Lsp, secs: u64, active: usize| {
        let held = Held {
            path: wt.clone(),
            version: 1,
            text: l.wants_text(&wt, 1).then(|| "text".to_string()),
        };
        let out = l.update(Msg::Follow(Seen {
            held: Some(held),
            ..seen(secs, Some(active))
        }));
        all.extend(out.into_iter().filter_map(|o| {
            if let Out::Do(LspCmd::Send(run, cmd)) = o {
                Some((run.key, cmd))
            } else {
                None
            }
        }));
    };
    step(&mut l, 1, 0);
    step(&mut l, 2, 1);
    found(&mut l, 1, &["rust"]);
    step(&mut l, 2, 1);
    ready(&mut l, &key(1, "rust"));
    step(&mut l, 3, 1);
    let open = client::Cmd::Open {
        path: wt.clone(),
        text: "text".into(),
    };
    assert_eq!(
        all,
        [
            (key(0, "rust"), open.clone()),
            (key(0, "rust"), client::Cmd::Close { path: wt.clone() }),
            (key(1, "rust"), open)
        ]
    );
}

// NAV-7: a cancel of the kind that waits tells its server, and a late answer to it does not count;
// a cancel with no request that waits sends nothing.
#[test]
fn a_cancel_drops_the_request_that_waits() {
    let mut l = ready_rust();
    let asked = sent(&l.update(Msg::Ask {
        kind: Kind::Definition,
        path: main_rs(),
        line: 0,
        column: 0,
        at: at(1),
    }));
    let [client::Cmd::Ask { ticket, .. }] = asked[..] else {
        panic!()
    };
    assert_eq!(
        sent(&l.update(Msg::Cancel(Want::Places))),
        [client::Cmd::Cancel { ticket }]
    );
    assert!(!l.waiting(Want::Places));
    let late = event(
        &mut l,
        &key(0, "rust"),
        client::Event::Answer {
            ticket,
            answer: Answer::Places(Vec::new()),
        },
        2,
    );
    assert!(late.is_empty());
    assert!(l.update(Msg::Cancel(Want::Places)).is_empty());
}

// NAV-1, LSP-3: navigation in a file asks its server only while the server runs and took its first
// event: not for a file of no language, nor before the start or after a failure.
#[test]
fn a_file_is_served_while_its_server_runs() {
    let mut l = ready_rust();
    assert!(l.serves(&main_rs()));
    assert!(!l.serves(&checkout(0).join("a.md")), "no language");
    assert!(
        !l.serves(&checkout(0).join("a.toy")),
        "the server of toy has not answered yet"
    );
    event(&mut l, &key(0, "rust"), failed(), 2);
    assert!(!l.serves(&main_rs()), "a failed server");
}

// FILES-120, TICKET-2: the semantic tokens of a file, the places of its comments of documentation,
// are a request of their own kind: it cancels no request of another kind, and its answer goes to
// the parent with its own kind.
#[test]
fn the_tokens_of_a_file_are_a_request_of_their_own_kind() {
    let mut l = ready_rust();
    l.update(Msg::Ask {
        kind: Kind::Definition,
        path: main_rs(),
        line: 0,
        column: 0,
        at: at(1),
    });
    let out = l.update(Msg::Other {
        path: main_rs(),
        other: Other::Tokens,
        at: at(2),
    });
    let [client::Cmd::Tokens { ticket, ref path }] = sent(&out)[..] else {
        panic!("{out:?}")
    };
    assert_eq!(path, &main_rs());
    assert!(l.waiting(Want::Places) && l.waiting(Want::Tokens));
    let answer = Answer::Comments(Vec::new());
    let out = event(
        &mut l,
        &key(0, "rust"),
        client::Event::Answer {
            ticket,
            answer: answer.clone(),
        },
        3,
    );
    assert_eq!(out, [Out::Answered(Want::Tokens, answer)]);
    assert!(l.waiting(Want::Places));
}

// NAV-24, NAV-1: a request that goes tells the parent so, with the name of its server while the
// server is in its first indexing, so the flash line can say that the place opens when it answers;
// a request that does not go tells nothing.
#[test]
fn a_request_that_goes_names_the_server_that_indexes() {
    let mut l = ready_rust();
    let ask = |l: &mut Lsp, path: PathBuf| {
        l.update(Msg::Ask {
            kind: Kind::Definition,
            path,
            line: 0,
            column: 0,
            at: at(1),
        })
    };
    let asked = |out: &[Out]| {
        out.iter()
            .filter_map(|o| {
                if let Out::Asked { indexing } = o {
                    Some(indexing.clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        asked(&ask(&mut l, main_rs())),
        [None],
        "the server reads no code"
    );
    event(&mut l, &key(0, "rust"), reading(10), 2);
    assert_eq!(
        asked(&ask(&mut l, main_rs())),
        [Some("rust-analyzer".to_string())],
        "the first indexing"
    );
    let calls = Other::Symbols {
        query: "a".into(),
        deps: false,
    };
    assert_eq!(
        asked(&l.update(Msg::Other {
            path: main_rs(),
            other: calls,
            at: at(3)
        })),
        [Some("rust-analyzer".to_string())]
    );
    assert!(
        asked(&ask(&mut l, checkout(0).join("a.toy"))).is_empty(),
        "the server of toy took no event"
    );
}

// NAV-15, COMP-8: the servers decide whether a hover asks: only the server of the file that reads
// no code takes it; while it is in its first indexing, the hover sends nothing and tells nothing,
// and a request of another kind still goes.
#[test]
fn a_hover_asks_only_a_server_that_reads_no_code() {
    let mut l = ready_rust();
    let hover = |l: &mut Lsp, kind: Kind, secs: u64| {
        l.update(Msg::Ask {
            kind,
            path: main_rs(),
            line: 0,
            column: 0,
            at: at(secs),
        })
    };
    let out = hover(&mut l, Kind::Hover, 1);
    assert!(
        matches!(
            sent(&out)[..],
            [client::Cmd::Ask {
                kind: Kind::Hover,
                ..
            }]
        ),
        "the server reads no code: {out:?}"
    );
    assert!(out.contains(&Out::Asked { indexing: None }));
    event(&mut l, &key(0, "rust"), reading(10), 2);
    assert_eq!(hover(&mut l, Kind::Hover, 3), [], "the first indexing");
    assert!(l.waiting(Want::Hover), "the hover that went still waits");
    let places = hover(&mut l, Kind::Definition, 4);
    assert!(
        places.contains(&Out::Asked {
            indexing: Some("rust-analyzer".to_string())
        }),
        "another kind goes: {places:?}"
    );
}
