//! The file of the loglets of the documents, `.zendo/db.log.json` (UNDO-4, ADR 0014): the loglets
//! themselves are `text::loglets`. The runtime writes the file with the other files of zendo
//! itself (`runtime::perform`).
use crate::text::loglets::Loglets;
use crate::text::zendo_dir;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub const FILE: &str = "db.log.json";

pub use crate::text::loglets::ANOTHER;

/// The name of the file, when the text `text` may go over it: no file, a file with no number, a
/// file of the run of the text, or the file that the run read at its start (its `base`). A file of
/// another run with another number: nothing is written (FILES-146). A failed write of this run
/// leaves its file, which its next write still goes over. The numbers are at the start of both
/// texts (`Loglets`), so only that start is read.
pub fn writable(root: &Path, text: &str) -> io::Result<&'static str> {
    let mut start = [0u8; 128];
    let file = fs::File::open(zendo_dir::dir(root).join(FILE));
    let read = file.and_then(|mut file| file.read(&mut start)).unwrap_or(0);
    let there = String::from_utf8_lossy(&start[..read]).into_owned();
    let written = number(&there, "gen");
    let own = number(&there, "run").is_some_and(|run| Some(run) == number(text, "run"));
    let read = written.is_some_and(|n| Some(n) == number(text, "base"));
    if written.is_none() || own || read {
        Ok(FILE)
    } else {
        Err(io::Error::other(ANOTHER))
    }
}

/// The number `key` at the start of the text of the file: `{"v":1,"gen":7,"base":6,...`.
fn number(text: &str, key: &str) -> Option<i128> {
    let rest = text.split_once(&format!("\"{key}\":"))?.1;
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digits.parse().ok()
}

/// The loglets of the repository; none when the file is not there or is broken (UNDO-11).
pub fn load(root: &Path) -> Loglets {
    fs::read_to_string(zendo_dir::dir(root).join(FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
