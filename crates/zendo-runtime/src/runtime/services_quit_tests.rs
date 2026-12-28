//! The commands of the quit for the services (WRITE-46, WRITE-47, WRITE-50).
use super::super::{Cmd, Services};
use crate::core::app::leaving_group::QuitCmd;
use crate::procs;
use crate::runtime::agent::board_worker::JournalWorker;
use crate::runtime::agent::perform_board;
use crate::text::terminal::shell;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Instant;
use std::{env, fs};
use tokio::sync::mpsc as tokio_mpsc;
use zendo_core::core::shared::board::{BoardAsk, Cmd as BoardCmd};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// The services of a test, whose files live in a folder of their own, cleaned first.
fn services(name: &str) -> (Services, PathBuf) {
    let data = test_folder::own(
        env::temp_dir().join(format!("zendo-services-quit-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&data);
    fs::create_dir_all(&data).unwrap();
    let (sink, _inbox) = tokio_mpsc::unbounded_channel();
    (Services::new(sink, data.join("locks")), data)
}

/// An ask of the board in `dir`.
fn ask(dir: &Path) -> BoardCmd {
    BoardCmd {
        dir: dir.join("board"),
        ticket: 1,
        ask: BoardAsk::Poll,
    }
}

// WRITE-46, WRITE-50: an ask of the board that does not end, as on a file system that hangs,
// counts as a work that stops only until the kill that the core asks after the limit of the stop;
// the end of the exit gives it up.
#[test]
fn a_journal_that_does_not_end_stops_only_until_the_limit() {
    let (mut services, data) = services("journal");
    let (go, on_go) = mpsc::channel::<()>();
    let (asked, on_asked) = mpsc::channel::<()>();
    let does: perform_board::Does = Box::new(move |dir, ask| {
        let _ = asked.send(());
        let _ = on_go.recv_timeout(waits::WITHIN * 2);
        perform_board::ask(dir, ask)
    });
    services.journal = Some(JournalWorker::start_with(
        |_| {},
        perform_board::Cursor::with(does),
    ));
    services.journal.as_ref().unwrap().ask(ask(&data));
    assert!(
        on_asked.recv_timeout(waits::WITHIN).is_ok(),
        "the journal takes the ask"
    );
    let before = services.stopping();
    services.quit(QuitCmd::Notice);
    let at_once = services.stopping();
    services.quit(QuitCmd::Kill);
    let late = services.stopping();
    let _sent = go.send(());
    let _given_up = services.finish(Instant::now() + waits::WITHIN);
    let _ = fs::remove_dir_all(&data);
    assert_eq!(before, None, "no count before the notice");
    assert_eq!(at_once, Some(1), "the ask of the board still stops");
    assert_eq!(
        late,
        Some(0),
        "after the limit the journal does not hold the quit"
    );
}

// WRITE-46: after the notice of the quit an ask of the board starts no journal, which nothing
// would close.
#[test]
fn an_ask_of_the_board_after_the_notice_starts_no_journal() {
    let (mut services, data) = services("late-ask");
    services.quit(QuitCmd::Notice);
    let board = Cmd::agent(ask(&data));
    assert!(services.take(board).is_none(), "the services take the ask");
    let started = services.journal.is_some();
    let _ = fs::remove_dir_all(&data);
    assert!(!started, "no journal starts after the notice");
}

// WRITE-47, WRITE-46: a program of a terminal that ignores the hang-up of the quit still stops
// until the kill that the core asks after the limit of the stop; then it is killed, and it holds
// the quit no more.
#[test]
fn a_program_that_ignores_the_hang_up_is_killed_after_the_limit() {
    let (mut services, data) = services("stubborn");
    let sh = (Some("/bin/sh".to_string()), &Default::default());
    services
        .terms
        .open_shell(5, &data, sh, None, (10, 60))
        .expect("a shell");
    let mark = data.join("stubborn");
    let script = format!(
        "trap '' HUP; echo $$ > {}; while :; do sleep 0.1; done\r",
        mark.display()
    );
    services.terms.write(shell(5), script.as_bytes());
    waits::wait_until("the shell ignores the hang-up", || {
        fs::read_to_string(&mark).is_ok_and(|text| !text.trim().is_empty())
    });
    let pid: u32 = fs::read_to_string(&mark).unwrap().trim().parse().unwrap();
    services.quit(QuitCmd::Notice);
    let at_once = services.stopping();
    services.quit(QuitCmd::Kill);
    let late = services.stopping();
    waits::wait_until("the kill of the program", || !procs::runs(pid));
    let _ = fs::remove_dir_all(&data);
    assert_eq!(
        at_once,
        Some(1),
        "the program that ignores the hang-up still stops"
    );
    assert_eq!(
        late,
        Some(0),
        "after the kill the program holds the quit no more"
    );
}
