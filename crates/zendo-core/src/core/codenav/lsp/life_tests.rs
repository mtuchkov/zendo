//! The life of the servers in the core: when a server runs, its states, its new starts after a
//! failure, the idle stop and the limit (LSP-3, LSP-4, LSP-15, LSP-16, LSP-19, LSP-20, LSP-21).
use super::super::tests::{
    active, at, checkout, event, failed, follow, found, key, lang, lsp, reading, ready, run, seen,
    sent, state,
};
use super::{Answer, Key, Lsp, LspCmd, MEASURE_EVERY, Out, Run, Seen, State, client};
use crate::core::codenav::lsp::SETTLE;
use crate::core::codenav::lsp::Want;
use crate::core::codenav::lsp::Wanted;
use crate::core::codenav::lsp::msgs::Msg;
use crate::core::codenav::lsp::msgs::News;
use crate::core::shared::lsp::Language;
use crate::core::shared::lsp::client::Kind;
use crate::core::shared::lsp::client::LIMITS;
use crate::core::shared::lsp::client::{End, Event, Progress};
use crate::core::shared::lsp::shows::Shows;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn running_keys(l: &Lsp) -> Vec<Key> {
    l.running().into_iter().map(|w| w.run.key).collect()
}

// LSP-20: the active checkout gets a look for its languages; a language that is on and found
// there gets its server, with the program of its entry.
#[test]
fn a_server_starts_for_the_active_checkout_where_its_language_is_on() {
    let mut l = lsp();
    let out = follow(&mut l, 0, 0);
    assert!(
        matches!(&out[..], [Out::Do(LspCmd::Look { checkout: c, langs })] if *c == checkout(0) && langs.len() == 2),
        "{out:?}"
    );
    assert!(follow(&mut l, 1, 0).is_empty(), "one look for a checkout");
    found(&mut l, 0, &["rust"]);
    follow(&mut l, 1, 0);
    let wanted = l.running();
    assert_eq!(
        wanted,
        [Wanted {
            run: Run {
                key: key(0, "rust"),
                start: 1
            },
            command: vec!["/usr/bin/rust-analyzer".into(), "--log".into()],
            options: None,
            limits: LIMITS
        }]
    );
    assert_eq!(state(&l, &key(0, "rust")), &State::Starting);
}

// LSP-3, LSP-20: a language whose `on` list is empty can never be on, so the look leaves it out
// and the runtime looks for no file of it.
#[test]
fn the_look_leaves_out_a_language_with_no_folder_on() {
    let mut l = Lsp::of(vec![
        lang("rust", "rs"),
        Language {
            on: Vec::new(),
            ..lang("toy", "toy")
        },
    ]);
    let out = follow(&mut l, 0, 0);
    assert!(
        matches!(&out[..], [Out::Do(LspCmd::Look { langs, .. })] if langs.iter().map(|g| g.name.as_str()).eq(["rust"])),
        "{out:?}"
    );
}

// LSP-3: the look gives only the languages whose choice is on: none on, no server.
#[test]
fn no_server_starts_where_no_choice_is_on() {
    let mut l = lsp();
    active(&mut l, 0, 0, &[]);
    assert!(l.running().is_empty());
}

// LSP-19: in a location that is not trusted, no look and no server; nor in a checkout outside
// the repository of the run, which the trust of the run does not cover.
#[test]
fn no_look_and_no_server_without_the_trust() {
    let mut l = lsp();
    let out = l.update(Msg::Follow(Seen {
        allowed: false,
        ..seen(0, Some(0))
    }));
    assert!(out.is_empty(), "{out:?}");
    let out = l.update(Msg::Follow(Seen {
        active: Some(PathBuf::from("/elsewhere")),
        ..seen(0, None)
    }));
    assert!(out.is_empty(), "{out:?}");
    active(&mut l, 1, 0, &["rust"]);
    l.update(Msg::Follow(Seen {
        allowed: false,
        ..seen(2, Some(0))
    }));
    assert!(l.running().is_empty(), "the trust went: no server runs");
}

// LSP-20: before the start knows the checkout of the active agent session, nothing starts.
#[test]
fn no_server_before_the_start_knows_the_active_checkout() {
    let mut l = lsp();
    assert!(l.update(Msg::Follow(seen(0, None))).is_empty());
    assert!(l.running().is_empty());
}

// LSP-21: the choice of an agent session with another checkout starts its server; the server of
// the checkout before it runs on.
#[test]
fn choosing_a_session_starts_the_server_of_its_checkout() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust"]);
    active(&mut l, 1, 1, &["rust", "toy"]);
    assert_eq!(
        running_keys(&l),
        [key(0, "rust"), key(1, "rust"), key(1, "toy")]
    );
}

// NAV-4: a server is ready after its handshake, reads the code while a work of its progress is
// open, and is ready again when none is; an event of an earlier start does not count.
#[test]
fn the_events_of_a_server_move_its_state() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    assert_eq!(state(&l, &k), &State::Ready);
    event(&mut l, &k, reading(10), 5);
    event(&mut l, &k, reading(42), 6);
    assert_eq!(
        state(&l, &k),
        &State::Reading {
            title: Some("Indexing".into()),
            percent: Some(42),
            since: at(5)
        }
    );
    event(&mut l, &k, Event::Progress(Progress::default()), 7);
    assert_eq!(state(&l, &k), &State::Ready);
    let old = Run {
        key: k.clone(),
        start: 0,
    };
    l.update(Msg::News(News::Event(old, failed()), at(8)));
    assert_eq!(
        state(&l, &k),
        &State::Ready,
        "the event of an earlier start"
    );
}

// LSP-16, LSP-4: a server that ends starts again at once the first time, then one minute after
// each next failure; the flash line says it once.
#[test]
fn a_failed_server_starts_again_at_once_then_a_minute_later() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    let out = event(
        &mut l,
        &k,
        Event::Ended {
            reason: End::Missing("no rust-analyzer".into()),
        },
        10,
    );
    assert_eq!(
        out,
        [Out::Say(
            "rust-analyzer is missing, so code navigation of rust is off: no rust-analyzer".into()
        )]
    );
    assert_eq!(
        state(&l, &k),
        &State::Failed {
            reason: "no rust-analyzer".into(),
            next: at(10)
        }
    );
    follow(&mut l, 10, 0);
    assert_eq!(run(&l, &k).start, 2, "the first new start is at once");
    let out = event(&mut l, &k, failed(), 20);
    assert!(out.is_empty(), "said once: {out:?}");
    assert_eq!(
        state(&l, &k),
        &State::Failed {
            reason: "it ended".into(),
            next: at(80)
        }
    );
    follow(&mut l, 79, 0);
    assert!(l.running().is_empty(), "it waits a minute");
    follow(&mut l, 80, 0);
    assert_eq!(run(&l, &k).start, 3);
    event(&mut l, &k, failed(), 90);
    assert_eq!(
        state(&l, &k),
        &State::Failed {
            reason: "it ended".into(),
            next: at(150)
        },
        "each next failure waits a minute"
    );
}

// LSP-16: a request with no answer for 30 s stops its server, which counts as failed; the
// request gets a failed answer.
#[test]
fn a_request_with_no_answer_for_30_seconds_stops_the_server() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    l.update(Msg::Ask {
        kind: Kind::Definition,
        path: checkout(0).join("src/main.rs"),
        line: 1,
        column: 2,
        at: at(1),
    });
    assert!(sent(&follow(&mut l, 30, 0)).is_empty(), "29 s");
    let out = follow(&mut l, 31, 0);
    assert_eq!(sent(&out), [client::Cmd::Stop]);
    assert!(
        out.iter()
            .any(|o| matches!(o, Out::Answered(Want::Places, Answer::Failed(_)))),
        "{out:?}"
    );
    assert_eq!(
        (run(&l, &k).start, state(&l, &k)),
        (2, &State::Starting),
        "the first failure starts it again in the same step"
    );
}

// LSP-16: while the server tells its progress, it is alive: the wait of a request counts from its
// last event, so a server that reads the code is not stopped in a loop.
#[test]
fn an_event_of_the_server_restarts_the_wait_of_its_requests() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    l.update(Msg::Ask {
        kind: Kind::Definition,
        path: checkout(0).join("src/main.rs"),
        line: 1,
        column: 2,
        at: at(1),
    });
    event(&mut l, &k, reading(10), 20);
    assert!(
        sent(&follow(&mut l, 31, 0)).is_empty(),
        "the progress at 20 s"
    );
    assert_eq!(l.wake_at(at(31)), Some(at(50)));
    assert_eq!(sent(&follow(&mut l, 50, 0)), [client::Cmd::Stop]);
}

// LSP-16: an answer to another request does not keep a request alive: a request that the server
// dropped stops the server 30 s after it went.
#[test]
fn an_answer_to_another_request_does_not_extend_the_wait() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    l.update(Msg::Ask {
        kind: Kind::Definition,
        path: checkout(0).join("src/main.rs"),
        line: 0,
        column: 0,
        at: at(1),
    });
    l.update(Msg::Ask {
        kind: Kind::Hover,
        path: checkout(0).join("src/main.rs"),
        line: 0,
        column: 0,
        at: at(2),
    });
    event(
        &mut l,
        &k,
        Event::Answer {
            ticket: 1,
            answer: Answer::Hover(None),
        },
        20,
    );
    assert_eq!(sent(&follow(&mut l, 31, 0)), [client::Cmd::Stop]);
}

// LSP-16: the progress of a server that reads the code extends the wait of a request, at most to
// `MOST_WAIT` after the request (Design).
#[test]
fn a_request_waits_at_most_five_minutes() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    l.update(Msg::Ask {
        kind: Kind::Definition,
        path: checkout(0).join("src/main.rs"),
        line: 0,
        column: 0,
        at: at(1),
    });
    for secs in (20..=300).step_by(20) {
        event(&mut l, &k, reading(10), secs);
        assert!(sent(&follow(&mut l, secs, 0)).is_empty(), "{secs} s");
    }
    assert_eq!(l.wake_at(at(300)), Some(at(301)));
    assert_eq!(sent(&follow(&mut l, 301, 0)), [client::Cmd::Stop]);
}

// TICKET-2: each way that a server goes answers the request that waits for it: the trust goes,
// the server stops, the limit stops it.
#[test]
fn a_server_that_goes_answers_its_request() {
    let ask = |l: &mut Lsp| {
        drop(l.update(Msg::Ask {
            kind: Kind::Definition,
            path: checkout(0).join("src/main.rs"),
            line: 0,
            column: 0,
            at: at(1),
        }))
    };
    let start = || {
        let mut l = lsp();
        active(&mut l, 0, 0, &["rust"]);
        ready(&mut l, &key(0, "rust"));
        ask(&mut l);
        assert!(l.waiting(Want::Places));
        l
    };
    let mut l = start();
    let out = l.update(Msg::Follow(Seen {
        allowed: false,
        ..seen(2, Some(0))
    }));
    let failed = |out: &[Out]| {
        out.iter()
            .any(|o| matches!(o, Out::Answered(Want::Places, Answer::Failed(_))))
    };
    assert!(
        !l.waiting(Want::Places) && failed(&out),
        "the trust went: {out:?}"
    );
    let mut l = start();
    event(
        &mut l,
        &key(0, "rust"),
        Event::Ended {
            reason: End::Stopped,
        },
        2,
    );
    assert!(!l.waiting(Want::Places), "the server stopped");
    let mut l = start();
    let mut out = Vec::new();
    for n in 1..6 {
        out.extend(follow(&mut l, 1 + n as u64, n));
        found(&mut l, n, &["rust"]);
        out.extend(follow(&mut l, 1 + n as u64, n));
    }
    assert!(
        !l.running().iter().any(|w| w.run.key == key(0, "rust")) && !l.waiting(Want::Places),
        "the limit stopped it"
    );
    assert!(failed(&out), "{out:?}");
}

// LSP-15: a server of another checkout with no request for 10 minutes stops; the server of the
// active checkout runs on.
#[test]
fn a_server_of_another_checkout_stops_after_ten_minutes_with_no_request() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust"]);
    follow(&mut l, 100, 0);
    active(&mut l, 100, 1, &["rust"]);
    follow(&mut l, 699, 1);
    assert_eq!(running_keys(&l), [key(0, "rust"), key(1, "rust")]);
    follow(&mut l, 700, 1);
    assert_eq!(running_keys(&l), [key(1, "rust")]);
    follow(&mut l, 5000, 1);
    assert_eq!(
        running_keys(&l),
        [key(1, "rust")],
        "the active checkout keeps its server"
    );
}

/// The free memory of the machine that the runtime tells, in bytes.
fn memory(l: &mut Lsp, bytes: Option<u64>) {
    l.update(Msg::News(News::Memory(bytes), at(0)));
}

const GIB: u64 = 1 << 30;

// LSP-15: while memory is short, or unknown, at most five servers run: a new one stops the server
// of another checkout that was used the longest time ago; the servers of the active checkout stay.
#[test]
fn while_memory_is_short_at_most_five_servers_run_and_the_active_ones_stay() {
    for bytes in [None, Some(3 * GIB)] {
        let mut l = lsp();
        memory(&mut l, bytes);
        for n in 0..6 {
            active(&mut l, n as u64, n, &["rust"]);
        }
        let keys: BTreeSet<Key> = running_keys(&l).into_iter().collect();
        assert_eq!(keys, (1..6).map(|n| key(n, "rust")).collect(), "{bytes:?}");
    }
    let mut l = Lsp::of((0..6).map(|n| lang(&format!("l{n}"), "x")).collect());
    active(&mut l, 0, 0, &["l0", "l1", "l2", "l3", "l4", "l5"]);
    assert_eq!(
        l.running().len(),
        6,
        "the active checkout keeps each of its servers"
    );
}

// LSP-15: while the free memory is 4 GB or more, no server stops for want of requests and at most
// ten run.
#[test]
fn while_memory_is_enough_no_server_stops_idle_and_at_most_ten_run() {
    let mut l = lsp();
    memory(&mut l, Some(4 * GIB));
    for n in 0..11 {
        active(&mut l, n as u64, n, &["rust"]);
    }
    let set = |keys: Vec<Key>| keys.into_iter().collect::<BTreeSet<_>>();
    assert_eq!(
        set(running_keys(&l)),
        set((1..11).map(|n| key(n, "rust")).collect())
    );
    follow(&mut l, 5000, 10);
    assert_eq!(
        running_keys(&l).len(),
        10,
        "no server stops for want of requests"
    );
    assert_eq!(
        l.wake_at(at(5000)),
        Some(at(5000) + MEASURE_EVERY),
        "the next measure, not an idle stop"
    );
    memory(&mut l, Some(GIB));
    follow(&mut l, 5001, 10);
    assert_eq!(
        set(running_keys(&l)),
        set(vec![key(10, "rust")]),
        "short memory: the idle ones of other checkouts stop"
    );
}

// LSP-15: the core asks the runtime for the free memory while a server of another checkout runs,
// at most once in `MEASURE_EVERY`.
#[test]
fn the_core_asks_for_the_memory_while_a_server_of_another_checkout_runs() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust"]);
    let asks = |out: &[Out]| {
        out.iter()
            .filter(|o| matches!(o, Out::Do(LspCmd::Memory)))
            .count()
    };
    assert_eq!(
        asks(&l.update(Msg::Follow(seen(1, Some(0))))),
        0,
        "only the active checkout runs a server"
    );
    assert_eq!(
        asks(&l.update(Msg::Follow(seen(2, Some(1))))),
        1,
        "the server of checkout 0 is of another checkout now"
    );
    assert_eq!(
        asks(&l.update(Msg::Follow(seen(10, Some(1))))),
        0,
        "not again before 30 s"
    );
    assert_eq!(asks(&l.update(Msg::Follow(seen(32, Some(1))))), 1);
}

/// A work of a check of the server, as `cargo check` of rust-analyzer after a save.
fn checking() -> Event {
    Event::Progress(Progress {
        open: 1,
        title: Some("cargo check".into()),
        percent: None,
    })
}

/// No work of the server is open.
fn closed() -> Event {
    Event::Progress(Progress::default())
}

// NAV-40, NAV-50, NAV-24, NAV-35: only the first indexing holds the requests back. It begins with
// the first work of the progress and ends when no work was open for `SETTLE`, so the pauses between
// the phases of the start count in it; a check after it holds nothing back, and the tab row still
// shows the check (NAV-4). A new start indexes again.
#[test]
fn only_the_first_indexing_holds_the_requests_back() {
    let mut l = lsp();
    let (k, main) = (key(0, "rust"), checkout(0).join("src/main.rs"));
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    assert_eq!((l.ready(&main), l.indexing()), (true, None), "no work yet");
    event(&mut l, &k, reading(10), 1);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (false, Some("rust-analyzer".to_string())),
        "the first indexing"
    );
    event(&mut l, &k, closed(), 2);
    follow(&mut l, 3, 0);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (false, Some("rust-analyzer".to_string())),
        "a pause between two phases"
    );
    event(&mut l, &k, reading(50), 3);
    event(&mut l, &k, closed(), 4);
    assert_eq!(
        l.wake_at(at(4)),
        Some(at(4) + SETTLE),
        "the end of the first indexing wakes the model"
    );
    follow(&mut l, 4 + SETTLE.as_secs(), 0);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (true, None),
        "the first indexing is over"
    );
    event(&mut l, &k, checking(), 20);
    assert!(
        matches!(l.view(None).server, Some(Shows::Reading { .. })),
        "the tab row shows the check"
    );
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (true, None),
        "a check holds nothing back"
    );
    event(&mut l, &k, failed(), 30);
    follow(&mut l, 30, 0);
    event(
        &mut l,
        &k,
        Event::Ready {
            encoding: Default::default(),
        },
        31,
    );
    event(&mut l, &k, reading(5), 32);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (false, Some("rust-analyzer".to_string())),
        "a new start indexes again"
    );
}

// NAV-50: a work that opens less than `SETTLE` after the last one closed, as the next phase of
// the start or `cargo check` right after the index, goes on with the first indexing: it ends
// `SETTLE` after that work closes.
#[test]
fn a_work_within_settle_extends_the_first_indexing() {
    let mut l = lsp();
    let (k, main) = (key(0, "rust"), checkout(0).join("src/main.rs"));
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    event(&mut l, &k, reading(10), 1);
    event(&mut l, &k, closed(), 2);
    event(&mut l, &k, checking(), 4);
    follow(&mut l, 2 + SETTLE.as_secs(), 0);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (false, Some("rust-analyzer".to_string())),
        "the work within the pause goes on with it"
    );
    event(&mut l, &k, closed(), 6);
    assert_eq!(l.wake_at(at(6)), Some(at(6) + SETTLE));
    follow(&mut l, 6 + SETTLE.as_secs(), 0);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (true, None),
        "over `SETTLE` after the last work"
    );
}

// NAV-50, NAV-40: a work that opens after the first indexing is over holds nothing back; the tab
// row shows it (NAV-4).
#[test]
fn a_work_after_the_first_indexing_holds_nothing() {
    let mut l = lsp();
    let (k, main) = (key(0, "rust"), checkout(0).join("src/main.rs"));
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    event(&mut l, &k, reading(10), 1);
    event(&mut l, &k, closed(), 2);
    follow(&mut l, 2 + SETTLE.as_secs(), 0);
    event(&mut l, &k, checking(), 2 + SETTLE.as_secs());
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (true, None),
        "a work after the first indexing"
    );
    assert!(
        matches!(l.view(None).server, Some(Shows::Reading { .. })),
        "the tab row shows the work"
    );
}

// NAV-40, NAV-50: a server whose first indexing starts late, as at the first document that it
// gets, holds the requests back then: the wait for its first work has no end.
#[test]
fn a_late_first_indexing_holds() {
    let mut l = lsp();
    let (k, main) = (key(0, "rust"), checkout(0).join("src/main.rs"));
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    assert_eq!(l.wake_at(at(1)), None, "no timer while no work came");
    follow(&mut l, 100, 0);
    assert_eq!((l.ready(&main), l.indexing()), (true, None), "no work yet");
    event(&mut l, &k, reading(0), 100);
    assert_eq!(
        (l.ready(&main), l.indexing()),
        (false, Some("rust-analyzer".to_string())),
        "the late first indexing"
    );
}

// NAV-24, NAV-35: a server that fails during its first indexing says no more that it reads the
// code while it waits for its next start.
#[test]
fn a_failed_server_does_not_say_that_it_indexes() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    ready(&mut l, &k);
    event(&mut l, &k, reading(10), 1);
    event(&mut l, &k, failed(), 2);
    assert!(matches!(state(&l, &k), State::Failed { .. }));
    assert_eq!(l.indexing(), None);
}

// LSP-23: the server that the core wants gets the table `options` of its language.
#[test]
fn a_server_gets_the_options_of_its_language() {
    let options = serde_json::json!({"checkOnSave": false})
        .as_object()
        .cloned();
    let mut l = Lsp::of(vec![Language {
        options: options.clone(),
        ..lang("rust", "rs")
    }]);
    active(&mut l, 0, 0, &["rust"]);
    assert_eq!(l.running()[0].options, options);
}
