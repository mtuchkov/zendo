//! The program in a pseudo-terminal: the real UI loop with the executor and the services of the
//! runtime. The other tests of the TUI drive the core with `runtime::Driver`, which does
//! each command at once; this test shows that the loop of the program does the same work (CORE-6,
//! CORE-7, ASYNC-1, WRITE-7, ADR 0028).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};

use crate::common;
use crate::panic_probe;
use std::fs::Permissions;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{env, fs, mem, thread};
use zendo::telemetry;
use zendo_test_support::test_folder;

const NOTE: &str = "docs/notes/2026-11-20-a.md";

/// A folder of its own for the test, with a repository and the folders of the user; what an
/// earlier run left is gone.
fn place(name: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-program-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    let root = dir.join("repo");
    fs::create_dir_all(root.join("docs/notes")).unwrap();
    // A repository as git sees one, with no program: `HEAD`, `objects` and `refs` (ZENDO-8).
    fs::create_dir_all(root.join(".git/objects")).unwrap();
    fs::create_dir_all(root.join(".git/refs")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(root.join(NOTE), "# A\n\nfirst line\n").unwrap();
    // No music, no sound, no tips and no telemetry: the test is silent and asks no question.
    fs::create_dir_all(dir.join("home/.zendo")).unwrap();
    // The user `tester` trusts the folder of the test, so zendo asks nothing at the start (TRUST-2).
    let config = format!(
        "music = false\nsound = false\ntips = false\nstats = false\ntrusted_dirs = [{{ dir = \"{}\", user = \"tester\" }}]\n",
        dir.display()
    );
    fs::write(dir.join("home/.zendo/config.toml"), config).unwrap();
    (dir, root)
}

/// The program in its terminal: the process, the keys that go to it, and the screen that it
/// draws.
struct Program {
    child: Box<dyn portable_pty::Child + Send + Sync>,
    keys: Box<dyn Write + Send>,
    screen: Arc<Mutex<vt100::Parser>>,
    /// Each byte that the program wrote to its terminal.
    wrote: Arc<Mutex<Vec<u8>>>,
    /// The terminal reads what the program writes; when false, the writes of the program block.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    reads: Arc<(Mutex<bool>, Condvar)>,
    /// The terminal read the end of the output: the program and each process that it started
    /// closed the terminal.
    read_all: Arc<AtomicBool>,
}

/// zendo without an agent in a terminal of 120 by 40, in `root`.
fn start(dir: &Path, root: &Path) -> Program {
    start_with(dir, root, None)
}

/// As `start`, with `path` as the `PATH` of the program.
fn start_with(dir: &Path, root: &Path, path: Option<String>) -> Program {
    start_env(dir, root, path.map(|path| ("PATH", path)))
}

/// As `start`, with one more variable of the environment.
fn start_env(dir: &Path, root: &Path, variable: Option<(&str, String)>) -> Program {
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_zendo"));
    command.arg("--offline");
    command.cwd(root);
    command.env("HOME", dir.join("home"));
    command.env("USER", "tester");
    // A shell that asks nothing in a home folder with no startup files.
    command.env("SHELL", "/bin/sh");
    command.env("XDG_CONFIG_HOME", dir.join("config"));
    command.env("XDG_DATA_HOME", dir.join("data"));
    command.env("XDG_CACHE_HOME", dir.join("cache"));
    command.env("ZENDO_NO_UPDATE_CHECK", "1");
    command.env("TERM", "xterm-256color");
    if let Some((name, value)) = variable {
        command.env(name, value);
    }
    in_terminal(command, true)
}

/// `command` in a terminal of 120 by 40, which `reads` what the program writes, or not.
fn in_terminal(command: CommandBuilder, reads: bool) -> Program {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 40,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    let screen = Arc::new(Mutex::new(vt100::Parser::new(
        40.try_into().unwrap(),
        120.try_into().unwrap(),
        0,
    )));
    let wrote = Arc::new(Mutex::new(Vec::new()));
    let (mut reader, seen, all) = (
        pair.master.try_clone_reader().unwrap(),
        screen.clone(),
        wrote.clone(),
    );
    let reads = Arc::new((Mutex::new(reads), Condvar::new()));
    let read_all = Arc::new(AtomicBool::new(false));
    let (read_on, at_end) = (Arc::clone(&reads), Arc::clone(&read_all));
    thread::spawn(move || {
        let mut bytes = [0u8; 4096];
        while let Ok(n @ 1..) = {
            // A terminal that does not read: the writes of the program block.
            drop(
                read_on
                    .1
                    .wait_while(read_on.0.lock().unwrap(), |reads| !*reads)
                    .unwrap(),
            );
            reader.read(&mut bytes)
        } {
            seen.lock().unwrap().process(&bytes[..n]);
            all.lock().unwrap().extend_from_slice(&bytes[..n]);
        }
        at_end.store(true, Ordering::SeqCst);
    });
    let writer = pair.master.take_writer().unwrap();
    // The terminal lives as long as the test: the child reads from it.
    mem::forget(pair.master);
    Program {
        child,
        keys: writer,
        screen,
        wrote,
        reads,
        read_all,
    }
}

/// The terminal of `program` reads, or does not.
#[cfg(target_os = "linux")]
fn read(program: &Program, on: bool) {
    *program.reads.0.lock().unwrap() = on;
    program.reads.1.notify_all();
}

/// Wait at most `WITHIN` until `done` holds; the timeout shows the screen.
fn until(what: &str, screen: &Mutex<vt100::Parser>, done: impl FnMut() -> bool) {
    until_within(what, common::waits::WITHIN, screen, done);
}

/// Wait at most `within` until `done` holds; the timeout shows the screen.
fn until_within(
    what: &str,
    within: Duration,
    screen: &Mutex<vt100::Parser>,
    mut done: impl FnMut() -> bool,
) {
    let end = Instant::now() + within;
    while !done() {
        assert!(
            Instant::now() < end,
            "timeout: {what}\n{}",
            screen.lock().unwrap().screen().contents()
        );
        thread::sleep(Duration::from_millis(50));
    }
}

// CORE-6, CORE-7, ASYNC-1, WRITE-7: the program opens the newest note through the commands of
// its start, takes keys while it runs commands, writes the note through the executor, and at the
// quit it waits for the write and saves its state.
#[test]
fn the_program_opens_a_note_writes_it_and_quits() {
    let (dir, root) = place("write");
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    // Write mode, two chars at the cursor, and back to read mode: the text is saved.
    keys.write_all(b"izz\x1b").unwrap();
    keys.flush().unwrap();
    until("the note is written", &screen, || {
        fs::read_to_string(root.join(NOTE)).is_ok_and(|text| text.contains("zz"))
    });
    // `ctrl-q` quits.
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    assert!(
        child.wait().unwrap().success(),
        "the program ended with a failure:\n{}",
        screen.lock().unwrap().screen().contents()
    );
    let state = fs::read_dir(root.join(".zendo"))
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    assert!(state > 0, "the quit saved the state of zendo in .zendo");
    let _ = fs::remove_dir_all(dir);
}

// VIEW-11, KEYMAP-9, SUB-3: the loop has no interval for the core: the model names the time of
// its next timed change, and the timer message of the loop does it. The editor saves the text
// after a pause with no key, and the message of the status bar goes after its time.
#[test]
fn the_program_saves_after_a_pause_with_no_key() {
    let (dir, root) = place("pause");
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    keys.write_all(b"iyy").unwrap();
    keys.flush().unwrap();
    until("the pause saves the note", &screen, || {
        fs::read_to_string(root.join(NOTE)).is_ok_and(|text| text.contains("yy"))
    });
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    assert!(child.wait().unwrap().success());
    let _ = fs::remove_dir_all(dir);
}

// ASYNC-1, BUDGET-1, TERM-18: a terminal that floods its screen does not hold the keys. The `F5`
// terminal runs `yes`; the key that leaves the terminal shows the note again within 3 s, and two
// quits stop the command and end the program. The bound on the time is a performance requirement:
// the test runs at most three times, and the first run within the bound counts (AGENTS.md, Tests).
#[test]
fn keys_change_the_screen_while_a_terminal_floods() {
    common::waits::within_three_runs(|| {
        common::waits::over(
            "the key waited behind the output",
            key_while_a_terminal_floods(),
            Duration::from_secs(3),
        )
    });
}

/// One run of `keys_change_the_screen_while_a_terminal_floods`: the time from the key that leaves
/// the terminal to the note on the screen.
fn key_while_a_terminal_floods() -> Duration {
    let (dir, root) = place("flood");
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    // `F5`: the terminal, on the full screen without an agent. Then a command that never stops
    // printing.
    keys.write_all(b"\x1b[15~").unwrap();
    keys.flush().unwrap();
    until("the terminal shows", &screen, || !shows("first line"));
    keys.write_all(b"yes\r").unwrap();
    keys.flush().unwrap();
    until("the command floods the screen", &screen, || {
        screen
            .lock()
            .unwrap()
            .screen()
            .contents()
            .matches("\ny")
            .count()
            > 10
    });
    // The bottom line says that the terminal works when a look of its thread saw the command run
    // and the core has that fact: the quit then knows that a command runs (TERM-18).
    until("the core knows that the command runs", &screen, || {
        shows(" F5 works ")
    });
    // `alt-q` leaves the terminal: the note shows while the command still prints.
    let pressed = Instant::now();
    keys.write_all(b"\x1bq").unwrap();
    keys.flush().unwrap();
    until("the key leaves the terminal", &screen, || {
        shows("first line")
    });
    let took = pressed.elapsed();
    // The quit asks while a command runs; the second quit stops it.
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the quit asks", &screen, || shows("quit again"));
    if let Err(error) = keys.write_all(b"\x11").and_then(|()| keys.flush()) {
        panic!(
            "the program is gone after the first quit ({error}):\n{}",
            screen.lock().unwrap().screen().contents()
        );
    }
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let _ = fs::remove_dir_all(dir);
    took
}

/// A `claude` on the PATH whose `auth status` answers only when the folder of the test is gone or
/// the program that asked ended: it does not end while the program runs, and outlives no test.
fn slow_claude(dir: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let file = bin.join("claude");
    let script = format!(
        "#!/bin/sh\ntouch '{}'\nwhile [ -d '{}' ] && kill -0 $PPID 2>/dev/null; do sleep 1; done\necho '{{\"loggedIn\": false}}'\n",
        dir.join("claude-ran").display(),
        dir.display()
    );
    fs::write(&file, script).unwrap();
    fs::set_permissions(&file, Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), env::var("PATH").unwrap())
}

// ASYNC-3, WRITE-7: the quit waits for the writes, and for nothing else: a command that is not
// a write still runs (the check of the `claude` login does not end while the program runs), and
// the program ends within 3 s.
#[test]
fn the_quit_does_not_wait_for_a_slow_command() {
    common::waits::within_three_runs(|| {
        common::waits::over(
            "the quit took",
            quit_while_a_command_runs(),
            Duration::from_secs(3),
        )
    });
}

/// One run of `the_quit_does_not_wait_for_a_slow_command`: the time from the quit to the end.
fn quit_while_a_command_runs() -> Duration {
    let (dir, root) = place("slow-quit");
    let path = slow_claude(&dir);
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start_with(&dir, &root, Some(path));
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    until("the check of the login runs", &screen, || {
        dir.join("claude-ran").exists()
    });
    let asked = Instant::now();
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until(
        "the program ends while the check of the login runs",
        &screen,
        || child.try_wait().unwrap().is_some(),
    );
    let took = asked.elapsed();
    let _ = fs::remove_dir_all(dir);
    took
}

// FILES-51, FILES-55, CORE-7: the saved state names a last document that is gone: the program
// starts on the newest note, in each order in which the answers of the start come.
#[test]
fn the_program_starts_on_the_newest_note_when_the_last_document_is_gone() {
    let (dir, root) = place("last-gone");
    fs::create_dir_all(root.join(".zendo")).unwrap();
    fs::write(root.join(".zendo/db.json"), r#"{"session": 0, "session_docs": {"0": {"path": "docs/notes/2026-11-19-b.md", "scroll": 0, "row": 0, "col": 0}}}"#).unwrap();
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the newest note shows", &screen, || shows("first line"));
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let _ = fs::remove_dir_all(dir);
}

/// What the terminal gets when a program leaves the alternate screen, lets the mouse go, and
/// ends the bracketed paste and the focus events.
const LEAVE_SCREEN: &str = "\x1b[?1049l";
// Only `no_frame_comes_after_the_terminal_went_back`, a test of Linux, names it.
#[cfg(target_os = "linux")]
const SHOW_CURSOR: &str = "\x1b[?25h";
const MODES_OFF: [&str; 3] = ["\x1b[?1000l", "\x1b[?2004l", "\x1b[?1004l"];

/// The test program that holds the terminal as zendo does and panics: on the thread of the
/// loop, or with `thread` on another thread.
fn panics(mode: &str) -> Program {
    panics_with(&[mode], true)
}

/// The test program with `args`, on a terminal that `reads` or not.
fn panics_with(args: &[&str], reads: bool) -> Program {
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_zendo-mock-panic"));
    command.args(args);
    command.env("TERM", "xterm-256color");
    in_terminal(command, reads)
}

/// The test program with `writer` on a terminal that does not read until the test lets it: the
/// program makes the file `full` when it found the terminal full and panics.
#[cfg(target_os = "linux")]
fn panics_blocked(full: &Path) -> Program {
    panics_with(&["writer", &full.display().to_string()], false)
}

// FAIL-8: a panic of the loop gives the terminal back as zendo got it, the modes of the mouse,
// the paste and the focus too, before the failure is printed; and one time only: a second leave
// of the alternate screen after the failure puts the cursor back above it, and the shell writes
// over the failure.
#[test]
fn the_terminal_goes_back_after_a_panic_of_the_loop() {
    let Program {
        mut child,
        screen,
        wrote,
        read_all,
        ..
    } = panics("loop");
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let said = "a panic of the loop for the test of the terminal";
    until("the failure is printed", &screen, || {
        String::from_utf8_lossy(&wrote.lock().unwrap()).contains(said)
    });
    assert!(
        !child.wait().unwrap().success(),
        "the panic did not end the program with a failure"
    );
    // The end of the program wrote what it writes after the failure.
    until("the terminal read the end of the output", &screen, || {
        read_all.load(Ordering::SeqCst)
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    let entered = output
        .find("\x1b[?1049h")
        .expect("the program took the alternate screen");
    let left = entered
        + output[entered..]
            .find(LEAVE_SCREEN)
            .expect("the program did not leave the alternate screen");
    let message = output.rfind(said).expect("the panic was not printed");
    assert!(
        message > left,
        "the failure was printed on the screen that the program left: {output:?}"
    );
    for off in MODES_OFF {
        assert!(
            output[entered..message].contains(off),
            "the mode {off:?} stayed on before the failure: {output:?}"
        );
    }
    assert!(
        !output[message..].contains(LEAVE_SCREEN),
        "the program left the alternate screen again after the failure: {output:?}"
    );
    let parser = screen.lock().unwrap();
    let row = parser
        .screen()
        .rows(0, 120)
        .position(|row| row.contains(said));
    let cursor = usize::from(parser.screen().cursor_position().0);
    assert!(
        row.is_some_and(|row| cursor > row),
        "the cursor, where the shell prints next, is on the row {cursor}; the failure is on the row {row:?}"
    );
}

/// The folder of a test of a panic, with a file of the user and a backup beside it; the file
/// of the reports and the file that the program would make if it went on are in it too.
fn folder_of_a_panic(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-program-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("note.md"), "the saved text\n").unwrap();
    fs::write(dir.join("note.md~~"), "the text of a backup that waits\n").unwrap();
    (dir.clone(), dir.join(".zendo/panic.log"), dir.join("after"))
}

/// The names and the contents of the files of `dir`, without the folder `.zendo` of zendo.
fn files_of(dir: &Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|entry| entry.file_name() != ".zendo")
        .map(|entry| {
            let text = fs::read_to_string(entry.path()).unwrap_or_default();
            (entry.file_name().to_string_lossy().into_owned(), text)
        })
        .collect();
    files.sort();
    files
}

// FAIL-9, FAIL-10, FAIL-8 (ADR 0044): a panic of another thread ends the program at once, as a
// panic of the loop does. The loop, which waits for that thread, never goes on: it draws nothing
// and makes no file. The file of the user and the backup beside it are as they were; the
// terminal goes back before the message, and the exit status is not zero.
#[test]
fn a_panic_ends_zendo_and_touches_no_file() {
    let (dir, log, after) = folder_of_a_panic("panic-thread");
    let before = files_of(&dir);
    let (log_arg, after_arg) = (log.display().to_string(), after.display().to_string());
    let Program {
        mut child,
        screen,
        wrote,
        read_all,
        ..
    } = panics_with(&["thread", &log_arg, &after_arg], true);
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    assert!(
        !child.wait().unwrap().success(),
        "the panic of a thread did not end the program with a failure"
    );
    until("the terminal read the end of the output", &screen, || {
        read_all.load(Ordering::SeqCst)
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert!(
        !output.contains("the loop draws on") && !after.exists(),
        "the program went on after the panic: {output:?}"
    );
    assert_eq!(
        files_of(&dir),
        before,
        "a file or a backup changed after the panic"
    );
    let left = output
        .rfind(LEAVE_SCREEN)
        .expect("the program did not leave the alternate screen");
    for said in [
        "a panic of a thread for the test of the terminal",
        "The text since the last save is lost.",
        "The files that zendo saved are not changed.",
    ] {
        assert!(
            output.rfind(said).is_some_and(|message| message > left),
            "{said:?} is not printed after the screen went back: {output:?}"
        );
    }
    assert!(
        output.contains(&format!("The report is in {log_arg}.")),
        "the message does not name the report: {output:?}"
    );
    let _ = fs::remove_dir_all(dir);
}

/// `HOLD` of `zendo-mock-panic`: the longest hold of the hook of its mode `drop`, and the longest
/// wait of its loop for that hook.
const MOCK_HOLD: Duration = Duration::from_secs(30);

// FAIL-13: the wait of `ends_by_a_panic` rests on the hold of the mock program: both name the
// same time.
#[test]
fn the_wait_for_the_end_knows_the_hold_of_the_mock() {
    let line = format!(
        "const HOLD: Duration = Duration::from_secs({});",
        MOCK_HOLD.as_secs()
    );
    assert!(
        include_str!("../../src/bin/zendo-mock-panic/main.rs").contains(&line),
        "the mock program has no {line:?}"
    );
}

/// The test program with `mode` and the folder of `name`: it ends by a panic that says `said`,
/// with a failure, after the terminal went back, and the folder is as it was. Gives the report.
fn ends_by_a_panic(mode: &str, name: &str, said: &str) -> String {
    let (dir, log, after) = folder_of_a_panic(name);
    let before = files_of(&dir);
    let (log_arg, after_arg) = (log.display().to_string(), after.display().to_string());
    let Program {
        mut child,
        screen,
        wrote,
        read_all,
        ..
    } = match mode {
        "ordered" | "plain" | "worker" | "loop-probe" => {
            in_terminal(panic_probe::on_a_terminal(mode, &log), true)
        }
        _ => panics_with(&[mode, &log_arg, &after_arg], true),
    };
    // In the mode `drop` the loop waits up to `HOLD` of the program for the hook, and the hook
    // then holds up to `HOLD` and names what the loop did: the wait for the end is both and
    // `WITHIN`, so those words reach the test.
    until_within(
        "the program ends",
        2 * MOCK_HOLD + common::waits::WITHIN,
        &screen,
        || child.try_wait().unwrap().is_some(),
    );
    assert!(
        !child.wait().unwrap().success(),
        "{mode}: the panic did not end the program with a failure"
    );
    until("the terminal read the end of the output", &screen, || {
        read_all.load(Ordering::SeqCst)
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert!(
        !output.contains("the loop draws on") && !after.exists(),
        "{mode}: the program went on after the panic: {output:?}"
    );
    assert_eq!(files_of(&dir), before, "{mode}: a file changed");
    let left = output
        .rfind(LEAVE_SCREEN)
        .unwrap_or_else(|| panic!("{mode}: the program did not leave the alternate screen"));
    for part in [said, "The text since the last save is lost."] {
        assert!(
            output.rfind(part).is_some_and(|message| message > left),
            "{mode}: {part:?} is not printed after the screen went back: {output:?}"
        );
    }
    assert_eq!(
        output.matches("zendo stopped because of a defect").count(),
        1,
        "{mode}: one message: {output:?}"
    );
    let reports = fs::read_to_string(&log).unwrap();
    let _ = fs::remove_dir_all(dir);
    reports
}

// FAIL-9, FAIL-10, FAIL-8 (ADR 0044, Verification): a panic of a command in the lane of the
// commands in order ends the program, as a panic of the loop does.
#[test]
fn a_panic_of_a_command_in_order_ends_the_program() {
    let said = "a panic of a command for the test of the terminal";
    let reports = ends_by_a_panic("ordered", "panic-ordered", said);
    assert!(reports.contains("thread: zendo-ordered"), "{reports}");
    no_write_after_the_panic("ordered", &reports);
}

/// The hook of the panic stops the writes first: the write that the program of `mode` tries in
/// the hook, as a thread that still runs would, does not start (FAIL-9).
fn no_write_after_the_panic(mode: &str, reports: &str) {
    assert!(
        reports.contains("a write after the panic: Err(") && reports.contains("no write starts"),
        "{mode}: {reports}"
    );
}

// FAIL-9, FAIL-10, FAIL-8 (ADR 0044, Verification): a panic of a command on a thread of its own
// ends the program.
#[test]
fn a_panic_of_a_command_on_its_own_thread_ends_the_program() {
    let said = "a panic of a command for the test of the terminal";
    let reports = ends_by_a_panic("plain", "panic-plain", said);
    assert_eq!(reports.matches("\npanic: ").count(), 1, "{reports}");
    no_write_after_the_panic("plain", &reports);
}

// FAIL-9 (ADR 0044, Verification): the hook of a panic of the loop, and of any other thread,
// which stands for a worker, stops the writes first, as the hook of a panic of a command does.
#[test]
fn the_hook_of_any_thread_stops_the_writes_first() {
    for (mode, said) in [
        ("worker", "a panic of a thread for the test of the terminal"),
        (
            "loop-probe",
            "a panic of the loop for the test of the terminal",
        ),
    ] {
        let reports = ends_by_a_panic(mode, &format!("panic-{mode}"), said);
        assert_eq!(reports.matches("\npanic: ").count(), 1, "{mode}: {reports}");
        no_write_after_the_panic(mode, &reports);
    }
}

// FAIL-13: the loop that ends while the hook of a panic of another thread runs waits for the end
// of the program by that panic: it does not go on to its own end, with the status of a success.
#[test]
fn the_loop_that_ends_during_a_panic_waits_for_its_end() {
    let said = "a panic of a thread for the test of the terminal";
    let reports = ends_by_a_panic("drop", "panic-drop", said);
    assert_eq!(reports.matches("\npanic: ").count(), 1, "{reports}");
    // The hook of the program returned only when the loop waited in the drop of its guard, at the
    // point that holds it back, or went on behind it.
    assert!(reports.contains("the loop: waits for the end"), "{reports}");
}

// FAIL-9 (ADR 0044): after the stop of a panic, each way of `zendo::atomic` to change a file of
// the user refuses, also under a lock that was taken before, and the executor of the program
// performs no command, in order or on a thread of its own: the folder is as it was.
#[test]
fn nothing_writes_after_the_stop_of_a_panic() {
    let (dir, _, _) = folder_of_a_panic("panic-stopped");
    let before = files_of(&dir);
    let answers = dir.with_extension("answers");
    let output = panic_probe::as_a_process("stopped", &answers, &dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let said = fs::read_to_string(&answers).unwrap_or_default();
    let _ = fs::remove_file(&answers);
    let tried: Vec<&str> = said.lines().collect();
    assert_eq!(tried.len(), 6, "{said}");
    for line in tried {
        assert!(line.contains("no write starts"), "a write started: {said}");
    }
    assert_eq!(
        files_of(&dir),
        before,
        "a command or a write changed the folder"
    );
    let _ = fs::remove_dir_all(dir);
}

// FAIL-9, FAIL-11 (ADR 0044): with a terminal that takes no byte, the way back and the message
// block; the program still ends, at the limit of the end, with a failure, and the report is in
// its file: it is written before the way back, and before the limit starts, which counts only the
// way back and the message. The report of the program says whether the limit ran while it was
// written: a limit that ran could end the program before the report, on a busy machine. The
// program finds a full terminal with poll(2): the test runs on Linux.
#[cfg(target_os = "linux")]
#[test]
fn a_terminal_that_takes_no_byte_does_not_hold_the_end() {
    let (dir, log, _) = folder_of_a_panic("panic-blocked");
    let full = dir.join(".zendo-full");
    let (full_arg, log_arg) = (full.display().to_string(), log.display().to_string());
    let Program {
        mut child, screen, ..
    } = panics_with(&["writer", &full_arg, &log_arg], false);
    until("the terminal is full and the loop panics", &screen, || {
        full.exists()
    });
    until(
        "the program ends with a terminal that never reads",
        &screen,
        || child.try_wait().unwrap().is_some(),
    );
    assert!(!child.wait().unwrap().success());
    let reports = fs::read_to_string(&log).unwrap_or_default();
    assert!(
        reports.contains("panic: a panic of the loop while the writer writes"),
        "the report is not there: {reports:?}"
    );
    assert!(
        reports.contains("the limit of the end: not yet"),
        "the limit of the end ran while the report was written: {reports:?}"
    );
    let _ = fs::remove_dir_all(dir);
}

// FAIL-9, FAIL-12, FAIL-13 (ADR 0044): a write of the report that never returns does not keep the
// program alive: the limit of the report ends it with the status of a panic, and no step after
// the report ran: the terminal did not go back, and no message came.
#[test]
fn a_report_that_never_ends_does_not_hold_the_end() {
    let (dir, log, _) = folder_of_a_panic("panic-stuck");
    let log_arg = log.display().to_string();
    let Program {
        mut child,
        screen,
        wrote,
        ..
    } = panics_with(&["stuck", &log_arg], true);
    until(
        "the program ends with a report that never ends",
        &screen,
        || child.try_wait().unwrap().is_some(),
    );
    assert_eq!(child.wait().unwrap().exit_code(), 101);
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert!(
        !output.contains(LEAVE_SCREEN) && !output.contains("The report is in"),
        "a step after the report ran: {output:?}"
    );
    let _ = fs::remove_dir_all(dir);
}

// FAIL-9, FAIL-10: two threads that panic at the same moment end the program once: one message,
// one report, and a failure as the exit status.
#[test]
fn two_panics_at_once_end_the_program_once() {
    let said = "a panic of a thread for the test of the terminal";
    let reports = ends_by_a_panic("two", "panic-two", said);
    assert_eq!(reports.matches("\npanic: ").count(), 1, "{reports}");
}

// FAIL-11: the report of a panic is in the file of the reports, with the text of the panic, its
// place, the thread, the version and a trace; the panic of a later run adds a second report.
#[test]
fn each_panic_adds_its_report_to_the_file() {
    let (dir, log, _) = folder_of_a_panic("panic-reports");
    let log_arg = log.display().to_string();
    for _ in 0..2 {
        let Program {
            mut child, screen, ..
        } = panics_with(&["loop", &log_arg], true);
        until("the program ends", &screen, || {
            child.try_wait().unwrap().is_some()
        });
    }
    let reports = fs::read_to_string(&log).unwrap();
    assert_eq!(
        reports
            .matches("panic: a panic of the loop for the test of the terminal")
            .count(),
        2,
        "{reports}"
    );
    for part in [
        concat!("--- zendo ", env!("CARGO_PKG_VERSION")),
        "place: src/bin/zendo-mock-panic/main.rs:",
        "thread: main",
        "trace:",
    ] {
        assert!(reports.contains(part), "{part:?} is not in {reports}");
    }
    let _ = fs::remove_dir_all(dir);
}

// FAIL-12: a file of the reports that cannot be written does not take the panic from the
// message: the place of the reports is under a file, which is no folder.
#[test]
fn a_report_that_cannot_be_written_leaves_the_message() {
    let (dir, _, _) = folder_of_a_panic("panic-no-report");
    let log_arg = dir.join("note.md/panic.log").display().to_string();
    let before = files_of(&dir);
    let Program {
        mut child,
        screen,
        wrote,
        read_all,
        ..
    } = panics_with(&["loop", &log_arg], true);
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    until("the terminal read the end of the output", &screen, || {
        read_all.load(Ordering::SeqCst)
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert!(
        output.contains("a panic of the loop for the test of the terminal")
            && output.contains(&format!("zendo could not write the report to {log_arg}")),
        "{output:?}"
    );
    assert!(!child.wait().unwrap().success());
    assert_eq!(files_of(&dir), before);
    let _ = fs::remove_dir_all(dir);
}

/// Whether a `use` item of `text` brings `zendo::runtime::terminal` under its own name.
fn takes_terminal(text: &str) -> bool {
    fn leaves(prefix: &mut Vec<String>, tree: &syn::UseTree, out: &mut Vec<Vec<String>>) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                leaves(prefix, &p.tree, out);
                prefix.pop();
            }
            syn::UseTree::Name(n) => out.push(
                prefix
                    .iter()
                    .cloned()
                    .chain([n.ident.to_string()])
                    .collect(),
            ),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| leaves(prefix, item, out)),
            syn::UseTree::Rename(_) | syn::UseTree::Glob(_) => {}
        }
    }
    let mut out = Vec::new();
    for item in syn::parse_file(text).unwrap().items {
        if let syn::Item::Use(used) = item {
            leaves(&mut Vec::new(), &used.tree, &mut out);
        }
    }
    out.iter()
        .any(|path| path == &["zendo", "runtime", "terminal"])
}

// The exact forms: a path that ends as the guard does, and a new name for another module, are not
// the guard of zendo (issue #304).
#[test]
fn the_guard_is_found_only_in_its_exact_form() {
    assert!(takes_terminal("use zendo::runtime::{clock, terminal};"));
    assert!(!takes_terminal("use zendo::runtime::{other as terminal};"));
    assert!(!takes_terminal("use zendo::runtime::x_terminal;"));
}

/// FAIL-9, FAIL-11: the program `name`, with the lines `code`, sets the end by a panic before it
/// takes the terminal at the line `at`, and names the file of its reports between the two.
fn ends_by_a_panic_first(name: &str, code: &[&str], at: usize) {
    let ends = code
        .iter()
        .position(|line| *line == "terminal::Restore::ends_by_panic();")
        .unwrap_or_else(|| panic!("{name} does not end by a panic"));
    assert!(ends < at, "{name} sets the end by a panic too late");
    assert!(
        code[ends..at]
            .iter()
            .any(|line| line.starts_with("terminal::Restore::reports_in(")),
        "{name} names no file for the reports of its panics"
    );
    // zendo itself adds each report with the function of its state, which has its own test.
    let zendo =
        "terminal::Restore::reports_in(state::panic_log(&cfg.root), state::add_report, VERSION);";
    assert!(
        name != "src/main.rs" || code.contains(&zendo),
        "{name} does not add its reports with `state::add_report`"
    );
    // FAIL-13: the end of `main` waits for the end by a panic of another thread, behind the drop
    // of the guard and before it gives its result.
    let line = |text: &str| code.iter().position(|line| *line == text);
    let (dropped, waits, gives) = (
        line("drop(restore);"),
        line("terminal::Restore::wait_for_the_end();"),
        line("result?;"),
    );
    assert!(
        name != "src/main.rs" || (dropped < waits && waits < gives && dropped.is_some()),
        "{name} can end with the status of a success while a panic ends it"
    );
}

// FAIL-8: zendo arms the guard of the terminal directly after it takes the terminal, before
// the modes go on; the test program above holds the terminal in the same order.
#[test]
fn zendo_arms_the_guard_of_the_terminal() {
    // `terminal` is `zendo::runtime::terminal`, which each file takes with a `use` under
    // its own name (issue #304).
    let (arm, on) = (
        "let restore = terminal::Restore::arm();",
        "terminal::terminal_on();",
    );
    for (name, text) in [
        ("src/main.rs", include_str!("../../src/main.rs")),
        (
            "src/bin/zendo-mock-panic/main.rs",
            include_str!("../../src/bin/zendo-mock-panic/main.rs"),
        ),
    ] {
        let code: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//") && !line.is_empty())
            .collect();
        assert!(
            takes_terminal(text),
            "{name} takes `zendo::runtime::terminal` as `terminal`"
        );
        let at = code
            .iter()
            .position(|line| line.ends_with("ratatui::init();"))
            .unwrap_or_else(|| panic!("{name} takes the terminal"));
        assert!(
            code[at + 1] == arm && code[at + 2] == on,
            "{name}: {:?}",
            &code[at..at + 3]
        );
        ends_by_a_panic_first(name, &code, at);
        assert!(
            !text.contains(concat!("ZENDO_TEST", "_PANIC")),
            "{name} reads a variable that makes it panic"
        );
        // The guard has a name, so it lives until its `drop`, which is the only one.
        assert_eq!(
            code.iter()
                .filter(|line| line.contains("drop(restore)"))
                .count(),
            1,
            "{name} drops the guard once"
        );
    }
    // In zendo the guard lives until the loop ended: the one `drop` comes after `run`.
    let main: Vec<&str> = include_str!("../../src/main.rs")
        .lines()
        .map(str::trim)
        .collect();
    let (run, drop) = (
        main.iter().position(|line| {
            line.split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':')
                .any(|word| word == "terminal::run")
                && line.ends_with(".await;")
        }),
        main.iter().position(|line| *line == "drop(restore);"),
    );
    assert!(
        run.is_some() && drop.is_some_and(|drop| Some(drop) > run),
        "the loop at the line {run:?}, the drop of the guard at {drop:?}"
    );
    assert!(
        !include_str!(
            "../../crates/zendo-platform/src/runtime/platform/event_loop/terminal_panic.rs"
        )
        .contains("env::var"),
        "the guard reads no variable of the environment"
    );
}

// FAIL-8 (S81-1, S81-9, S81-10): a panic of the loop while the writer of the frames is blocked in
// the middle of a frame, on a terminal that does not read: the terminal goes back once, with the
// cursor shown, and after it comes only the failure: no byte of a frame, no bell. The terminal
// reads when the program found it full and panics. The program makes its mark before the panic,
// so the terminal can read before the way back took it: the writer can then write more of its
// frames before the way back, which the test allows; after the way back no frame may come. The
// program finds a full terminal with poll(2), which on macOS does not take a terminal: the test
// runs on Linux.
#[cfg(target_os = "linux")]
#[test]
fn no_frame_comes_after_the_terminal_went_back() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-program-blocked-{}", test_folder::tag())),
    );
    fs::create_dir_all(&dir).unwrap();
    let full = dir.join("full");
    let program = panics_blocked(&full);
    until(
        "the terminal is full and the loop panics",
        &program.screen,
        || full.exists(),
    );
    read(&program, true);
    let Program {
        mut child,
        screen,
        wrote,
        read_all,
        ..
    } = program;
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let said = "a panic of the loop while the writer writes";
    until("the failure is printed", &screen, || {
        String::from_utf8_lossy(&wrote.lock().unwrap()).contains(said)
    });
    until("the terminal read the end of the output", &screen, || {
        read_all.load(Ordering::SeqCst)
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    let left = output
        .find(LEAVE_SCREEN)
        .expect("the program left the alternate screen");
    let after = &output[left + LEAVE_SCREEN.len()..];
    assert!(
        !after.contains(['\x1b', '\x07']),
        "a frame came after the terminal went back: {after:?}"
    );
    assert!(
        after.trim_start().starts_with("thread "),
        "only the failure comes after the terminal went back: {after:?}"
    );
    assert_eq!(output.matches(LEAVE_SCREEN).count(), 1, "{output:?}");
    let back = output[..left]
        .rfind('\x18')
        .expect("the way back cancels a sequence that a frame left open");
    for off in MODES_OFF.iter().chain(&[SHOW_CURSOR]) {
        assert!(
            output[back..left].contains(off),
            "the way back has {off:?}: {:?}",
            &output[back..left]
        );
    }
    assert!(
        !output[back..left].contains("\x1b[38;5;"),
        "no cell of a frame inside the way back: {:?}",
        &output[back..left]
    );
}

// RESP-1, FRAME-7 (S81-3): the program with its log of actions on: an action of a key gets its
// event with the time that the user waited, which ends when the writer of the frames wrote the
// frame of its result.
#[test]
fn an_action_gets_the_time_to_its_frame() {
    let (dir, root) = place("waits");
    let home = dir.join("home/.zendo/config.toml");
    let config = fs::read_to_string(&home)
        .unwrap()
        .replace("stats = false", "stats = true");
    fs::write(&home, config).unwrap();
    let Program {
        mut child,
        mut keys,
        screen,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    // `i` starts write mode, an action of the keymap; `esc` goes back.
    keys.write_all(b"i").unwrap();
    keys.flush().unwrap();
    until("write mode shows", &screen, || shows("WRITE"));
    keys.write_all(b"\x1b").unwrap();
    keys.flush().unwrap();
    until("read mode shows", &screen, || {
        shows("READ") && !shows("WRITE")
    });
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let data = dir.join("data/zendo");
    // The program has ended, and the thread of its writer with it: waiting longer (`read_when`)
    // cannot bring a batch that the exit did not write. The exit writes its batch within its
    // limit of 1 s (TELEM-9), which a heavy load of the machine can miss; the test reads what
    // the exit wrote, as a user finds it.
    let events = telemetry::read(&data);
    assert!(
        events.iter().any(|event| event["wait_ms"].is_u64()),
        "an action with its wait: {events:?}"
    );
    let _ = fs::remove_dir_all(dir);
}

// FAIL-8 (S81-1, S81-14, S81-35): on a terminal, the writer of the frames writes its frames and
// its bytes through a terminal of its own that does not block, and holds it for each write;
// stdout stays as the shell has it.
#[test]
fn the_writer_writes_through_a_terminal_of_its_own() {
    let Program {
        mut child,
        screen,
        wrote,
        ..
    } = panics("tty");
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    until("the program tells its writer", &screen, || {
        String::from_utf8_lossy(&wrote.lock().unwrap()).contains("stdout blocks")
    });
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert!(output.contains("writer: EachWrite, its output blocks: false, its frames block: false, stdout blocks: true"), "{output:?}");
}

/// The color resets that end each frame of ratatui.
const FRAME_END: &str = "\x1b[39m\x1b[49m\x1b[59m\x1b[0m";

/// The cursor that a frame of ratatui sets at the start of `text`: hidden, or shown at a place.
fn cursor_of(text: &str) -> Option<&str> {
    const HIDE: &str = "\x1b[?25l";
    const SHOW_AT: &str = "\x1b[?25h\x1b[";
    if text.starts_with(HIDE) {
        return Some(&text[..HIDE.len()]);
    }
    let place = text.strip_prefix(SHOW_AT)?;
    let end = place.find('H')?;
    place[..end]
        .chars()
        .all(|c| c.is_ascii_digit() || c == ';')
        .then(|| &text[..SHOW_AT.len() + end + 1])
}

/// The frames of `output` that sent no cell and the cursor of the frame before again: the end of
/// a frame right after the cursor of the frame before, then the same cursor (FRAME-4).
fn equal_frames(output: &str) -> usize {
    output
        .match_indices(FRAME_END)
        .filter(|(at, _)| {
            cursor_of(&output[at + FRAME_END.len()..])
                .is_some_and(|cursor| output[..*at].ends_with(cursor))
        })
        .count()
}

// FRAME-4 (issue #152): a move of the mouse that changes nothing on the screen writes nothing to
// the terminal: no frame with no cell that sets the same cursor again. The moves go before a key
// that changes the screen, and the loop takes the input in its order: when the key shows, each move
// was handled.
#[test]
fn a_move_of_the_mouse_that_changes_nothing_writes_nothing() {
    let before_the_fix = "\x1b[?25h\x1b[3;23H\x1b[39m\x1b[49m\x1b[59m\x1b[0m\x1b[?25h\x1b[3;23H";
    assert_eq!(
        equal_frames(before_the_fix),
        1,
        "the check finds the frame that a move wrote before the fix"
    );
    let (dir, root) = place("still-mouse");
    let Program {
        mut child,
        mut keys,
        screen,
        wrote,
        ..
    } = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    // Moves with no button, as SGR reports of the mouse, over the note and the panes beside it.
    let moves: String = (0..40)
        .map(|n| format!("\x1b[<35;{};{}M", 10 + 2 * n, 5 + n % 20))
        .collect();
    keys.write_all(moves.as_bytes()).unwrap();
    keys.write_all(b"iQQ\x1b").unwrap();
    keys.flush().unwrap();
    until("the key after the moves shows", &screen, || shows("QQ"));
    let output = String::from_utf8_lossy(&wrote.lock().unwrap()).into_owned();
    assert_eq!(
        equal_frames(&output),
        0,
        "a frame with no change went to the terminal"
    );
    keys.write_all(b"\x11").unwrap();
    keys.flush().unwrap();
    until("the program ends", &screen, || {
        child.try_wait().unwrap().is_some()
    });
    let _ = fs::remove_dir_all(dir);
}
