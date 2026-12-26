use super::{
    Arc, Cli, CommandBuilder, Hooks, Inbox, Instant, Path, Tell, agent_env_for_shell, for_terminal,
};
use crate::core::shared::session::{Message, State};
use crate::runtime::platform::budget as runtime_budget;
use rustix::process;
use rustix::process::{Pid, Signal};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Weak, mpsc};
use std::time::Duration;
use std::{fs, thread};
use tokio::sync::Notify;
use zendo_test_support::test_folder;
use zendo_test_support::testing;
use zendo_test_support::testing::waits;

// TERM-76: the terminal of zendo is not a VTE terminal: the shell does not get `VTE_VERSION`, so
// `/etc/profile.d/vte.sh` adds no marks of its own to the shell.
#[test]
fn a_shell_gets_no_vte_version() {
    let mut b = CommandBuilder::new("sh");
    b.env("VTE_VERSION", "7806");
    for_terminal(&mut b, Path::new("/"), None);
    assert_eq!(b.get_env("VTE_VERSION"), None);
    assert_eq!(
        b.get_env("TERM").and_then(|t| t.to_str()),
        Some("xterm-256color")
    );
}

// ENV-1, TERM-77: the shell of a terminal gets the variables of the agents, but not the ones that
// select its startup files: those stay as zendo has them.
#[test]
fn a_shell_gets_the_agent_env_without_the_startup_variables() {
    let env = [
        ("CLAUDE_CONFIG_DIR", "/work"),
        ("ZDOTDIR", "/z"),
        ("ENV", "/e"),
        ("BASH_ENV", "/b"),
    ];
    let env = env
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut b = CommandBuilder::new("sh");
    let before = ["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(OsStr::to_os_string));
    agent_env_for_shell(&mut b, &env);
    assert_eq!(
        b.get_env("CLAUDE_CONFIG_DIR").and_then(|v| v.to_str()),
        Some("/work")
    );
    assert_eq!(
        ["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(OsStr::to_os_string)),
        before
    );
}

/// The budget of a step of the loop, in this build: a build with debug checks is slower than the
/// budget allows the program, as for the cycles of the loop (S81-34).
fn budget() -> Duration {
    runtime_budget::BUDGET * if cfg!(debug_assertions) { 3 } else { 1 }
}

/// A fifo at `path`: a program of the test waits at it (`read x < path`) until the test opens it
/// (`open_gate`), or reads it until the test closes it.
fn fifo(path: &Path) {
    waits::fifo(path);
}

/// The fifo `path` opened for writing, once a reader has it open, at most `WITHIN`; the failure
/// names `what`. A reader that waits at its open goes on; its reads wait until the file closes.
fn writer_of(path: &Path, what: &str) -> fs::File {
    use rustix::fs::{Mode, OFlags, open};
    let mut writer = None;
    waits::wait_until(what, || {
        writer = open(
            path,
            OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok();
        writer.is_some()
    });
    writer.map(fs::File::from).expect("the fifo is open")
}

/// Lets a program that waits at the fifo `path` go on: it reads the end of the file.
fn open_gate(path: &Path) {
    drop(writer_of(
        path,
        &format!("a program waits at the gate {}", path.display()),
    ));
}

/// A clean folder of the test `name`: an interrupted earlier run leaves nothing.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::temp(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Kills the process `pid` of a test that may still run.
fn kill(pid: u32) {
    if let Some(pid) = Pid::from_raw(i32::try_from(pid).unwrap_or(0)) {
        let _ = process::kill_process(pid, Signal::KILL);
    }
}

/// Waits until the file `path` has at least `len` bytes, at most `WITHIN`.
fn grown(path: &Path, len: usize, what: &str) {
    waits::wait_until(what, || {
        fs::metadata(path).is_ok_and(|m| usize::try_from(m.len()).unwrap_or(0) >= len)
    });
}

// S81-33, BUDGET-1: a paste into a terminal whose program does not read waits in the queue of
// the terminal, not on the loop: the write returns within the budget, and the program gets every
// byte in order once it reads. The program reads only after the test opens its gate.
#[test]
fn a_paste_waits_for_a_program_that_does_not_read() {
    let dir = folder("zendo-pty-paste");
    let lines: String = (0..1600)
        .map(|n| format!("line {n:05} of the paste, with some words after it\n"))
        .collect();
    let mut run = 0;
    // The bound on the time of the write: the first of three runs within it counts.
    testing::within_three_runs_now(|| {
        run += 1;
        let (gate, out) = (
            dir.join(format!("gate-{run}")),
            dir.join(format!("got-{run}.txt")),
        );
        fifo(&gate);
        let mut b = CommandBuilder::new("sh");
        b.args([
            "-c",
            &format!("read x < '{}'; cat > '{}'", gate.display(), out.display()),
        ]);
        b.cwd(&dir);
        let cli = Cli::start(
            b,
            (24, 80),
            (Arc::new(Notify::new()), Tell::nowhere()),
            None,
        )
        .expect("a program in a terminal");
        // The time of this thread without its waits for a CPU, as the budget measures the loop: on a
        // loaded machine the write counts its own work and any wait for the program, not the turns of
        // other programs.
        runtime_budget::without_stalls(testing::stalled);
        let start = runtime_budget::start();
        cli.write(lines.as_bytes());
        let took = runtime_budget::end().saturating_duration_since(start);
        // The end of the input: cat ends, and its file is whole. This write can wait a moment for
        // the screen, which the thread of the output holds while it reads the echo of the paste; it
        // does not wait for the program, which reads only after it.
        let (wrote, ended) = mpsc::channel();
        let writer = thread::spawn(move || {
            cli.write(b"\x04");
            let _ = wrote.send(());
            cli
        });
        let returned = ended.recv_timeout(waits::WITHIN).is_ok();
        open_gate(&gate);
        assert!(returned, "the end of the input waited for the program");
        let cli = writer.join().unwrap();
        grown(&out, lines.len(), "the program reads the whole paste");
        assert_eq!(
            fs::read_to_string(&out).ok().as_deref(),
            Some(lines.as_str()),
            "every byte, in order"
        );
        drop(cli);
        testing::over("the write of the paste", took, budget())
    });
    let _ = fs::remove_dir_all(&dir);
}

// S81-38, S81-46: the answer to a question of the program about the cursor goes to its input in
// order: after the bytes that the terminal sent before the question, also the ones that still wait
// in the queue of the input.
#[test]
fn the_answer_to_a_question_of_the_program_comes_after_the_input_before_it() {
    let dir = folder("zendo-pty-query");
    let (got, ready, gate) = (dir.join("got"), dir.join("ready"), dir.join("gate"));
    fifo(&gate);
    let mut b = CommandBuilder::new("sh");
    let paste: Vec<u8> = (0..1600)
        .flat_map(|n| format!("line {n:05} of the paste, with some words after it\r").into_bytes())
        .collect();
    let want = paste.len() + 6;
    b.args([
        "-c",
        &format!(
            "stty raw -echo; : > '{}'; read x < '{}'; printf '\\033[6n'; head -c {want} > '{}'",
            ready.display(),
            gate.display(),
            got.display()
        ),
    ]);
    b.cwd(&dir);
    let cli = Cli::start(
        b,
        (24, 80),
        (Arc::new(Notify::new()), Tell::nowhere()),
        None,
    )
    .expect("a program in a terminal");
    // The paste fills the input of the terminal before the question: most of it waits in the
    // queue, and the answer waits behind it (S81-46). The terminal is raw before the paste.
    waits::wait_until("the terminal of the program is raw", || ready.exists());
    cli.write(&paste);
    open_gate(&gate);
    grown(&got, want, "the program reads the paste and the answer");
    let expected = [paste.as_slice(), b"\x1b[1;1R"].concat();
    assert!(
        fs::read(&got).is_ok_and(|bytes| bytes == expected),
        "the whole paste, then the answer"
    );
    drop(cli);
    let _ = fs::remove_dir_all(&dir);
}

// S81-37: a terminal that stops or goes, or whose program ends, while a paste waits for it ends the
// threads of its input and its output, with the paste: nothing of it stays until zendo ends. The
// threads of each terminal hold its flag: the test counts the holders of its own terminals only,
// so other tests in the process do not count (S81-48).
#[test]
fn the_input_of_a_closed_terminal_goes_with_it() {
    let dir = folder("zendo-pty-closed");
    let gate = dir.join("gate");
    fifo(&gate);
    let paste: String = (0..1600)
        .map(|n| format!("line {n:05} of the paste, with some words after it\n"))
        .collect();
    let start = |script: &str| {
        let mut b = CommandBuilder::new("sh");
        b.args(["-c", script]);
        let cli = Cli::start(
            b,
            (24, 80),
            (Arc::new(Notify::new()), Tell::nowhere()),
            None,
        )
        .expect("a program in a terminal");
        cli.write(paste.as_bytes());
        cli
    };
    // The programs do not end by themselves: only the stop, the drop and the gate of the test end
    // them or their input (S81-44); the test ends the programs after the check.
    let (stopped, ends, dropped) = (
        start("sleep 1000"),
        start(&format!("read x < '{}'", gate.display())),
        start("sleep 1000"),
    );
    let left = [stopped.pid(), dropped.pid()].map(|pid| pid.expect("a program"));
    let threads = [stopped.threads(), ends.threads(), dropped.threads()];
    assert!(
        threads.iter().all(|t| t.strong_count() == 4),
        "the terminal and its three threads hold each flag"
    );
    stopped.stop();
    drop(dropped);
    open_gate(&gate);
    // The terminal that keeps its `Cli` holds its flag still.
    let left_over = || threads.iter().map(Weak::strong_count).collect::<Vec<_>>();
    let until = Instant::now() + waits::WITHIN;
    while left_over() != [0, 1, 0] && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    let held = left_over();
    left.into_iter().for_each(kill);
    assert_eq!(
        held,
        [0, 1, 0],
        "a stopped terminal, a program that ended and a dropped terminal keep no thread"
    );
    drop(ends);
    let _ = fs::remove_dir_all(&dir);
}

/// A terminal of `script` whose changes come to the test, keyed `id`; with `hooks`, a session.
fn told(
    script: &str,
    id: u64,
    hooks: Option<Hooks>,
) -> (Cli, Receiver<(u64, super::super::watch::Change)>) {
    let mut b = CommandBuilder::new("sh");
    b.args(["-c", script]);
    let (to, changes) = mpsc::channel();
    let tell = Tell {
        id,
        to,
        wake: Arc::default(),
    };
    (
        Cli::start(b, (24, 80), (Arc::default(), tell), hooks).expect("a program in a terminal"),
        changes,
    )
}

/// The changes that came within `wait`, until one matches `until`.
fn changes_until(
    changes: &Receiver<(u64, super::super::watch::Change)>,
    wait: Duration,
    until: impl Fn(&super::super::watch::Change) -> bool,
) -> Vec<(u64, super::super::watch::Change)> {
    let end = Instant::now() + wait;
    let mut got = Vec::new();
    while let Ok(change) = changes.recv_timeout(end.saturating_duration_since(Instant::now())) {
        let done = until(&change.1);
        got.push(change);
        if done {
            break;
        }
    }
    got
}

// ASYNC-1, BUDGET-1: the stop of a terminal does not wait for its program, also one that does not
// end at a hang-up: the thread that waits for it ends it, and tells its end with the id of the
// terminal.
#[test]
fn a_stop_does_not_wait_for_the_program() {
    let dir = folder("zendo-pty-stop");
    let mark = dir.join("ignores");
    // The bound on the time of the stop: the first of three runs within it counts.
    testing::within_three_runs_now(|| {
        let _ = fs::remove_file(&mark);
        // The program writes the mark after its trap: then it ignores the hang-up.
        let (cli, changes) = told(
            &format!("trap '' HUP; echo > '{}'; sleep 1000", mark.display()),
            7,
            None,
        );
        let pid = cli.pid().expect("a program");
        waits::wait_until("the program ignores the hang-up", || mark.exists());
        // The time of this thread without its waits for a CPU, as for the paste above.
        runtime_budget::without_stalls(testing::stalled);
        let start = runtime_budget::start();
        cli.stop();
        let took = runtime_budget::end().saturating_duration_since(start);
        let got = changes_until(&changes, waits::WITHIN, |c| {
            matches!(c, super::super::watch::Change::Ended)
        });
        assert!(
            matches!(got.last(), Some((7, super::super::watch::Change::Ended))),
            "{got:?}"
        );
        let gone = Pid::from_raw(i32::try_from(pid).unwrap_or(0))
            .is_none_or(|pid| process::test_kill_process(pid).is_err());
        assert!(gone, "the program ended");
        testing::over("the stop", took, budget())
    });
}

// ASYNC-1, SESSIONS-17, ATTN-1, CLIMSG-1: the hooks of a session write its state and its messages:
// the thread of its terminal tells the new state, the end of the turn and the message, with no
// ask of the loop; the end of the program comes by itself too. The program goes on from each
// state when the test has seen the thread look at it.
#[test]
fn a_session_tells_its_hooks_and_its_end() {
    use super::super::watch::Change;
    let dir = folder("zendo-pty-told");
    let (state, messages, turn, end) = (
        dir.join("1.state"),
        dir.join("1.messages"),
        dir.join("turn"),
        dir.join("end"),
    );
    [&turn, &end].into_iter().for_each(|gate| fifo(gate));
    let prompt = r#"{"hook_event_name":"UserPromptSubmit","prompt":"hello"}"#;
    let script = format!(
        "printf works > '{s}'; read x < '{t}'; printf '%s\\n' '{prompt}' >> '{m}'; printf idle > '{s}'; read x < '{e}'",
        s = state.display(),
        m = messages.display(),
        t = turn.display(),
        e = end.display()
    );
    let hooks = Hooks {
        state: state.clone(),
        inbox: Some(Inbox::new(messages)),
    };
    let (cli, changes) = told(&script, 3, Some(hooks));
    // Two looks after the word is in the file: the second began after it, and read it.
    waits::wait_until("the hook writes works", || {
        fs::read_to_string(&state).is_ok_and(|w| w == "works")
    });
    let looked = cli.looks();
    waits::wait_until("two looks at the word works", || cli.looks() >= looked + 2);
    open_gate(&turn);
    let told = RefCell::new(Vec::new());
    let has = |got: &[(u64, Change)], f: &dyn Fn(&Change) -> bool| got.iter().any(|(_, c)| f(c));
    let idle = |c: &Change| matches!(c, Change::Seen(seen) if seen.state == State::Idle);
    let message =
        |c: &Change| matches!(c, Change::Messages(m) if *m == [Message::Prompt("hello".into())]);
    waits::wait_until(
        "the state idle, the end of the turn and the message",
        || {
            told.borrow_mut().extend(changes.try_iter());
            let got = told.borrow();
            has(&got, &idle) && has(&got, &|c| matches!(c, Change::Finished)) && has(&got, &message)
        },
    );
    open_gate(&end);
    let mut got = told.into_inner();
    got.extend(changes_until(&changes, waits::WITHIN, |c| {
        matches!(c, Change::Ended)
    }));
    let kinds: Vec<String> = got.iter().map(|(id, c)| format!("{id} {c:?}")).collect();
    assert!(got.iter().all(|(id, _)| *id == 3), "{kinds:?}");
    assert!(matches!(got.last(), Some((_, Change::Ended))), "{kinds:?}");
    drop(cli);
    let _ = fs::remove_dir_all(&dir);
}

// ASYNC-1, BUDGET-1: a terminal whose program is quiet tells nothing: the loop does not wake for it.
// The test counts the looks of the thread at the quiet terminal.
#[test]
fn a_quiet_terminal_tells_nothing() {
    let (cli, changes) = told("printf ready; sleep 1000", 1, None);
    waits::wait_until("the program printed", || {
        cli.with_screen(|s| s.contents()).contains("ready")
    });
    // Two looks after the output: the second began after it, and knew it.
    let printed = cli.looks();
    waits::wait_until("two looks after the output", || cli.looks() >= printed + 2);
    let before: Vec<_> = changes.try_iter().collect();
    let quiet = cli.looks();
    waits::wait_until("fifteen looks at the quiet terminal", || {
        cli.looks() >= quiet + 15
    });
    let after: Vec<_> = changes.try_iter().collect();
    assert!(after.is_empty(), "before {before:?}, then {after:?}");
    cli.stop();
}

// ASYNC-7, FAIL-1 (S81-56): the thread that reads the output of a program does nothing else: a
// look at the files of the hooks that blocks, as on a file system that hangs, does not stop the
// screen of the terminal. The program prints its second word while the look waits.
#[test]
fn a_look_that_blocks_does_not_stop_the_screen() {
    let dir = folder("zendo-pty-fifo");
    let (state, gate) = (dir.join("1.state"), dir.join("gate"));
    // Its read blocks while the test holds the fifo open and writes nothing.
    fifo(&state);
    fifo(&gate);
    let hooks = Hooks {
        state: state.clone(),
        inbox: None,
    };
    let (cli, _changes) = told(
        &format!(
            "printf first; read x < '{}'; printf second; sleep 1000",
            gate.display()
        ),
        9,
        Some(hooks),
    );
    let held = writer_of(&state, "a look opens the file of the state");
    open_gate(&gate);
    let until = Instant::now() + waits::WITHIN;
    while !cli.with_screen(|s| s.contents()).contains("second") && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    let shown = cli.with_screen(|s| s.contents());
    // The blocked look ends: its writer closes the fifo.
    drop(held);
    cli.stop();
    assert!(shown.contains("second"), "the screen went on: {shown:?}");
    let _ = fs::remove_dir_all(&dir);
}
