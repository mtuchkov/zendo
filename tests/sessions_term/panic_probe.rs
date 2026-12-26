//! The program of the tests of FAIL-9 and FAIL-10 that needs the executor of zendo and
//! `zendo::atomic`: this test binary, started again by a test of `program_terminal.rs` with the
//! ignored test `probe` only and a variable that only `probe` reads. The program holds the
//! terminal as zendo holds it (FAIL-8), and its panic ends it in the hook (ADR 0044).
use portable_pty::CommandBuilder;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;
use std::{env, fs, io, thread};
use tokio::sync::mpsc;
use zendo::atomic;
use zendo::core::app::{Cmd, Msg};
use zendo::core::screen::tips;
use zendo::runtime::perform::Context;
use zendo::runtime::platform::Executor;
use zendo::runtime::terminal;

/// The variable that makes `probe` run: its value is the mode.
const MODE: &str = "ZENDO_PANIC_PROBE";
/// The file of the reports (FAIL-11), and the folder or the file that a mode writes to.
const LOG: &str = "ZENDO_PANIC_PROBE_LOG";
const PLACE: &str = "ZENDO_PANIC_PROBE_PLACE";

/// The name of `probe` for `--exact`.
const NAME: &str = "panic_probe::probe";

/// The environment of the program with `mode`, for a test that starts it.
pub fn env_of(mode: &str, log: &Path, place: &Path) -> [(&'static str, String); 3] {
    [
        (MODE, mode.to_string()),
        (LOG, log.display().to_string()),
        (PLACE, place.display().to_string()),
    ]
}

/// The program with `mode` for a terminal: this binary with `probe` only.
pub fn on_a_terminal(mode: &str, log: &Path) -> CommandBuilder {
    let mut command = CommandBuilder::new(env::current_exe().expect("this test binary"));
    command.args(["--ignored", "--exact", NAME, "--nocapture"]);
    for (name, value) in env_of(mode, log, Path::new("")) {
        command.env(name, value);
    }
    command
}

/// The program with `mode` as a process, for the tests that read its files.
pub fn as_a_process(mode: &str, log: &Path, place: &Path) -> Command {
    let mut command = Command::new(env::current_exe().expect("this test binary"));
    command.args(["--ignored", "--exact", NAME, "--nocapture"]);
    command.envs(env_of(mode, log, place));
    command
}

// FAIL-9, FAIL-10: the program of the tests of `program_terminal.rs`, which start it with its
// mode; it checks nothing on its own.
#[test]
#[ignore = "a program that the tests of FAIL-9 in program_terminal.rs start with its mode"]
fn probe() {
    let mode = env::var(MODE).expect("the mode of the probe, from the test that starts it");
    let (log, place) = (
        PathBuf::from(env::var(LOG).unwrap_or_default()),
        PathBuf::from(env::var(PLACE).unwrap_or_default()),
    );
    match mode.as_str() {
        "ordered" | "plain" | "worker" | "loop-probe" => panics_in(&mode, log),
        "stopped" => after_the_stop(&place),
        other => panic!("no probe {other}"),
    }
}

/// Adds `report` to the file `log` of the reports, as zendo does (FAIL-11). It runs in the hook
/// of the panic, after the stop: it then tries a write of the file `note.md` beside the folder of
/// the log, as a thread that goes on would, and adds what the write answered (FAIL-9).
fn add_report(log: &Path, report: &str) -> io::Result<()> {
    append(log, report)?;
    let dir = log.parent().and_then(Path::parent).unwrap_or(log);
    let tried = atomic::lock(&dir.join(".zendo/locks"), &dir.join("note.md"))
        .and_then(|locked| locked.write(None, b"written after the panic"));
    append(log, &format!("a write after the panic: {tried:?}\n"))
}

/// Adds `text` to the file `log`; the folder comes when it is missing.
fn append(log: &Path, text: &str) -> io::Result<()> {
    use std::io::Write;
    log.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)?
        .write_all(text.as_bytes())
}

/// A command that panics, as a defect in `perform` does.
fn bomb(_: Cmd, _: &Context) -> Vec<Msg> {
    panic!("a panic of a command for the test of the terminal")
}

/// The command that `mode` runs: in order with `ordered`, else on a thread of its own.
fn command_of(mode: &str) -> Cmd {
    match mode {
        "ordered" => Cmd::LoadState {
            root: PathBuf::new(),
        },
        _ => Cmd::Tips {
            ask: tips::Cmd::Load(PathBuf::new()),
            layers: Default::default(),
        },
    }
}

/// The program holds the terminal as zendo does, and panics by `mode`: the executor of zendo
/// performs a command that panics, another thread panics while the loop waits for it, or the loop
/// itself panics. The loop waits and would go on (FAIL-9).
fn panics_in(mode: &str, log: PathBuf) {
    terminal::Restore::ends_by_panic();
    terminal::Restore::reports_in(log, add_report, env!("CARGO_PKG_VERSION"));
    let _terminal = ratatui::init();
    let _restore = terminal::Restore::arm();
    terminal::terminal_on();
    match mode {
        "worker" => thread::spawn(|| panic!("a panic of a thread for the test of the terminal"))
            .join()
            .expect("the panic ends the program first"),
        "loop-probe" => panic!("a panic of the loop for the test of the terminal"),
        _ => {
            let (results, _answers) = mpsc::unbounded_channel();
            let executor = Executor::start_with(bomb, Context::new(PathBuf::new()), results);
            executor.run(command_of(mode));
            // The loop of zendo waits for its next message here; the panic ends the program first.
            thread::park_timeout(Duration::from_secs(30));
        }
    }
}

/// The file that `marks` makes: a command was performed.
static PERFORMED: OnceLock<PathBuf> = OnceLock::new();

/// A command that makes the file `PERFORMED`, as a write of a command would.
fn marks(_: Cmd, _: &Context) -> Vec<Msg> {
    if let Some(file) = PERFORMED.get() {
        let _ = fs::write(file, "a command was performed");
    }
    Vec::new()
}

/// After the stop of a panic (FAIL-9), with no panic and no terminal: each way of
/// `zendo::atomic` to change the file `note.md` of `dir`, and a command in order and a command on
/// its own thread of the executor of zendo. The file `out` of the folder gets what each write
/// answered; the executor is at its end before, so a command that it would perform has made its
/// file.
fn after_the_stop(dir: &Path) {
    let (locks, note) = (dir.join(".zendo/locks"), dir.join("note.md"));
    let _ = PERFORMED.set(dir.join("performed"));
    let held = atomic::lock(&locks, &note).expect("the lock of the note, before the stop");
    atomic::stop();
    let (results, mut answers) = mpsc::unbounded_channel();
    let mut executor = Executor::start_with(marks, Context::new(dir.to_path_buf()), results);
    for mode in ["ordered", "plain"] {
        executor.run(command_of(mode));
    }
    executor.finish(Duration::from_secs(10));
    // Each thread of a command holds a sender of the answers until its end: when the last one
    // went, a command on a thread of its own that was performed has made its file.
    drop(executor);
    while answers.blocking_recv().is_some() {}
    let tries = [
        ("locked write", held.write(None, b"new")),
        ("keep beside", held.keep_beside(b"new")),
        ("choose backup", held.choose_backup()),
        ("choose file", held.choose_file()),
        ("alive", atomic::alive()),
    ];
    drop(held);
    let lock = atomic::lock(&locks, &note).map(drop);
    let told: String = tries
        .into_iter()
        .chain([("lock", lock)])
        .map(|(name, tried)| format!("{name}: {tried:?}\n"))
        .collect();
    fs::write(env::var(LOG).unwrap_or_default(), told).expect("the answers of the probe");
}
