//! A mock of the `claude` command line for the tests of the sessions (docs/zendo/sessions.md).
//!
//! It prints its arguments, then `tick N` each 100 ms. In raw mode it reads keys: `r` reports the
//! state "works", `w` reports "waits", `i` reports "idle", `q` exits, and `enter` prints `got: <the line>`;
//! in Codex mode it runs the hook of each of these events from its `-c` options instead;
//! the line `hush` stops the ticks, and the line `background <seconds>` starts `sleep <seconds>` in a process group of its own. A state goes to the file in `$ZENDO_STATE`, as the
//! hooks of Claude Code do. On `enter`, the inputs of the "prompt sent" and "stop" hooks go to the
//! file in `$ZENDO_MESSAGES`: the line, and `answer: <the line>`. At the start the input of the
//! "session start" hook of a resume goes there with the session ID after `--resume`, and on
//! `ctrl-l` the one of a `/clear` with a new session ID; `ctrl-n` the one of a `/new` of Codex, with
//! the source `startup`. With `-c` it is Codex: its hooks report only the start of a session.
//! The session ID follows `--resume`, or `resume` for Codex. Each input names the transcript of the
//! session, a file beside `$ZENDO_MESSAGES`; a prompt appends to it, as Claude Code does: the text
//! `step: <the line>`, a call of the tool `Bash`, and the text `answer: <the line>`.

use ratatui::crossterm::terminal;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::process::Stdio;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, fs, io, process, thread};

/// The session ID of the conversation; `/clear` changes it.
static SESSION: Mutex<String> = Mutex::new(String::new());
/// The line `hush` stops the ticks: the program is quiet, as a tool at its prompt.
static QUIET: AtomicBool = AtomicBool::new(false);

/// The transcript of the conversation: a file beside the file of the messages.
fn transcript() -> String {
    format!(
        "{}.{}.jsonl",
        env::var("ZENDO_MESSAGES").unwrap_or_default(),
        SESSION.lock().unwrap()
    )
}

fn append(path: &str, lines: &[serde_json::Value]) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        let _ = f.write_all(text.as_bytes());
    }
}

/// One entry of the transcript with one block of an answer of the assistant.
fn entry(block: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "type": "assistant", "isSidechain": false, "message": { "role": "assistant", "content": [block] } })
}

fn report(state: &str) {
    if let Ok(path) = env::var("ZENDO_STATE") {
        let _ = fs::write(path, state);
    }
}

/// Codex mode: the options have `-c`.
static CODEX: AtomicBool = AtomicBool::new(false);

/// The hooks of Codex mode, from the options `-c hooks.<event>=<TOML>`: the command of each event.
static HOOKS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Keep the command of each hook of the options `args`, as Codex reads them.
fn read_hooks(args: &[String]) {
    let options = args
        .windows(2)
        .filter(|w| w[0] == "-c")
        .filter_map(|w| w[1].strip_prefix("hooks.")?.split_once('='));
    let hooks = options.filter_map(|(event, value)| {
        let table: toml::Table = toml::from_str(&format!("v = {value}")).ok()?;
        Some((
            event.to_string(),
            table["v"][0]["hooks"][0]["command"].as_str()?.to_string(),
        ))
    });
    *HOOKS.lock().unwrap() = hooks.collect();
}

/// Run the hook of `event` as Codex does: its command with `sh -c`, the environment of this
/// program, and `input` on its stdin, and print `hook ran: <event>`. False when there is no such
/// hook.
fn run_hook(event: &str, input: &serde_json::Value) -> bool {
    let Some(command) = HOOKS
        .lock()
        .unwrap()
        .iter()
        .find(|(e, _)| e == event)
        .map(|(_, c)| c.clone())
    else {
        return false;
    };
    print!("hook ran: {event}\r\n");
    let _ = io::stdout().flush();
    let child = process::Command::new("sh")
        .args(["-c", &command])
        .stdin(Stdio::piped())
        .spawn();
    if let Ok(mut child) = child {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.to_string().as_bytes());
        }
        let _ = child.wait();
    }
    true
}

/// A state of the session: in Codex mode through the hook of its event, else as a hook would.
fn state(key: u8) {
    let (event, word) = match key {
        b'r' => ("UserPromptSubmit", "works"),
        b'w' => ("PermissionRequest", "waits"),
        _ => ("Stop", "idle"),
    };
    // Codex reports only through its hooks: no hook, no report.
    if !run_hook(event, &serde_json::json!({ "hook_event_name": event }))
        && !CODEX.load(Ordering::Relaxed)
    {
        report(word);
    }
}

/// The input of the "session start" hook: `source` is "resume" or "clear".
fn session_start(id: &str, source: &str) {
    let Ok(path) = env::var("ZENDO_MESSAGES") else {
        return;
    };
    *SESSION.lock().unwrap() = id.to_string();
    let input = serde_json::json!({ "hook_event_name": "SessionStart", "session_id": id, "source": source, "transcript_path": transcript() });
    if !run_hook("SessionStart", &input) && !CODEX.load(Ordering::Relaxed) {
        append(&path, &[input]);
    }
}

/// A turn for a prompt: the inputs of the "prompt sent" and "stop" hooks, one line each, as the
/// hooks of zendo append them, and between them the steps of the turn in the transcript.
fn hooks(prompt: &str) {
    let Ok(path) = env::var("ZENDO_MESSAGES") else {
        return;
    };
    let t = transcript();
    append(
        &path,
        &[
            serde_json::json!({ "hook_event_name": "UserPromptSubmit", "prompt": prompt, "transcript_path": t }),
        ],
    );
    let run = serde_json::json!({ "type": "tool_use", "id": format!("tool-{prompt}"), "name": "Bash", "input": { "command": "true", "description": format!("run {prompt}") } });
    let text = |s: String| entry(serde_json::json!({ "type": "text", "text": s }));
    append(
        &t,
        &[
            text(format!("step: {prompt}")),
            entry(run),
            text(format!("answer: {prompt}")),
        ],
    );
    append(
        &path,
        &[
            serde_json::json!({ "hook_event_name": "Stop", "last_assistant_message": format!("answer: {prompt}"), "transcript_path": t }),
        ],
    );
}

/// `background 6201`: start `sleep 6201` in a shell, in a process group of its own, as Claude Code does with a
/// command in the background (BG-1).
fn background(line: &str) {
    use std::os::unix::process::CommandExt;
    if let Some(s) = line
        .strip_prefix("background ")
        .filter(|s| s.trim().parse::<u32>().is_ok())
    {
        let _ = process::Command::new("sh")
            .args(["-c", &format!("sleep {}; :", s.trim())])
            .process_group(0)
            .stdout(Stdio::null())
            .spawn();
    }
}

fn main() {
    let _ = terminal::enable_raw_mode();
    let args: Vec<String> = env::args().skip(1).collect();
    print!("mock cli: {}\r\n", args.join(" "));
    if let Ok(terminal) = env::var("ZENDO_TERMINAL") {
        print!("zendo terminal: {terminal}\r\n");
    }
    if let (Ok(state), Ok(messages)) = (env::var("ZENDO_STATE"), env::var("ZENDO_MESSAGES")) {
        print!("hook files: {state} {messages}\r\n");
    }
    let codex = args.iter().any(|a| a == "-c");
    CODEX.store(codex, Ordering::Relaxed);
    read_hooks(&args);
    if let Some(id) = args
        .iter()
        .skip_while(|a| *a != "--resume" && *a != "resume")
        .nth(1)
    {
        session_start(id, "resume");
    }
    let _ = io::stdout().flush();
    thread::spawn(|| {
        let mut n = 0u64;
        loop {
            if !QUIET.load(Ordering::Relaxed) {
                n += 1;
                print!("tick {n}\r\n");
                let _ = io::stdout().flush();
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
    let mut stdin = io::stdin();
    let mut b = [0u8; 1];
    let mut line = Vec::new();
    while stdin.read(&mut b).is_ok_and(|n| n == 1) {
        match b[0] {
            b'r' | b'w' | b'i' => state(b[0]),
            b'q' => break,
            0x0c => {
                session_start(&format!("cleared-{}", process::id()), "clear");
                continue;
            }
            0x0e => {
                session_start(&format!("new-{}", process::id()), "startup");
                continue;
            }
            b'\r' | b'\n' => {
                print!("got: {}\r\n", String::from_utf8_lossy(&line));
                background(&String::from_utf8_lossy(&line));
                QUIET.fetch_or(line == b"hush", Ordering::Relaxed);
                let _ = io::stdout().flush();
                if !codex {
                    hooks(&String::from_utf8_lossy(&line));
                }
                line.clear();
                continue;
            }
            _ => {}
        }
        line.push(b[0]);
    }
    let _ = terminal::disable_raw_mode();
}
