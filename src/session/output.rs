//! The result of the last command of a terminal (docs/zendo/terminal/terminal-output.md): the OSC 133 marks
//! of the shell, and the time from `enter` to a free quiet terminal, which ends a command also when
//! the marks of the shell are not complete.
use std::iter::Peekable;
use std::str::Chars;
use std::time::{Duration, Instant};
use std::{mem, str};

use super::echo::echo_len;
use crate::core::shared::session::output::Output;

/// The lines of the output that a result keeps, from the end (TERM-32).
pub const KEEP: usize = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    /// After the prompt: the shell echoes the command.
    Command,
    /// The command runs and prints.
    Output,
}

/// Reads the bytes of a shell, and keeps the result of its last command.
#[derive(Default)]
pub struct Recorder {
    /// The shell sent an OSC 133 mark (TERM-26).
    marks: bool,
    /// The command got a C mark: its output starts there, not at `enter` with the echo.
    c_now: bool,
    /// The free quiet terminal ended the last command: a D mark that comes before the next command
    /// gives its exit code (TERM-75).
    late_exit: bool,
    phase: Phase,
    command: Vec<u8>,
    /// The text that zendo put into the shell for its command: the block, or its joined form
    /// without bracketed paste (TERM-78); empty for a command of the user.
    sent: String,
    out: Vec<u8>,
    /// The start of a mark that the next bytes complete.
    carry: Vec<u8>,
    /// The command line at the last `enter`, and its time.
    entered: Option<(String, Instant)>,
    /// The moment that the terminal became free while a command waits (TERM-27).
    free_since: Option<Instant>,
    last: Option<Output>,
    /// Probe of #216: the steps since the start of the terminal, and its start.
    pub(super) probe: Vec<super::probe::Event>,
    pub(super) probe_start: Option<Instant>,
    /// Probe of #216: the second write of a split command, what the echo of the first one ends
    /// with, and the input of the program.
    pub(super) probe_rest: Option<(Vec<u8>, Vec<u8>, std::sync::mpsc::Sender<Vec<u8>>)>,
}

const MARK: &[u8] = b"\x1b]133;";
/// The time that a free terminal is quiet before its command counts as ended (TERM-27).
const FREE_QUIET: Duration = Duration::from_millis(300);

impl Recorder {
    /// The bytes of the shell, in the order that it prints them.
    pub fn feed(&mut self, bytes: &[u8]) {
        let at = super::probe::since(&mut self.probe_start);
        let phase = match self.phase {
            Phase::Idle => "idle",
            Phase::Command => "command",
            Phase::Output => "output",
        };
        self.probe
            .push(super::probe::Event::Chunk(at, phase, bytes.to_vec()));
        self.feed_inner(bytes);
    }

    /// Probe of #216: the screen shows the echo of the first part of a split command, with its
    /// rows joined: the second part goes.
    pub(super) fn probe_echoed(&mut self, screen: &str) {
        let echoed = self
            .probe_rest
            .as_ref()
            .is_some_and(|(_, tail, _)| screen.contains(&*String::from_utf8_lossy(tail)));
        if echoed && let Some((rest, _, input)) = self.probe_rest.take() {
            let at = super::probe::since(&mut self.probe_start);
            self.probe.push(super::probe::Event::Write(at, rest.clone()));
            let _ = input.send(rest);
        }
    }

    fn feed_inner(&mut self, bytes: &[u8]) {
        let mut data = mem::take(&mut self.carry);
        data.extend_from_slice(bytes);
        let mut rest = &data[..];
        while let Some(at) = find(rest, MARK) {
            self.sink(&rest[..at]);
            let body = &rest[at + MARK.len()..];
            let Some((end, len)) = terminator(body) else {
                self.carry = rest[at..].to_vec();
                return;
            };
            self.mark(&body[..end]);
            rest = &body[end + len..];
        }
        let keep = partial_mark(rest);
        self.sink(&rest[..rest.len() - keep]);
        self.carry = rest[rest.len() - keep..].to_vec();
    }

    /// The user pressed `enter` in the shell; `line` is the command line on the screen, with the
    /// prompt. Without marks, the command starts here (TERM-27); with marks, the command is the
    /// text after the B mark.
    pub fn enter(&mut self, line: &str) {
        let at = super::probe::since(&mut self.probe_start);
        self.probe.push(super::probe::Event::Enter(at));
        let typed = plain(&self.command).trim().to_string();
        self.start(
            line,
            if self.marks {
                typed
            } else {
                line.trim().to_string()
            },
            "",
        );
    }

    /// zendo puts `command` into the shell as `sent` and presses `enter` (TERM-1).
    pub fn run(&mut self, command: &str, sent: &str) {
        let at = super::probe::since(&mut self.probe_start);
        self.probe.push(super::probe::Event::Run(at));
        self.start(command, command.trim().to_string(), sent);
    }

    /// The output of `command` starts here; a C mark starts it again. With marks, an empty command
    /// line keeps the last result.
    fn start(&mut self, line: &str, command: String, sent: &str) {
        self.entered = Some((line.trim().to_string(), Instant::now()));
        if self.marks && command.is_empty() {
            return;
        }
        (self.phase, self.command, self.out) = (Phase::Output, command.into_bytes(), Vec::new());
        (self.c_now, self.late_exit, self.sent) = (false, false, sent.trim().to_string());
    }

    /// The terminal is free and quiet again: the command ended (TERM-27). An empty command line
    /// keeps the last result.
    pub fn free(&mut self) {
        if !self.waits() {
            return;
        }
        let empty = plain(&self.command).trim().ends_with(['$', '#', '>', '%']);
        if empty && plain(&self.out).lines().count() <= 2 {
            (self.phase, self.out) = (Phase::Idle, Vec::new());
            return;
        }
        self.finish(None, true);
        self.late_exit = true;
    }

    /// The command ended when it printed after `enter`, and the terminal is free and quiet for
    /// `FREE_QUIET`, from its last output or from the moment it became free, whichever is later. So
    /// the output that the shell prints just after a quiet command counts (TERM-27).
    pub fn poll_free(&mut self, busy: bool, last_output: Instant, now: Instant) {
        let Some(entered) = self.waits_since().filter(|_| !busy) else {
            self.free_since = None;
            return;
        };
        let free_since = *self.free_since.get_or_insert(now);
        if last_output > entered
            && now.saturating_duration_since(last_output.max(free_since)) > FREE_QUIET
        {
            self.free_since = None;
            self.free();
        }
    }

    /// A command started and did not end yet: the free quiet terminal can end it (TERM-27).
    pub fn waits(&self) -> bool {
        self.phase == Phase::Output
    }

    /// The time of the `enter` of a command that did not end yet.
    pub fn waits_since(&self) -> Option<Instant> {
        self.entered
            .as_ref()
            .map(|(_, t)| *t)
            .filter(|_| self.waits())
    }

    /// The result: the command that runs, or else the last one that ended (TERM-23, TERM-30).
    pub fn result(&self) -> Option<Output> {
        if self.phase == Phase::Output {
            return Some(self.output(None, None));
        }
        self.last.clone()
    }

    fn sink(&mut self, bytes: &[u8]) {
        match self.phase {
            Phase::Command => self.command.extend_from_slice(bytes),
            Phase::Output => self.out.extend_from_slice(bytes),
            Phase::Idle => {}
        }
    }

    /// `A` the prompt, `B` the command, `C` the output, `D;code` the end (TERM-26). A or B while
    /// the command runs: the D mark got lost, and a new prompt ends the command (TERM-74).
    fn mark(&mut self, body: &[u8]) {
        self.marks = true;
        let mut parts = body.split(|b| *b == b';');
        let (kind, running) = (
            parts.next().unwrap_or_default(),
            self.phase == Phase::Output,
        );
        let mut code = || {
            parts
                .next()
                .and_then(|c| str::from_utf8(c).ok())
                .and_then(|c| c.trim().parse().ok())
        };
        match kind {
            b"A" | b"B" if running => self.finish(None, kind == b"B"),
            b"C" if running && self.c_now => {}
            b"C" if running => (self.c_now, self.out) = (true, Vec::new()),
            b"C" => (self.c_now, self.phase, self.out) = (true, Phase::Output, Vec::new()),
            b"D" if running => self.finish(Some(code().unwrap_or(0)), false),
            b"D" => self.late_code(code()),
            _ => {}
        }
        match kind {
            b"B" => (self.phase, self.command) = (Phase::Command, Vec::new()),
            b"A" | b"D" => self.phase = Phase::Idle,
            _ => {}
        }
    }

    /// A D mark after the free quiet terminal ended the command gives it the exit code (TERM-75).
    fn late_code(&mut self, code: Option<i32>) {
        if let Some(last) = self
            .last
            .as_mut()
            .filter(|_| mem::take(&mut self.late_exit))
        {
            last.exit = Some(code.unwrap_or(0));
        }
    }

    /// The end of the command. `prompt`: the output ends with the prompt of the shell, which goes.
    fn finish(&mut self, exit: Option<i32>, prompt: bool) {
        let last = self.output(exit, Some(prompt));
        super::probe::push(super::probe::Record {
            command: last.command.clone(),
            sent: self.sent.clone(),
            events: self.probe.clone(),
            out: self.out.clone(),
            text: last.text.clone(),
        });
        self.last = Some(last);
        self.late_exit = false;
        // fish sends no B mark: the next command must not take this one.
        (self.phase, self.command, self.out) = (Phase::Idle, Vec::new(), Vec::new());
    }

    /// The result. `end`: `None` while the command runs; `Some(prompt)` when it ended, with
    /// `prompt` as in `finish`.
    fn output(&self, exit: Option<i32>, end: Option<bool>) -> Output {
        let typed = plain(&self.command).trim().to_string();
        // Without the B mark, the command line at `enter`.
        let command = if typed.is_empty() {
            self.entered
                .as_ref()
                .map(|(l, _)| l.clone())
                .unwrap_or_default()
        } else {
            typed
        };
        let text = plain(&self.out);
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        // Without a C mark the output starts at enter, with the echo of the command (TERM-78).
        if !self.c_now {
            lines.drain(..echo_len((&command, &self.sent), &lines, &self.out));
        }
        // The free quiet terminal and a B mark end after the prompt; A and D come before it. A prompt
        // that ends with a carriage return (fish) leaves an empty last line: then no line is the prompt.
        if end == Some(true) && !text.ends_with('\n') {
            lines.pop();
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        let dropped = lines.len().saturating_sub(KEEP);
        Output {
            command,
            exit,
            text: lines[dropped..].join("\n"),
            dropped,
            done: end.is_some(),
        }
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The end of a mark: BEL, or ESC `\`; its position and length.
fn terminator(body: &[u8]) -> Option<(usize, usize)> {
    let bel = body.iter().position(|b| *b == 0x07).map(|i| (i, 1));
    let st = find(body, b"\x1b\\").map(|i| (i, 2));
    [bel, st].into_iter().flatten().min()
}

/// The length of the end of `bytes` that can be the start of a mark.
fn partial_mark(bytes: &[u8]) -> usize {
    (1..MARK.len())
        .rev()
        .find(|n| bytes.len() >= *n && bytes.ends_with(&MARK[..*n]))
        .unwrap_or(0)
}

/// The text of terminal bytes without ANSI codes: `\r` starts the line again, backspace deletes
/// (TERM-33).
pub fn plain(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = vec![String::new()];
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let line = lines.last_mut().expect("a line");
        match c {
            '\x1b' => skip_escape(&mut chars),
            '\n' => lines.push(String::new()),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' => line.clear(),
            '\x08' => {
                line.pop();
            }
            '\t' => line.push(c),
            c if c.is_control() => {}
            c => line.push(c),
        }
    }
    lines.join("\n")
}

/// Skip the rest of an escape sequence: CSI, OSC and the other ones.
fn skip_escape(chars: &mut Peekable<Chars>) {
    match chars.next() {
        Some('[') => {
            for c in chars.by_ref() {
                if ('\x40'..='\x7e').contains(&c) {
                    break;
                }
            }
        }
        Some(']' | 'P' | '_' | '^') => {
            while let Some(c) = chars.next() {
                if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                    break;
                }
            }
        }
        Some('(' | ')' | '*' | '+') => {
            chars.next();
        }
        _ => {}
    }
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
