//! Notes are plain markdown files in one folder of the repo.
//! The first `# ` line is the title. The file name starts with the date.

use anyhow::{Context, Result};
use chrono::{DateTime, Local, NaiveDate};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct Note {
    pub path: PathBuf,
    pub title: String,
    pub created: Option<NaiveDate>,
    pub modified: DateTime<Local>,
    /// The text: read only, so that the hash made of it stays the hash of it. The writes and the
    /// loglet of a save share it (BUDGET-1).
    body: crate::text::shared::Shared,
    /// The hash of `body`: made with a note that the runtime reads, and by the runtime for a text
    /// of the model (`sums.rs`). A new text comes in a new note, so a draw of the note reads no
    /// text (BUDGET-1), and the note holds no cell that a draw fills (MODEL-3, B4D-4).
    hash: sums::TextHash,
    /// The lines of `body`, counted once: the view of a code file reads it on each draw (BUDGET-1).
    lines: usize,
}

impl Note {
    /// The note `path` with the title `title` and the text `body`, with no read of the file.
    pub fn new(path: PathBuf, title: String, created: Option<NaiveDate>, modified: DateTime<Local>, body: impl Into<crate::text::shared::Shared>) -> Note {
        Note::made(path, title, created, modified, body.into()).hashed_now()
    }

    /// The lines of the text, as `body().lines().count()`, with no read of the text.
    pub fn line_count(&self) -> usize {
        self.lines
    }

    /// The text of the note.
    pub fn body(&self) -> &str {
        &self.body
    }

    /// The text of the note, shared with no copy.
    pub fn shared_body(&self) -> &crate::text::shared::Shared {
        &self.body
    }

    pub fn stem(&self) -> String {
        self.path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// The link name: the file stem without its date prefix.
    pub fn link_name(&self) -> String {
        strip_date(&self.stem()).to_string()
    }

    pub fn tags(&self) -> Vec<String> {
        tags_in(&self.body)
    }

    pub fn words(&self) -> usize {
        self.body.split_whitespace().count()
    }

    /// True when this note has a `[[name]]` link to `other`.
    pub fn links_to(&self, other: &Note) -> bool {
        let a = format!("[[{}]]", other.link_name());
        let b = format!("[[{}]]", other.stem());
        self.path != other.path && (self.body.contains(&a) || self.body.contains(&b))
    }
}

#[derive(Default)]
pub struct Store {
    pub root: PathBuf,
    pub dir: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf, dir: PathBuf) -> Self {
        Self { root, dir }
    }

    pub fn rel<'a>(&self, path: &'a Path) -> &'a Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }

    /// The notes in the folder, read under their locks in `locks` (WRITE-17). A missing folder is
    /// no error: zendo creates it with the first note.
    pub fn load_all(&self, locks: &Path) -> Result<Vec<Note>> {
        self.load_all_busy(locks, u64::MAX).map(|(notes, _)| notes)
    }

    /// The notes in the folder as `load_all` gives them, and the notes that a second zendo writes
    /// now: their read is busy, and the caller keeps the text that it knows (S71-23). A note
    /// longer than `large` bytes is not read: it opens from its windows (A6b draft).
    pub fn load_all_busy(&self, locks: &Path, large: u64) -> Result<(Vec<Note>, Vec<PathBuf>)> {
        let (mut notes, mut busy) = (Vec::new(), Vec::new());
        let dir = match fs::read_dir(&self.dir) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((notes, busy)),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", self.dir.display())),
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
        notes.sort_by_key(|b| std::cmp::Reverse(b.modified));
        Ok((notes, busy))
    }

    /// A free path for a new note: `<dir>/<date>-<slug>.md`.
    pub fn path_for(&self, title: &str, date: NaiveDate) -> PathBuf {
        let slug = slug(title);
        let slug = if slug.is_empty() { "note".to_string() } else { slug };
        let base = format!("{}-{}", date.format("%Y-%m-%d"), slug);
        let mut path = self.dir.join(format!("{base}.md"));
        let mut n = 2;
        while path.exists() {
            path = self.dir.join(format!("{base}-{n}.md"));
            n += 1;
        }
        path
    }
}

/// The note of the file `path`, read as it is: for the hits of find, which only show.
pub fn load(path: &Path) -> Result<Note> {
    note_of(path, fs::read_to_string(path)?)
}

/// The note of the file `path`, read under its lock in `locks`, so that a write of zendo is not
/// halfway (WRITE-17).
pub fn load_in(locks: &Path, path: &Path) -> Result<Note> {
    note_of(path, String::from_utf8(crate::atomic::read(locks, path)?)?)
}

/// The file `path` is a file longer than `large` bytes: a large document, which zendo does not
/// read whole (A6b draft).
pub fn larger_than(path: &Path, large: u64) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > large)
}

/// A read that a write of a second zendo kept from the file (S71-20).
pub fn is_busy(error: &anyhow::Error) -> bool {
    error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock)
}

fn note_of(path: &Path, body: String) -> Result<Note> {
    let modified: DateTime<Local> = fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::now())
        .into();
    Ok(Note::of(path, body, modified))
}

impl Note {
    /// The note of the file `path` with the text `body`, changed last at `modified`: no read.
    pub fn of(path: &Path, body: impl Into<crate::text::shared::Shared>, modified: DateTime<Local>) -> Note {
        Note::unhashed(path, body.into(), modified).hashed_now()
    }

    /// The note of `of` with no hash of its text yet: the runtime makes it (`sums.rs`).
    pub fn unhashed(path: &Path, body: crate::text::shared::Shared, modified: DateTime<Local>) -> Note {
        let (title, created) = name_of(path, &body);
        Note::made(path.to_path_buf(), title, created, modified, body)
    }
}

/// The title and the date of creation of the note `path` with the text `body`.
fn name_of(path: &Path, body: &str) -> (String, Option<NaiveDate>) {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let created = stem
        .get(..10)
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    // Only markdown has a `# ` title; other files use their name.
    let is_md = path.extension().is_some_and(|e| e == "md");
    let title = if is_md { title_of(body) } else { None }
        .unwrap_or_else(|| if is_md { strip_date(&stem).replace('-', " ") } else { path.file_name().unwrap_or_default().to_string_lossy().into_owned() });
    (title, created)
}

pub fn title_of(body: &str) -> Option<String> {
    body.lines()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| l.trim().strip_prefix("# "))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    out.chars().take(60).collect::<String>().trim_end_matches('-').to_string()
}

pub fn strip_date(stem: &str) -> &str {
    let b = stem.as_bytes();
    let is_date = b.len() > 11
        && b[..10].iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
        && b[10] == b'-';
    if is_date { &stem[11..] } else { stem }
}

/// Tags are `#word` tokens outside headings and code fences.
pub fn tags_in(body: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    let mut fence = false;
    for line in body.lines() {
        match line_tags(line) {
            None => fence = !fence,
            Some(found) if !fence => found.into_iter().for_each(|tag| add_tag(&mut tags, tag)),
            Some(_) => {}
        }
    }
    tags
}

/// The tags of one line outside a code fence, none on a heading; no list at a line that opens or
/// closes a code fence.
pub fn line_tags(line: &str) -> Option<Vec<String>> {
    let t = line.trim_start();
    if t.starts_with("```") {
        return None;
    }
    let mut tags = Vec::new();
    if t.starts_with('#') && t.trim_start_matches('#').starts_with(' ') {
        return Some(tags);
    }
    for word in line.split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == ')') {
        if let Some(tag) = word.strip_prefix('#') {
            let tag: String = tag.chars().take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
            if !tag.is_empty() && !tag.chars().all(|c| c.is_ascii_digit()) {
                add_tag(&mut tags, tag);
            }
        }
    }
    Some(tags)
}

/// The tag `tag` at the end of `tags`, when it is not there yet: the tags keep the order in which
/// they first come.
pub fn add_tag(tags: &mut Vec<String>, tag: String) {
    if !tags.contains(&tag) {
        tags.push(tag);
    }
}

/// When the head of the checkout that holds `path` moved last: a commit, a checkout, a reset.
/// Reads the files of git and starts no git.
pub fn git_moved(path: &Path) -> Option<std::time::SystemTime> {
    let dir = crate::repo::git_dir(&crate::repo::root(path)?)?;
    let modified = |file: &str| fs::metadata(dir.join(file)).and_then(|m| m.modified()).ok();
    modified("logs/HEAD").max(modified("HEAD"))
}

/// The git branch of the checkout that holds `path`: of the nearest repository at or above it,
/// a main checkout or a worktree (ZENDO-9). A detached head gives its first 7 chars. Reads the
/// files of git and starts no git (FILES-65).
pub fn git_branch(path: &Path) -> Option<String> {
    let dir = crate::repo::git_dir(&crate::repo::root(path)?)?;
    let head = fs::read_to_string(dir.join("HEAD")).ok()?;
    let head = head.trim();
    let name = match head.strip_prefix("ref: refs/heads/") {
        Some(b) => b.to_string(),
        None => head.chars().take(7).collect(),
    };
    (!name.is_empty()).then_some(name)
}

#[path = "notes_sums.rs"]
mod sums;
pub use sums::{bytes_digested, bytes_read, digest, hash_text};

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
