//! The services of the runtime, with the real find worker.
use super::{Cmd, Duration, Msg, Services, TermCmd, WorkerCmd};
use crate::core::app::SafeCmd;
use crate::core::docs;
use crate::core::shared::find_grep::{Ask, Out};
use crate::core::shared::find_io;
use crate::core::shared::session;
use crate::core::shared::telemetry::{self as shared_telemetry, Trigger};
use crate::core::shared::tree_io;
use crate::keys::Pane;
use crate::runtime::agent::board_worker::JournalWorker;
use crate::runtime::agent::perform_board;
use crate::telemetry;
use crate::text::terminal;
use std::sync::mpsc as std_sync_mpsc;
use std::time::Instant;
use std::{env, fs, iter, thread};
use tokio::sync::mpsc as tokio_sync_mpsc;
use zendo_core::core::shared::board::BoardAsk;
use zendo_core::core::shared::board::Cmd as BoardCmd;
use zendo_core::core::shared::session::TermNews;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A command of the worker of the find panel, as the docs group sends it.
fn worker(ask: WorkerCmd) -> Cmd {
    Cmd::docs(find_io::Cmd::Worker(ask))
}

/// What the worker sent, in the news of the find panel.
fn found(news: find_io::News) -> Option<Out> {
    match news {
        find_io::News::Found(out) => Some(out),
        _ => None,
    }
}

// COMMAND-1, FIND-36, FIND-39: a command of the find panel goes to the find service, which
// answers later with messages; a command of no service comes back for the executor.
#[test]
fn a_find_command_goes_to_the_find_service() {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-services-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.md"), "# A\n\nneedle\n").unwrap();
    let (sink, _inbox) = tokio_sync_mpsc::unbounded_channel();
    let mut services = Services::new(sink, root.join("locks"));
    let (finds, terms) = services.poll();
    assert!(finds.is_empty() && terms.is_none(), "no service runs yet");
    let other = Cmd::docs(tree_io::Cmd::LoadStructure { root: root.clone() });
    assert!(matches!(
        services.take(other),
        Some(Cmd::Docs(docs::Cmd::Tree(
            tree_io::Cmd::LoadStructure { .. }
        )))
    ));
    assert!(
        services
            .take(worker(WorkerCmd::Walk {
                roots: vec![root.clone()],
                notes: Vec::new(),
                plugins: root.join("no-plugins"),
                config: root.join("zendo-config.toml"),
                layers: Default::default(),
                open: 1
            }))
            .is_none()
    );
    let Some(Out::Files { files, .. }) = iter::from_fn(|| services.wait(waits::WITHIN).map(found))
        .flatten()
        .find(|m| !matches!(m, Out::Rules { .. }))
    else {
        panic!("the files of the walk")
    };
    assert_eq!(files[..], [root.join("docs/a.md")]);
    let ask = Ask::Text {
        query: "needle".into(),
        regex: false,
    };
    assert!(
        services
            .take(worker(WorkerCmd::Search {
                seq: 1,
                ask,
                dir: None
            }))
            .is_none()
    );
    let Some(Out::Hits { seq: 1, hits }) =
        iter::from_fn(|| services.wait(waits::WITHIN).map(found))
            .flatten()
            .find(|m| !matches!(m, Out::Code { .. }))
    else {
        panic!("the matches of the search")
    };
    assert_eq!(hits.len(), 1);
    let _ = fs::remove_dir_all(&root);
}

fn event() -> shared_telemetry::Event {
    shared_telemetry::Event {
        at: chrono::Utc::now(),
        pane: Pane::Global,
        action: "quit",
        trigger: Trigger::Key,
        wait: None,
    }
}

// TELEM-8: an event that the core recorded goes to the log when the tick of the loop comes 15
// seconds after the last write, and not before.
#[test]
fn the_tick_writes_the_recorded_events_at_their_interval() {
    use crate::telemetry::{EVERY, Telemetry};
    let data = test_folder::own(
        env::temp_dir().join(format!("zendo-services-telemetry-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&data);
    let (sink, _inbox) = tokio_sync_mpsc::unbounded_channel();
    let mut services = Services::new(sink, data.join("locks"));
    services.telemetry = Telemetry::start(&data, 7);
    let start = Instant::now();
    assert!(
        services.take(Cmd::Safe(SafeCmd::Record(event()))).is_none(),
        "the telemetry takes the event"
    );
    services.tick(start);
    assert_eq!(
        services.telemetry.waiting().len(),
        1,
        "the interval is not over"
    );
    services.tick(start + EVERY + Duration::from_secs(1));
    assert!(
        services.telemetry.waiting().is_empty(),
        "the event went to the writer"
    );
    // The exit has a limit that covers the last write of the telemetry (WRITE-7, B4B-3).
    services.finish(Instant::now() + waits::WITHIN);
    let written = telemetry::read(&data);
    let _ = fs::remove_dir_all(&data);
    assert_eq!(written.len(), 1, "{written:?}");
}

// COMMAND-2, FAIL-1: a program of a terminal that does not start gives a message with the slot
// and the reason.
#[tokio::test]
async fn a_program_that_does_not_start_says_so() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-services-term-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let (sink, mut inbox) = tokio_sync_mpsc::unbounded_channel();
    let mut services = Services::new(sink, root.join("locks"));
    let open = TermCmd::OpenShell {
        i: 0,
        root: root.clone(),
        shell: Some("/zendo-no-such-shell".into()),
        env: Default::default(),
        home: None,
        size: (24, 80),
    };
    assert!(
        services.take(Cmd::agent(open)).is_none(),
        "the terminals take the command"
    );
    let told = inbox.try_recv().ok();
    // COMMAND-2 (review R2A-10): the program of a Claude Code session that does not start says so
    // too, with the slot of its agent session.
    let command = session::Command {
        program: "/zendo-no-such-claude".into(),
        args: Vec::new(),
        claude: false,
        codex: None,
    };
    let open = TermCmd::Open {
        n: 2,
        zid: 2,
        command,
        env: Default::default(),
        id: "s".into(),
        prompt: None,
        root: root.clone(),
        size: (24, 80),
    };
    assert!(
        services.take(Cmd::agent(open)).is_none(),
        "the terminals take the command"
    );
    let session = inbox.try_recv().ok();
    let _ = fs::remove_dir_all(&root);
    assert!(
        matches!(failed(&told), Some((n, error)) if n == terminal::shell(0) && !error.is_empty()),
        "{told:?}"
    );
    assert!(
        matches!(failed(&session), Some((2, error)) if !error.is_empty()),
        "{session:?}"
    );
}

/// The slot and the error of a program that did not start, as the news of the terminals in the
/// message of the agent group (COMP-6), read from its print: the root names no message of a child
/// of the group (COMP-2).
fn failed(msg: &Option<Msg>) -> Option<(usize, String)> {
    let text = format!("{:?}", msg.as_ref()?);
    let news = text
        .strip_prefix("Agent(")?
        .split_once("News(Failed { n: ")?
        .1;
    let (n, rest) = news.split_once(", error: \"")?;
    let error = rest.split_once("\" })")?.0;
    Some((n.parse().ok()?, error.to_string()))
}

// TELEM-9, BOARD-22, WRITE-7: at the exit an ask of the board that the journal holds does not
// take the time of the last write of the telemetry: the log is written first, and the exit then
// waits for the board, whose worker went on beside it.
#[test]
fn an_ask_of_the_board_that_waits_does_not_hold_the_last_write_of_the_telemetry() {
    use crate::telemetry::Telemetry;
    let data = test_folder::own(
        env::temp_dir().join(format!("zendo-services-board-exit-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&data);
    fs::create_dir_all(&data).unwrap();
    let (sink, _inbox) = tokio_sync_mpsc::unbounded_channel();
    let mut services = Services::new(sink, data.join("locks"));
    services.telemetry = Telemetry::start(&data, 7);
    assert!(services.take(Cmd::Safe(SafeCmd::Record(event()))).is_none());
    // The ask of the board waits until the log of the actions has its line.
    let (go, on_go) = std_sync_mpsc::channel::<()>();
    let does: perform_board::Does = Box::new(move |dir, ask| {
        assert!(
            on_go.recv_timeout(waits::WITHIN * 2).is_ok(),
            "the test lets the ask go"
        );
        perform_board::ask(dir, ask)
    });
    services.journal = Some(JournalWorker::start_with(
        |_| {},
        perform_board::Cursor::with(does),
    ));
    let board = data.join("board");
    services.journal.as_ref().unwrap().ask(BoardCmd {
        dir: board,
        ticket: 1,
        ask: BoardAsk::Poll,
    });
    let watched = data.clone();
    let watch = thread::spawn(move || {
        waits::wait_until("the last write of the telemetry", || {
            telemetry::read(&watched).len() == 1
        });
        go.send(()).unwrap();
    });
    let given_up = services.finish(Instant::now() + waits::WITHIN);
    let watched = watch.join();
    let written = telemetry::read(&data);
    let _ = fs::remove_dir_all(&data);
    assert!(
        watched.is_ok() && given_up.is_none(),
        "the board waited for the telemetry: {given_up:?}"
    );
    assert_eq!(written.len(), 1, "{written:?}");
}

// PANES-13, COMMAND-8, ADR 0042: a copy goes to the worker of the copies and not to the lane of
// the executor, so no write waits behind a tool of the clipboard; its answer comes to the sink.
#[tokio::test]
async fn a_copy_goes_to_the_worker_of_the_copies() {
    use crate::core::screen::copies;
    use tokio::time;
    const NO_TOOLS: [(&str, &[&str]); 1] = [("zendo-no-such-copy-tool", &[])];
    let locks = env::temp_dir().join(format!("zendo-services-copy-{}", test_folder::tag()));
    let (sink, mut inbox) = tokio_sync_mpsc::unbounded_channel();
    let mut services = Services::new(sink, locks);
    services.copying.tools = &NO_TOOLS;
    let copy = Cmd::Copies(copies::Cmd::Copy("word".into()));
    assert!(!copy.in_order(), "the copy is no command of the lane");
    assert!(services.take(copy).is_none(), "the service takes the copy");
    let answer = time::timeout(waits::WITHIN, inbox.recv()).await;
    assert!(
        matches!(&answer, Ok(Some(Msg::Copies(copies::Msg::Failed { tools }))) if *tools == ["zendo-no-such-copy-tool"]),
        "{answer:?}"
    );
}

// ADR 0043, COMP-6: the services answer with the news of the owner, the terminals and the find
// panel; the executor and the driver wrap it once as it enters the loop.
const _: fn(&mut Services, u64) -> TermNews = Services::tell_terms;
const _: fn(&mut Services) -> Option<TermNews> = Services::screens;
const _: fn(&mut Services) -> Option<TermNews> = Services::term_news;
const _: fn(&mut Services) -> (Vec<find_io::News>, Option<TermNews>) = Services::poll;
const _: fn(&mut Services, Duration) -> Option<find_io::News> = Services::wait;
