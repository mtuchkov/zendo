//! The journal worker of the board on a journal in a folder of each test (ADR 0021, COMP-6).
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::{Cursor, JournalWorker, Msg};
use crate::board;
use crate::board::Journal;
use crate::core::board_link::{Again, BoardAsk, Cmd as Ask, Msg as Link};
use crate::core::shared::board::{self as shared_board, Event, Kind, Line};
use crate::core::{agent, status};
use crate::runtime::sink::Sink;
use crate::runtime::test_folder;
use crate::testing::waits::WITHIN;
use std::time::Instant;
use std::{fs, mem, process};

/// A clean folder for the journal of the test `name`.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::temp(&format!("zendo-board-worker-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A clean folder with a journal of one line: the end of a thread, which holds no message.
fn journal(name: &str) -> PathBuf {
    let dir = folder(name);
    Journal::at(&dir)
        .append(&[Event::ThreadEnd {
            repo: "r".into(),
            session: 1,
        }])
        .unwrap();
    dir
}

/// A worker that does each ask with `does`, and the messages that it sends: the messages of the
/// board link in the message of the root, as their sink wraps them, and the failure of the guard.
fn worker(does: super::super::perform_board::Does) -> (JournalWorker, mpsc::Receiver<Msg>) {
    let (sink, messages) = mpsc::channel();
    let guard = sink.clone();
    let tell = move |link: Link| drop(sink.send(Msg::agent(link)));
    let fail = move |failure| drop(guard.send(failure));
    (
        JournalWorker::start_with(tell, fail, Cursor::with(does)),
        messages,
    )
}

/// The next message of the worker as the message of the board link; the failure that the status
/// bar shows is `None`.
fn next(messages: &mpsc::Receiver<Msg>, what: &str) -> Option<Link> {
    match messages
        .recv_timeout(WITHIN)
        .unwrap_or_else(|_| panic!("not within {WITHIN:?}: {what}"))
    {
        Msg::Agent(agent::Msg::Board(link)) => Some(link),
        Msg::Status(status::Msg::CommandFailed { command, error }) => {
            assert!(
                command == "Board" && error.contains("a defect in the journal"),
                "the failure names the command of the board: {command}: {error}"
            );
            None
        }
        other => panic!("not a message of the board: {other:?}"),
    }
}

/// The messages of the worker up to the answer of the ask `ticket`.
fn until(messages: &mpsc::Receiver<Msg>, ticket: u64) -> Vec<Option<Link>> {
    let mut got = Vec::new();
    loop {
        let link = next(
            messages,
            &format!("the answer of the ask {ticket}, after {got:?}"),
        );
        let end = matches!(&link, Some(Link::Done { ticket: t, .. } | Link::Failed { ticket: t, .. }) if *t == ticket);
        got.push(link);
        if end {
            return got;
        }
    }
}

/// The ask `ask` of the journal in `dir` with the ticket `ticket`.
fn ask(dir: &Path, ticket: u64, ask: BoardAsk) -> Ask {
    Ask {
        dir: dir.to_path_buf(),
        ticket,
        ask,
    }
}

/// A question of session 1 to session 2, with the id `id`.
fn question(id: &str) -> Event {
    Event::Msg(shared_board::Msg {
        id: id.into(),
        repo: "r".into(),
        from: 1,
        to: Some("session:2".into()),
        kind: Kind::Question,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: format!("text {id}"),
    })
}

/// The ids of the messages in the lines of news of the journal, in their order.
fn ids(news: &[Option<Link>]) -> Vec<String> {
    let lines = news.iter().flat_map(|link| match link {
        Some(Link::Events(lines) | Link::Restart(lines)) => lines.as_slice(),
        _ => &[],
    });
    lines
        .filter_map(|line: &Line| {
            if let Event::Msg(m) = &line.ev {
                Some(m.id.clone())
            } else {
                None
            }
        })
        .collect()
}

/// The tickets of the answers, in their order.
fn tickets(news: &[Option<Link>]) -> Vec<u64> {
    news.iter()
        .filter_map(|link| {
            if let Some(Link::Done { ticket, .. } | Link::Failed { ticket, .. }) = link {
                Some(*ticket)
            } else {
                None
            }
        })
        .collect()
}

/// A way to do the asks whose first poll waits until the test lets it go: the test knows that a
/// batch runs while it sends the next asks.
fn held() -> (
    super::super::perform_board::Does,
    mpsc::Receiver<()>,
    mpsc::Sender<()>,
) {
    let (started, on_start) = mpsc::channel();
    let (go, on_go) = mpsc::channel::<()>();
    let mut first = true;
    let does: super::super::perform_board::Does = Box::new(move |dir, ask| {
        if mem::take(&mut first) {
            let _ = started.send(());
            assert!(
                on_go.recv_timeout(WITHIN * 2).is_ok(),
                "the test lets the first batch go"
            );
        }
        if matches!(ask, BoardAsk::Land { session: 9, .. }) {
            panic!("a defect in the journal");
        }
        super::super::perform_board::ask(dir, ask)
    });
    (does, on_start, go)
}

// BOARD-1, COMP-6: the worker does the asks in their order and answers each with its ticket, in
// the message of the board link inside the message of the agent group: the runtime does not know
// where the link is in the tree. The lines of the journal come in their order.
#[test]
fn the_asks_keep_their_order() {
    let dir = folder("order");
    let (worker, messages) = worker(Box::new(super::super::perform_board::ask));
    for (ticket, id) in [(1, "a"), (2, "b"), (3, "c")] {
        worker.ask(ask(&dir, ticket, BoardAsk::Append(vec![question(id)])));
    }
    let news = until(&messages, 3);
    assert_eq!(ids(&news), ["a", "b", "c"], "{news:?}");
    assert_eq!(tickets(&news), [1, 2, 3], "{news:?}");
}

// BOARD-1: the asks that come while a batch runs wait in the channel and go as the next batch,
// with one read of the journal after them.
#[test]
fn the_asks_that_come_while_a_batch_runs_go_in_one_batch() {
    let dir = journal("batch");
    let (does, started, go) = held();
    let (worker, messages) = worker(does);
    worker.ask(ask(&dir, 1, BoardAsk::Poll));
    assert!(started.recv_timeout(WITHIN).is_ok(), "the first batch runs");
    worker.ask(ask(&dir, 2, BoardAsk::Append(vec![question("x")])));
    worker.ask(ask(&dir, 3, BoardAsk::Append(vec![question("y")])));
    go.send(()).unwrap();
    let news = until(&messages, 3);
    assert!(
        matches!(&news[..], [Some(Link::Restart(first)), Some(Link::Done { ticket: 1, .. }), Some(Link::Events(lines)), Some(Link::Done { ticket: 2, .. }), Some(Link::Done { ticket: 3, .. })] if first.len() == 1 && lines.len() == 2),
        "{news:?}"
    );
    assert_eq!(ids(&news), ["x", "y"]);
}

// ADR 0021, BOARD-1: after a compaction the worker sends one message that the journal starts
// again, with the new file from its start, and after it only what is new: no event comes twice.
#[test]
fn a_compaction_gives_one_restart_and_no_event_twice() {
    let dir = folder("compaction");
    let (worker, messages) = worker(Box::new(super::super::perform_board::ask));
    worker.ask(ask(&dir, 1, BoardAsk::Append(vec![question("a")])));
    assert_eq!(ids(&until(&messages, 1)), ["a"]);
    let journal = Journal::at(&dir);
    journal.compact(board::now_ms()).unwrap();
    worker.ask(ask(&dir, 2, BoardAsk::Append(vec![question("b")])));
    let news = until(&messages, 2);
    assert!(
        matches!(
            &news[..],
            [Some(Link::Restart(_)), Some(Link::Done { ticket: 2, .. })]
        ),
        "one restart: {news:?}"
    );
    assert_eq!(ids(&news), ["a", "b"]);
    worker.ask(ask(&dir, 3, BoardAsk::Poll));
    let news = until(&messages, 3);
    assert!(
        matches!(&news[..], [Some(Link::Done { ticket: 3, .. })]),
        "nothing comes twice: {news:?}"
    );
}

// COMMAND-2, FAIL-1 (R2C-21, R2C-22): a batch that panics answers each of its asks that it
// failed, with what the board takes twice for it to go again, and the status bar names the
// command of the board once. The place in the journal stays: the next batch reads what the
// failed one appended, once, and the worker goes on.
#[test]
fn a_failure_of_the_journal_answers_each_waiting_ask() {
    let dir = journal("failure");
    let (does, started, go) = held();
    let (worker, messages) = worker(does);
    worker.ask(ask(&dir, 1, BoardAsk::Poll));
    assert!(started.recv_timeout(WITHIN).is_ok(), "the first batch runs");
    let choice = Event::Choice {
        msg: "m1".into(),
        to: Some(2),
    };
    worker.ask(ask(
        &dir,
        2,
        BoardAsk::Append(vec![choice.clone(), question("q")]),
    ));
    worker.ask(ask(&dir, 3, BoardAsk::Claim(vec![(0, vec!["m2".into()])])));
    worker.ask(ask(
        &dir,
        4,
        BoardAsk::Land {
            session: 9,
            ids: vec!["m3".into()],
        },
    ));
    go.send(()).unwrap();
    assert!(
        matches!(&until(&messages, 1)[..], [Some(Link::Restart(lines)), Some(Link::Done { ticket: 1, .. })] if lines.len() == 1)
    );
    let mut failed = until(&messages, 4);
    failed.push(next(&messages, "the failure of the batch"));
    let land = Some(Again::Land {
        session: 9,
        ids: vec!["m3".into()],
    });
    assert!(
        matches!(&failed[..], [Some(Link::Failed { ticket: 2, again: Some(Again::Choices(events)) }), Some(Link::Failed { ticket: 3, again: None }), Some(Link::Failed { ticket: 4, again }), None] if events[..] == [choice.clone()] && *again == land),
        "{failed:?}"
    );
    worker.ask(ask(&dir, 5, BoardAsk::Poll));
    let news = until(&messages, 5);
    assert!(
        matches!(
            &news[..],
            [Some(Link::Events(_)), Some(Link::Done { ticket: 5, .. })]
        ),
        "{news:?}"
    );
    assert_eq!(ids(&news), ["q"], "the lines of the failed batch come once");
}

// BOARD-22, WRITE-7: the exit waits for the asks of the board within its limit: the quit removes
// the heartbeat of this zendo.
#[test]
fn the_exit_does_the_asks_that_wait() {
    let dir = folder("exit");
    let journal = Journal::at(&dir);
    journal
        .beat(&board::Beat {
            pid: process::id(),
            repo: "r".into(),
            at: board::now_ms(),
            sessions: Vec::new(),
        })
        .unwrap();
    assert_eq!(journal.beats().len(), 1);
    let (mut worker, _messages) = worker(Box::new(super::super::perform_board::ask));
    worker.ask(ask(&dir, 1, BoardAsk::Unbeat));
    assert!(
        worker.finish(Instant::now() + WITHIN),
        "the asks end within the limit"
    );
    assert!(journal.beats().is_empty(), "no heartbeat stays behind");
}

// ADR 0043, COMP-6: the worker of the program tells the messages of the board link through their
// sink, and only the failure of the guard into the queue of that sink itself (COMMAND-10).
const _: fn(Sink<Link>) -> JournalWorker = JournalWorker::start;
