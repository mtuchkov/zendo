//! The programs of a language server (ADR 0037): the check that the server runs, and its install.
//! The user approved them on 2026-12-10, rust-analyzer and rustup by default; the programs are the
//! ones that the entry of `[lsp]` names.

use std::io::ErrorKind;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// What the check of a server finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Server {
    /// `--version` ends with success.
    Runs,
    /// The server is not there, and why: the install can bring it.
    Missing(String),
    /// The server is there, but `--version` did not end with success, and why: no install helps.
    Unclear(String),
}

/// The programs of the language servers; the tests give their own.
pub trait Programs {
    /// Check the server of `command`: its program with `--version`, within a time limit.
    fn check(&self, command: &[String]) -> Server;
    /// Run the install command `command`, with its output on the terminal. Else why it failed.
    fn install(&self, command: &[String]) -> Result<(), String>;
}

/// The programs of the system.
pub struct System;

/// The time that `--version` of a server has: a proxy of rustup answers in less than a second.
const CHECK: Duration = Duration::from_secs(10);

impl Programs for System {
    fn check(&self, command: &[String]) -> Server {
        let Some(program) = command.first() else {
            return Server::Unclear("the entry names no program".into());
        };
        judge(program, run_version(program))
    }

    fn install(&self, command: &[String]) -> Result<(), String> {
        let (program, args) = command
            .split_first()
            .ok_or("the entry has no install command")?;
        // The output goes to the terminal as it comes; no input, so the install waits for none.
        let status = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| match e.kind() {
                ErrorKind::NotFound => format!("{program} is not installed"),
                _ => format!("{program} does not start: {e}"),
            })?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("`{}` ended with {status}", command.join(" ")))
        }
    }
}

/// `program --version`, with no input. The proxy of rustup installs no toolchain that a
/// `rust-toolchain.toml` names: the check uses no network (LSP-13, CMD-14).
fn version_command(program: &str) -> Command {
    let mut c = Command::new(program);
    c.arg("--version")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    c
}

/// Run `program --version` within the time limit: its success and its output, or the kind of the
/// error that kept it from starting. A run past the limit is no success.
fn run_version(program: &str) -> Result<(bool, String), ErrorKind> {
    let mut child = version_command(program).spawn().map_err(|e| e.kind())?;
    let started = Instant::now();
    while child.try_wait().map_err(|e| e.kind())?.is_none() {
        if started.elapsed() > CHECK {
            let _ = child.kill();
            let _ = child.wait();
            return Ok((false, format!("no answer in {} s", CHECK.as_secs())));
        }
        thread::sleep(Duration::from_millis(20));
    }
    let out = child.wait_with_output().map_err(|e| e.kind())?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&[out.stderr, out.stdout].concat()).into_owned(),
    ))
}

/// What rustup says when the server is not there: the component is not installed (`Unknown
/// binary`, `is not installed for the toolchain`), or the toolchain that `rust-toolchain.toml`
/// names is not installed while the check installs none (`toolchain '<name>' is not installed`).
fn rustup_missing(text: &str) -> bool {
    let toolchain = text.lines().any(|l| {
        l.split_once("toolchain '")
            .is_some_and(|(_, rest)| rest.contains("' is not installed"))
    });
    toolchain
        || ["Unknown binary", "is not installed for the toolchain"]
            .iter()
            .any(|m| text.contains(m))
}

/// What the run `run` of `program --version` says of the server. Design: a server is missing only
/// when its program is not there, or when rustup says that the component or the toolchain is not
/// installed (`rustup_missing`): the install command brings both. Any other failure is of a server
/// that is there, as one that does not know `--version`: an install would not help, so `--fix`
/// does not run it again and again.
fn judge(program: &str, run: Result<(bool, String), ErrorKind>) -> Server {
    let first = |text: &str| {
        text.lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or_default()
            .to_string()
    };
    match run {
        Ok((true, _)) => Server::Runs,
        Err(ErrorKind::NotFound) => Server::Missing(format!("{program} is not installed")),
        Err(kind) => Server::Unclear(format!("{program} does not start: {kind}")),
        Ok((false, text)) if rustup_missing(&text) => Server::Missing(first(&text)),
        Ok((false, text)) => {
            Server::Unclear(format!("`{program} --version` failed: {}", first(&text)))
        }
    }
}

#[cfg(test)]
#[path = "programs_tests.rs"]
mod tests;
