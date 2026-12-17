//! Reads the notes of a repository from the disk. The data of a note, `Note` and `Store`, is
//! `core::shared::note`; the names that a note takes from its text are `text::note_names`.
use crate::atomic;
use crate::core::shared::note::Note;
use crate::repo;
use crate::text::note_names::slug;
use anyhow::{Context, Result};
use chrono::{DateTime, Local, NaiveDate};
use std::cmp::Reverse;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

/// The notes in the folder `dir`, read under their locks in `locks` (WRITE-17). A missing
/// folder is no error: zendo creates it with the first note.
pub fn load_all(dir: &Path, locks: &Path) -> Result<Vec<Note>> {
    load_all_busy(dir, locks, u64::MAX).map(|(notes, _)| notes)
}

/// The notes in the folder as `load_all` gives them, and the notes that a second zendo writes
/// now: their read is busy, and the caller keeps the text that it knows (S71-23). A note
/// longer than `large` bytes is not read: it opens from its windows (A6b draft).
pub fn load_all_busy(dir: &Path, locks: &Path, large: u64) -> Result<(Vec<Note>, Vec<PathBuf>)> {
    let (mut notes, mut busy) = (Vec::new(), Vec::new());
    let dir = match fs::read_dir(dir) {
        Ok(d) => d,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((notes, busy)),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", dir.display())),
    };
    for entry in dir {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "md") && !larger_than(&path, large) {
            match load_in(locks, &path) {
                Ok(note) => notes.push(note),
                Err(error) if is_busy(&error) => busy.push(path),
                Err(_) => {}
            }
        }
    }
    notes.sort_by_key(|b| Reverse(b.modified));
    Ok((notes, busy))
}

/// A free path for a new note in the folder `dir`: `<dir>/<date>-<slug>.md`.
pub fn path_for(dir: &Path, title: &str, date: NaiveDate) -> PathBuf {
    let slug = slug(title);
    let slug = if slug.is_empty() {
        "note".to_string()
    } else {
        slug
    };
    let base = format!("{}-{}", date.format("%Y-%m-%d"), slug);
    let mut path = dir.join(format!("{base}.md"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{n}.md"));
        n += 1;
    }
    path
}

/// The note of the file `path`, read as it is: for the hits of find, which only show.
pub fn load(path: &Path) -> Result<Note> {
    note_of(path, fs::read_to_string(path)?)
}

/// The note of the file `path`, read under its lock in `locks`, so that a write of zendo is not
/// halfway (WRITE-17).
pub fn load_in(locks: &Path, path: &Path) -> Result<Note> {
    note_of(path, String::from_utf8(atomic::read(locks, path)?)?)
}

/// The file `path` is a file longer than `large` bytes: a large document, which zendo does not
/// read whole (A6b draft).
pub fn larger_than(path: &Path, large: u64) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > large)
}

/// A read that a write of a second zendo kept from the file (S71-20).
pub fn is_busy(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == ErrorKind::WouldBlock)
}

fn note_of(path: &Path, body: String) -> Result<Note> {
    let modified: DateTime<Local> = fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::now())
        .into();
    Ok(Note::of(path, body, modified))
}

/// When the head of the checkout that holds `path` moved last: a commit, a checkout, a reset.
/// Reads the files of git and starts no git.
pub fn git_moved(path: &Path) -> Option<SystemTime> {
    let dir = repo::git_dir(&repo::root(path)?)?;
    let modified = |file: &str| fs::metadata(dir.join(file)).and_then(|m| m.modified()).ok();
    modified("logs/HEAD").max(modified("HEAD"))
}

/// The git branch of the checkout that holds `path`: of the nearest repository at or above it,
/// a main checkout or a worktree (ZENDO-9). A detached head gives its first 7 chars. Reads the
/// files of git and starts no git (FILES-65).
pub fn git_branch(path: &Path) -> Option<String> {
    let dir = repo::git_dir(&repo::root(path)?)?;
    let head = fs::read_to_string(dir.join("HEAD")).ok()?;
    let head = head.trim();
    let name = match head.strip_prefix("ref: refs/heads/") {
        Some(b) => b.to_string(),
        None => head.chars().take(7).collect(),
    };
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
