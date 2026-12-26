//! A small language server for the tests of zendo (ADR 0037): it speaks the frames of the Language
//! Server Protocol on its standard input and output, and gives the fixed answers of its script
//! (`script.rs`). It reads its frames with its own code, apart from the client of zendo, so a test
//! sees a fault of either side.

mod mock;
mod script;

use mock::Mock;
use script::Script;
use serde_json::{Value, json};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Stdout, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{env, fs, io, process, thread};

/// The log of the mock: one JSON line for each event, when the script names a file.
#[derive(Clone)]
pub struct Log(Option<Arc<Mutex<fs::File>>>);

impl Log {
    fn open(script: &Script) -> Log {
        let open = |p: &PathBuf| OpenOptions::new().create(true).append(true).open(p).ok();
        Log(script
            .log
            .as_ref()
            .and_then(open)
            .map(|f| Arc::new(Mutex::new(f))))
    }

    pub fn line(&self, value: Value) {
        if let Some(file) = &self.0 {
            let _ = writeln!(file.lock().unwrap(), "{value}");
        }
    }
}

/// The standard output, shared by the answers that wait.
#[derive(Clone)]
pub struct Out(Arc<Mutex<Stdout>>);

impl Out {
    pub fn send(&self, message: Value) {
        let body = message.to_string();
        self.raw(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
    }

    /// Bytes out of any frame, as a log line of a server.
    pub fn raw(&self, text: &str) {
        let mut out = self.0.lock().unwrap();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }
}

/// The next message of `input`; none at its end. A frame that is no JSON is skipped.
fn read(input: &mut impl BufRead) -> Option<Value> {
    loop {
        let mut length = None;
        loop {
            let mut line = String::new();
            if input.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            let value = line
                .split_once(':')
                .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"));
            length = value
                .and_then(|(_, n)| n.trim().parse::<usize>().ok())
                .or(length);
        }
        let mut body = vec![0; length?];
        input.read_exact(&mut body).ok()?;
        if let Ok(message) = serde_json::from_slice(&body) {
            return Some(message);
        }
    }
}

fn main() {
    if env::args().nth(1).as_deref() == Some("--sleep") {
        loop {
            thread::sleep(Duration::from_secs(3600));
        }
    }
    let script = Script::load();
    let log = Log::open(&script);
    let cwd = env::current_dir()
        .map(|d| d.display().to_string())
        .unwrap_or_default();
    log.line(json!({"pid": process::id(), "cwd": cwd}));
    if let Some(code) = script.exit_at_start {
        eprintln!("the mock ends at its start");
        process::exit(code);
    }
    if script.child {
        let child = env::current_exe().and_then(|exe| {
            process::Command::new(exe)
                .arg("--sleep")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
        });
        log.line(json!({"child": child.map(|c| c.id()).ok()}));
    }
    let mut mock = Mock::new(script, log, Out(Arc::new(Mutex::new(io::stdout()))));
    let mut input = BufReader::new(io::stdin().lock());
    while let Some(message) = read(&mut input) {
        mock.message(&message);
    }
    mock.log.line(json!({"eof": true}));
}
