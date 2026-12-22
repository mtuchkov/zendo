//! The clipboard: copy with OSC 52 and the system tool, paste, dropped files, a pasted image.

use crate::setup::config;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{env, fs, io, mem, path, process, thread};

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The OSC 52 sequence that puts `text` on the clipboard of the terminal (most terminals, also
/// over SSH). Only the loop writes it to the terminal, between two frames.
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

/// A tool of the clipboard of the system: its program and its arguments.
pub type Tool = (&'static str, &'static [&'static str]);

/// The tools of the system that take a copy, each with its arguments, in the order that zendo
/// tries them.
pub const COPY_TOOLS: [Tool; 4] = [
    ("pbcopy", &[]),
    ("wl-copy", &[]),
    ("xclip", &["-selection", "clipboard"]),
    ("xsel", &["--clipboard", "--input"]),
];

/// How long zendo waits for a tool of the clipboard: each tool ends, or goes on in the background,
/// at once. A tool that runs longer hangs: zendo stops it, the copy counts as failed for it, and
/// the next tool and the next copy go on (FAIL-1).
const TOOL_WAIT: Duration = Duration::from_secs(5);

/// How often the wait for a tool looks whether the tool ended.
const TOOL_LOOK: Duration = Duration::from_millis(10);

/// Copy `text` with the first of `tools` that takes it: false when none does. It writes nothing
/// to the terminal, and it waits for each tool up to `TOOL_WAIT`: the caller chooses its thread
/// (ASYNC-3).
pub fn copy_outside(text: &str, tools: &[(&str, &[&str])]) -> bool {
    tools.iter().any(|(tool, args)| took(text, tool, args))
}

/// Whether the tool `tool` with `args` took `text`: it started, read the text and ended well
/// within `TOOL_WAIT`.
fn took(text: &str, tool: &str, args: &[&str]) -> bool {
    took_within(text, tool, args, TOOL_WAIT)
}

/// As `took`, with the wait `bound`. The text goes to the tool on a thread of its own, which closes
/// the input at its end, so a tool that reads no more holds no wait past `bound`: when the bound
/// stops the tool, the write ends with the pipe.
fn took_within(text: &str, tool: &str, args: &[&str], bound: Duration) -> bool {
    use std::io::Write;
    let Ok(mut child) = spawn(tool, args) else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let text = text.to_owned();
        thread::spawn(move || drop(stdin.write_all(text.as_bytes())));
    }
    ended_within(&mut child, bound)
}

/// The tool `tool` with `args`, started with its input open and its output dropped.
fn spawn(tool: &str, args: &[&str]) -> io::Result<process::Child> {
    process::Command::new(tool)
        .args(args)
        .stdin(process::Stdio::piped())
        .stdout(process::Stdio::null())
        .stderr(process::Stdio::null())
        .spawn()
}

/// Whether `child` ended well within `bound`: a child that runs longer is stopped, and counts as
/// failed.
fn ended_within(child: &mut process::Child, bound: Duration) -> bool {
    let end = Instant::now() + bound;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < end => thread::sleep(TOOL_LOOK),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// Read the system clipboard with the system tool. None over SSH or without a tool.
pub fn paste() -> Option<String> {
    let tools: [(&str, &[&str]); 4] = [
        ("pbpaste", &[]),
        ("wl-paste", &["--no-newline"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--output"]),
    ];
    for (cmd, args) in tools {
        let out = process::Command::new(cmd)
            .args(args)
            .stdin(process::Stdio::null())
            .stderr(process::Stdio::null())
            .output();
        if let Ok(o) = out
            && o.status.success()
        {
            return Some(String::from_utf8_lossy(&o.stdout).into_owned());
        }
    }
    None
}

/// The files of a paste, when the paste is nothing but absolute paths: what a terminal pastes when
/// you drop files on it (`/a/b.png`, `/a/My\ File.md`, `'/a/b c.md'`, `file:///a/b.png`).
pub fn dropped_files(s: &str) -> Option<Vec<path::PathBuf>> {
    use std::path::PathBuf;
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let home = env::var("HOME").unwrap_or_default();
    let clean = |w: &str| -> PathBuf {
        let w = w
            .strip_prefix("file://")
            .map(|r| r.replace("%20", " "))
            .unwrap_or_else(|| w.to_string());
        match w.strip_prefix("~/") {
            Some(r) => PathBuf::from(&home).join(r),
            None => PathBuf::from(w),
        }
    };
    let ok = |p: &PathBuf| p.is_absolute() && p.is_file();
    // One path, spaces and all.
    let one = clean(t.trim_matches(|c| c == '\'' || c == '"'));
    if ok(&one) {
        return Some(vec![one]);
    }
    // Words as a shell splits them: quotes, backslashes, and ASCII blanks only, so that a narrow
    // no-break space of a macOS file name stays in the name.
    let mut words = Vec::new();
    let mut cur = String::new();
    let (mut quote, mut esc, mut any) = (None::<char>, false, false);
    for c in t.chars() {
        if esc {
            cur.push(c);
            esc = false;
        } else if c == '\\' && quote != Some('\'') {
            esc = true;
        } else if let Some(q) = quote {
            if c == q { quote = None } else { cur.push(c) }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
            any = true;
        } else if c.is_ascii_whitespace() {
            if !cur.is_empty() || any {
                words.push(mem::take(&mut cur));
            }
            any = false;
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() || any {
        words.push(cur);
    }
    let paths: Vec<PathBuf> = words.iter().map(|w| clean(w)).collect();
    (!paths.is_empty() && paths.iter().all(ok)).then_some(paths)
}

/// An image on the system clipboard, saved as a PNG file. None when there is none, or no tool.
pub fn paste_image() -> Option<path::PathBuf> {
    use std::process::{Command, Stdio};
    let dir = config::data_dir().join("pastes");
    fs::create_dir_all(&dir).ok()?;
    let file = dir.join(format!(
        "paste-{}.png",
        chrono::Local::now().format("%Y%m%d-%H%M%S-%3f")
    ));
    let run = |cmd: &str, args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
    };
    let saved = |bytes: Vec<u8>| {
        (!bytes.is_empty() && fs::write(&file, bytes).is_ok()).then(|| file.clone())
    };
    if cfg!(target_os = "macos") {
        let f = file.display().to_string();
        let script = format!(
            "set png to (the clipboard as «class PNGf»)\nset fh to open for access POSIX file \"{f}\" with write permission\nwrite png to fh\nclose access fh"
        );
        if run("osascript", &["-e", &script]).is_some()
            && fs::metadata(&file).is_ok_and(|m| m.len() > 0)
        {
            return Some(file);
        }
        return None;
    }
    if run("wl-paste", &["--list-types"]).is_some_and(|t| {
        String::from_utf8_lossy(&t)
            .lines()
            .any(|l| l == "image/png")
    }) {
        return run("wl-paste", &["--type", "image/png"]).and_then(saved);
    }
    if run("xclip", &["-selection", "clipboard", "-t", "TARGETS", "-o"]).is_some_and(|t| {
        String::from_utf8_lossy(&t)
            .lines()
            .any(|l| l == "image/png")
    }) {
        return run(
            "xclip",
            &["-selection", "clipboard", "-t", "image/png", "-o"],
        )
        .and_then(saved);
    }
    None
}

/// Open a file in the program of the system for its kind: `open` on macOS, `xdg-open` elsewhere
/// (CLAUDE-52). The program runs on its own; zendo does not wait for it.
pub fn open_outside(path: &Path) -> io::Result<()> {
    use std::process::{Command, Stdio};
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(program)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
#[path = "clipboard_tests.rs"]
mod tests;
