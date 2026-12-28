//! The file of the loglets of the documents, `.zendo/db.log.json` (UNDO-4, ADR 0014): the loglets
//! themselves are `text::loglets`. The runtime writes the file with the other files of zendo
//! itself (`runtime::perform`).
use crate::text::loglets::Loglets;
use crate::text::zendo_dir;
use std::fs;
use std::path::Path;

pub const FILE: &str = "db.log.json";

/// What zendo says when another run of zendo wrote the file after this run (FILES-146).
pub const ANOTHER: &str = "another zendo keeps the undo history of this project";

/// The name of the file, when the text `text` of the write `gen` may go over it: the file holds an
/// older write, or none, or a text with no number. A later number in the file is of another run
/// of zendo in the project: then nothing is written (FILES-146). The number is at the start of
/// both texts (`Loglets`), so only that start is read.
pub fn writable(root: &Path, text: &str) -> std::io::Result<&'static str> {
    use std::io::Read;
    let mut start = [0u8; 64];
    let file = fs::File::open(zendo_dir::dir(root).join(FILE));
    let read = file.and_then(|mut file| file.read(&mut start)).unwrap_or(0);
    let there = gen_of(&String::from_utf8_lossy(&start[..read]));
    match (there, gen_of(text)) {
        (Some(there), Some(new)) if there >= new => Err(std::io::Error::other(ANOTHER)),
        _ => Ok(FILE),
    }
}

/// The number of the write at the start of the text of the file: `{"v":1,"gen":7,...`.
fn gen_of(text: &str) -> Option<u64> {
    let rest = text.split_once("\"gen\":")?.1;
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
