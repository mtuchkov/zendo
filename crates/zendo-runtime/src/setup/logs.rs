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

/// The name of the file, when the text `text` may go over it: the file holds the write that the
/// text goes over (its `base`), or no file, or a text with no number. Another number in the file
/// is of another run of zendo in the project: then nothing is written (FILES-146). The numbers
/// are at the start of both texts (`Loglets`), so only that start is read.
pub fn writable(root: &Path, text: &str) -> io::Result<&'static str> {
    let mut start = [0u8; 128];
    let file = fs::File::open(zendo_dir::dir(root).join(FILE));
    let read = file.and_then(|mut file| file.read(&mut start)).unwrap_or(0);
    let there = number(&String::from_utf8_lossy(&start[..read]), "gen");
    match (there, number(text, "base")) {
        (Some(there), Some(base)) if there != base => Err(io::Error::other(ANOTHER)),
        _ => Ok(FILE),
    }
}

/// The number `key` at the start of the text of the file: `{"v":1,"gen":7,"base":6,...`.
fn number(text: &str, key: &str) -> Option<u64> {
    let rest = text.split_once(&format!("\"{key}\":"))?.1;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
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
