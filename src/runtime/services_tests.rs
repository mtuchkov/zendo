//! The services of the runtime, with the real find worker.
use super::{Cmd, Duration, Msg, Services, TermCmd, WorkerCmd};
use crate::docs::grep::{Ask, Out};

/// A command of the worker of the find panel, as the docs group sends it.
fn worker(ask: WorkerCmd) -> Cmd {
    Cmd::Docs(crate::core::docs::Cmd::Find(
        crate::core::find::Cmd::Worker(ask),
    ))
}

/// What the worker sent, in the news of the find panel.
fn found(msg: Msg) -> Option<Out> {
    match msg {
        Msg::Docs(crate::core::docs::News::Find(crate::core::find::News::Found(out))) => Some(out),
        _ => None,
    }
}

// COMMAND-1, FIND-36, FIND-39: a command of the find panel goes to the find service, which
// answers later with messages; a command of no service comes back for the executor.
#[test]
fn a_find_command_goes_to_the_find_service() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-services-{}",
        crate::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n\nneedle\n").unwrap();
    let (sink, _inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut services = Services::new(sink, root.join("locks"));
    assert!(services.poll().is_empty(), "no service runs yet");
    let other = Cmd::Docs(crate::core::docs::Cmd::Tree(
        crate::core::tree::Cmd::LoadStructure { root: root.clone() },
    ));
    assert!(matches!(
        services.take(other),
        Some(Cmd::Docs(crate::core::docs::Cmd::Tree(
            crate::core::tree::Cmd::LoadStructure { .. }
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
    let Some(Out::Files { files, .. }) =
        std::iter::from_fn(|| services.wait(crate::testing::waits::WITHIN).map(found))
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
        std::iter::from_fn(|| services.wait(crate::testing::waits::WITHIN).map(found))
            .flatten()
            .find(|m| !matches!(m, Out::Code { .. }))
    else {
        panic!("the matches of the search")
    };
    assert_eq!(hits.len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

fn event() -> crate::telemetry::Event {
    crate::telemetry::Event {
        at: chrono::Utc::now(),
        pane: crate::keys::Pane::Global,
        action: "quit",
        trigger: crate::telemetry::Trigger::Key,
        wait: None,
    }
}

// TELEM-8: an event that the core recorded goes to the log when the tick of the loop comes 15
// seconds after the last write, and not before.
#[test]
fn the_tick_writes_the_recorded_events_at_their_interval() {
    use crate::telemetry::{EVERY, Telemetry};
    let data = crate::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-services-telemetry-{}",
        crate::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&data);
    let (sink, _inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut services = Services::new(sink, data.join("locks"));
    services.telemetry = Telemetry::start(&data, 7);
    let start = std::time::Instant::now();
    assert!(
        services.take(Cmd::Record(event())).is_none(),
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
    services.finish(std::time::Instant::now() + crate::testing::waits::WITHIN);
    let written = crate::telemetry::read(&data);
    let _ = std::fs::remove_dir_all(&data);
    assert_eq!(written.len(), 1, "{written:?}");
}

// COMMAND-2, FAIL-1: a program of a terminal that does not start gives a message with the slot
// and the reason.
#[tokio::test]
async fn a_program_that_does_not_start_says_so() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-services-term-{}",
        crate::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let (sink, mut inbox) = tokio::sync::mpsc::unbounded_channel();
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
        services.take(Cmd::Term(open)).is_none(),
        "the terminals take the command"
    );
    let told = inbox.try_recv().ok();
    // COMMAND-2 (review R2A-10): the program of a Claude Code session that does not start says so
    // too, with the slot of its agent session.
    let command = crate::session::Command {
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
        services.take(Cmd::Term(open)).is_none(),
        "the terminals take the command"
    );
    let session = inbox.try_recv().ok();
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        matches!(&told, Some(Msg::TermFailed { n, error }) if *n == crate::session::shell(0) && !error.is_empty()),
        "{told:?}"
    );
    assert!(
        matches!(&session, Some(Msg::TermFailed { n: 2, error }) if !error.is_empty()),
        "{session:?}"
    );
}

// TELEM-9, BOARD-22, WRITE-7: at the exit an ask of the board that the journal holds does not
// take the time of the last write of the telemetry: the log is written first, and the exit then
// waits for the board, whose worker went on beside it.
#[test]
fn an_ask_of_the_board_that_waits_does_not_hold_the_last_write_of_the_telemetry() {
    use crate::telemetry::Telemetry;
    let data = crate::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-services-board-exit-{}",
        crate::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&data);
    std::fs::create_dir_all(&data).unwrap();
    let (sink, _inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut services = Services::new(sink, data.join("locks"));
    services.telemetry = Telemetry::start(&data, 7);
    assert!(services.take(Cmd::Record(event())).is_none());
    // The ask of the board waits until the log of the actions has its line.
    let (go, on_go) = std::sync::mpsc::channel::<()>();
    let does: crate::runtime::perform_board::Does = Box::new(move |dir, ask| {
        assert!(
            on_go
                .recv_timeout(crate::testing::waits::WITHIN * 2)
                .is_ok(),
            "the test lets the ask go"
        );
        crate::runtime::perform_board::ask(dir, ask)
    });
    services.journal = Some(crate::runtime::board_worker::JournalWorker::start_with(
        |_| {},
        crate::runtime::perform_board::Cursor::with(does),
    ));
    let board = data.join("board");
    services
        .journal
        .as_ref()
        .unwrap()
        .ask(crate::core::board_link::Cmd {
            dir: board,
            ticket: 1,
            ask: crate::core::app::BoardAsk::Poll,
        });
    let watched = data.clone();
    let watch = std::thread::spawn(move || {
        crate::testing::waits::wait_until("the last write of the telemetry", || {
            crate::telemetry::read(&watched).len() == 1
        });
        go.send(()).unwrap();
    });
    let given_up = services.finish(std::time::Instant::now() + crate::testing::waits::WITHIN);
    let watched = watch.join();
    let written = crate::telemetry::read(&data);
    let _ = std::fs::remove_dir_all(&data);
    assert!(
        watched.is_ok() && given_up.is_none(),
        "the board waited for the telemetry: {given_up:?}"
    );
    assert_eq!(written.len(), 1, "{written:?}");
}
