use super::*;
use std::time::Duration;

// TERM-76: the terminal of zendo is not a VTE terminal: the shell does not get `VTE_VERSION`, so
// `/etc/profile.d/vte.sh` adds no marks of its own to the shell.
#[test]
fn a_shell_gets_no_vte_version() {
    let mut b = CommandBuilder::new("sh");
    b.env("VTE_VERSION", "7806");
    for_terminal(&mut b, Path::new("/"), None);
    assert_eq!(b.get_env("VTE_VERSION"), None);
    assert_eq!(b.get_env("TERM").and_then(|t| t.to_str()), Some("xterm-256color"));
}

// ENV-1, TERM-77: the shell of a terminal gets the variables of the agents, but not the ones that
// select its startup files: those stay as zendo has them.
#[test]
fn a_shell_gets_the_agent_env_without_the_startup_variables() {
    let env = [("CLAUDE_CONFIG_DIR", "/work"), ("ZDOTDIR", "/z"), ("ENV", "/e"), ("BASH_ENV", "/b")];
    let env = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let mut b = CommandBuilder::new("sh");
    let before = ["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(std::ffi::OsStr::to_os_string));
    agent_env_for_shell(&mut b, &env);
    assert_eq!(b.get_env("CLAUDE_CONFIG_DIR").and_then(|v| v.to_str()), Some("/work"));
    assert_eq!(["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(std::ffi::OsStr::to_os_string)), before);
}

// S81-33, BUDGET-1: a paste into a terminal whose program does not read waits in the queue of
// the terminal, not on the loop: the write returns within the budget, and the program gets every
// byte in order once it reads.
#[test]
fn a_paste_waits_for_a_program_that_does_not_read() {
    let dir = crate::runtime::test_folder::temp("zendo-pty-paste");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("got.txt");
    let mut b = CommandBuilder::new("sh");
    b.args(["-c", &format!("sleep 2; cat > '{}'", out.display())]);
    b.cwd(&dir);
    let cli = Cli::start(b, (24, 80), (Arc::new(tokio::sync::Notify::new()), Tell::nowhere()), None).expect("a program in a terminal");
    let lines: String = (0..1600).map(|n| format!("line {n:05} of the paste, with some words after it\n")).collect();
    let start = Instant::now();
    cli.write(lines.as_bytes());
    // The end of the input: cat ends, and its file is whole.
    cli.write(b"\x04");
    assert!(start.elapsed() < crate::runtime::budget::BUDGET, "the write waited {:?}", start.elapsed());
    let until = Instant::now() + Duration::from_secs(20);
    while std::fs::read_to_string(&out).map_or(true, |got| got.len() < lines.len()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(std::fs::read_to_string(&out).ok().as_deref(), Some(lines.as_str()), "every byte, in order");
    drop(cli);
    let _ = std::fs::remove_dir_all(&dir);
}

// S81-38, S81-46: the answer to a question of the program about the cursor goes to its input in
// order: after the bytes that the terminal sent before the question, also the ones that still wait
// in the queue of the input.
#[test]
fn the_answer_to_a_question_of_the_program_comes_after_the_input_before_it() {
    let dir = crate::runtime::test_folder::temp("zendo-pty-query");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let got = dir.join("got");
    let mut b = CommandBuilder::new("sh");
    let paste: Vec<u8> = (0..1600).flat_map(|n| format!("line {n:05} of the paste, with some words after it\r").into_bytes()).collect();
    let want = paste.len() + 6;
    b.args(["-c", &format!("stty raw -echo; sleep 2; printf '\\033[6n'; head -c {want} > '{}'", got.display())]);
    b.cwd(&dir);
    let cli = Cli::start(b, (24, 80), (Arc::new(tokio::sync::Notify::new()), Tell::nowhere()), None).expect("a program in a terminal");
    // The paste fills the input of the terminal before the question: most of it waits in the
    // queue, and the answer waits behind it (S81-46).
    std::thread::sleep(Duration::from_millis(700));
    cli.write(&paste);
    let until = Instant::now() + Duration::from_secs(20);
    while std::fs::read(&got).map_or(true, |bytes| bytes.len() < want) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let expected = [paste.as_slice(), b"\x1b[1;1R"].concat();
    assert!(std::fs::read(&got).is_ok_and(|bytes| bytes == expected), "the whole paste, then the answer");
    drop(cli);
    let _ = std::fs::remove_dir_all(&dir);
}

// S81-37: a terminal that stops or goes, or whose program ends, while a paste waits for it ends the
// threads of its input and its output, with the paste: nothing of it stays until zendo ends. The
// threads of each terminal hold its flag: the test counts the holders of its own terminals only,
// so other tests in the process do not count (S81-48).
#[test]
fn the_input_of_a_closed_terminal_goes_with_it() {
    let paste: String = (0..1600).map(|n| format!("line {n:05} of the paste, with some words after it\n")).collect();
    let start = |script: &str| {
        let mut b = CommandBuilder::new("sh");
        b.args(["-c", script]);
        let cli = Cli::start(b, (24, 80), (Arc::new(tokio::sync::Notify::new()), Tell::nowhere()), None).expect("a program in a terminal");
        cli.write(paste.as_bytes());
        cli
    };
    // The dropped terminal runs a program that does not end by itself: only the drop ends its input
    // (S81-44); the test ends the program after the check.
    let (stopped, ends, dropped) = (start("sleep 30"), start("sleep 1"), start("sleep 1000"));
    let left = dropped.pid().expect("the program of the dropped terminal");
    let threads = [stopped.threads(), ends.threads(), dropped.threads()];
    std::thread::sleep(Duration::from_millis(300));
    assert!(threads.iter().all(|t| t.strong_count() == 4), "the terminal and its three threads hold each flag");
    stopped.stop();
    drop(dropped);
    // The terminal that keeps its `Cli` holds its flag still.
    let left_over = || threads.iter().map(std::sync::Weak::strong_count).collect::<Vec<_>>();
    let until = Instant::now() + Duration::from_secs(10);
    while left_over() != [0, 1, 0] && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let held = left_over();
    if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(left).unwrap_or(0)) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
    assert_eq!(held, [0, 1, 0], "a stopped terminal, a program that ended and a dropped terminal keep no thread");
    drop(ends);
}

/// A terminal of `script` whose changes come to the test, keyed `id`; with `hooks`, a session.
fn told(script: &str, id: u64, hooks: Option<Hooks>) -> (Cli, std::sync::mpsc::Receiver<(u64, super::super::watch::Change)>) {
    let mut b = CommandBuilder::new("sh");
    b.args(["-c", script]);
    let (to, changes) = std::sync::mpsc::channel();
    let tell = Tell { id, to, wake: Arc::default() };
    (Cli::start(b, (24, 80), (Arc::default(), tell), hooks).expect("a program in a terminal"), changes)
}

/// The changes that came within `wait`, until one matches `until`.
fn changes_until(changes: &std::sync::mpsc::Receiver<(u64, super::super::watch::Change)>, wait: Duration, until: impl Fn(&super::super::watch::Change) -> bool) -> Vec<(u64, super::super::watch::Change)> {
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
    let (cli, changes) = told("trap '' HUP; sleep 1000", 7, None);
    let pid = cli.pid().expect("a program");
    std::thread::sleep(Duration::from_millis(200));
    let start = Instant::now();
    cli.stop();
    assert!(start.elapsed() < crate::runtime::budget::BUDGET, "the stop waited {:?}", start.elapsed());
    let got = changes_until(&changes, Duration::from_secs(10), |c| matches!(c, super::super::watch::Change::Ended));
    assert!(matches!(got.last(), Some((7, super::super::watch::Change::Ended))), "{got:?}");
    let gone = rustix::process::Pid::from_raw(i32::try_from(pid).unwrap_or(0)).is_none_or(|pid| rustix::process::test_kill_process(pid).is_err());
    assert!(gone, "the program ended");
}

// ASYNC-1, SESSIONS-17, ATTN-1, CLIMSG-1: the hooks of a session write its state and its messages:
// the thread of its terminal tells the new state, the end of the turn and the message, with no
// ask of the loop; the end of the program comes by itself too.
#[test]
fn a_session_tells_its_hooks_and_its_end() {
    let dir = crate::runtime::test_folder::temp("zendo-pty-told");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (state, messages) = (dir.join("1.state"), dir.join("1.messages"));
    let prompt = r#"{"hook_event_name":"UserPromptSubmit","prompt":"hello"}"#;
    let script = format!("printf works > '{s}'; sleep 0.5; printf '%s\\n' '{prompt}' >> '{m}'; printf idle > '{s}'; sleep 0.5", s = state.display(), m = messages.display());
    let hooks = Hooks { state, inbox: Some(Inbox::new(messages)) };
    let (cli, changes) = told(&script, 3, Some(hooks));
    let got = changes_until(&changes, Duration::from_secs(15), |c| matches!(c, super::super::watch::Change::Ended));
    let kinds: Vec<String> = got.iter().map(|(id, c)| format!("{id} {c:?}")).collect();
    assert!(got.iter().all(|(id, _)| *id == 3), "{kinds:?}");
    let has = |f: &dyn Fn(&super::super::watch::Change) -> bool| got.iter().any(|(_, c)| f(c));
    use super::super::watch::Change;
    assert!(has(&|c| matches!(c, Change::Seen(seen) if seen.state == crate::session::State::Idle)), "{kinds:?}");
    assert!(has(&|c| matches!(c, Change::Finished)), "{kinds:?}");
    assert!(has(&|c| matches!(c, Change::Messages(m) if *m == [crate::session::Message::Prompt("hello".into())])), "{kinds:?}");
    assert!(matches!(got.last(), Some((_, Change::Ended))), "{kinds:?}");
    drop(cli);
    let _ = std::fs::remove_dir_all(&dir);
}

// ASYNC-1, BUDGET-1: a terminal whose program is quiet tells nothing: the loop does not wake for it.
#[test]
fn a_quiet_terminal_tells_nothing() {
    let (cli, changes) = told("printf ready; sleep 1000", 1, None);
    std::thread::sleep(Duration::from_millis(500));
    let before: Vec<_> = changes.try_iter().collect();
    let quiet: Vec<_> = changes_until(&changes, Duration::from_millis(1500), |_| false);
    assert!(quiet.is_empty(), "before {before:?}, then {quiet:?}");
    cli.stop();
}

// ASYNC-7, FAIL-1 (S81-56): the thread that reads the output of a program does nothing else: a
// look at the files of the hooks that blocks, as on a file system that hangs, does not stop the
// screen of the terminal.
#[test]
fn a_look_that_blocks_does_not_stop_the_screen() {
    let dir = crate::runtime::test_folder::temp("zendo-pty-fifo");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let state = dir.join("1.state");
    rustix::fs::mknodat(rustix::fs::CWD, &state, rustix::fs::FileType::Fifo, rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR, 0).expect("a fifo");
    // Its read blocks: no program writes the fifo.
    let hooks = Hooks { state: state.clone(), inbox: None };
    let (cli, _changes) = told("printf first; sleep 0.5; printf second; sleep 30", 9, Some(hooks));
    let until = Instant::now() + Duration::from_secs(10);
    while !cli.with_screen(|s| s.contents()).contains("second") && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let shown = cli.with_screen(|s| s.contents());
    // The blocked look ends: a writer opens the fifo and closes it.
    drop(std::fs::OpenOptions::new().write(true).open(&state));
    cli.stop();
    assert!(shown.contains("second"), "the screen went on: {shown:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
