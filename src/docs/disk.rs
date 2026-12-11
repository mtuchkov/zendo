//! Looks at the disk beside the documents themselves: whether the notes changed, which checkouts
//! are there and on which branch, the structure file, and which files differ from a known text.
//! Each function here reads the disk, so the runtime calls it away from the UI loop (ADR 0028).
use super::notes::{git_branch, git_moved};
use super::structure::{self, Structure};
use super::tree::worktree;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What to look at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub root: PathBuf,
    /// The notes folder.
    pub notes: PathBuf,
    /// The open document.
    pub open: Option<PathBuf>,
    /// The paths whose branch the screen can show.
    pub branches: Vec<PathBuf>,
    /// The number of agent sessions: each one can have a worktree.
    pub sessions: usize,
    /// The paths that the screen names: the look tells which ones are not there.
    pub exist: Vec<PathBuf>,
    /// The files to stamp: the rules of git that the colors of the tabs depend on (TABS-22).
    pub stamp: Vec<PathBuf>,
    /// The number of the look, which its answer has too: the core tells an answer that is
    /// older than one that it has, and the answer to a look that it asked for (TICKET-1).
    pub number: u64,
}

/// When the file and its backup `name~~` changed last, and how long they are: a look tells a
/// change of either (WRITE-28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub file: Option<(SystemTime, u64)>,
    pub backup: Option<(SystemTime, u64)>,
}

/// What the look found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The root has a `.git`.
    pub repo: bool,
    /// When the structure file changed last; none: no file.
    pub structure: Option<SystemTime>,
    /// The number of the notes, and the newest change of a note or of the open document.
    pub notes: (usize, Option<SystemTime>),
    /// The notes and the open document whose backup `name~~` is there: no change from outside
    /// (WRITE-24), but its end ends the write of a second zendo, whose change the read of a load
    /// may have missed (S71-27).
    pub backups: BTreeMap<PathBuf, Stamp>,
    /// The open document of the look, and whether its file is there.
    pub open: Option<(PathBuf, bool)>,
    /// The branch of the checkout of each path that the look named.
    pub branches: Vec<(PathBuf, Option<String>)>,
    /// The agent sessions whose worktree is there.
    pub worktrees: BTreeSet<usize>,
    /// The paths of `exist` that are not there.
    pub absent: BTreeSet<PathBuf>,
    /// The text of the prompt file of the repository; none: no file.
    pub prompt: Option<String>,
    /// When the head of git moved last, in the checkout of the open document, else of the root.
    pub git: Option<SystemTime>,
    /// Each file of `stamp`, with when it changed last and how long it is; none: not there.
    pub stamps: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
    /// The number of the look that this is the answer to.
    pub number: u64,
}

pub fn look(look: &Look) -> Seen {
    let modified = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let entries: Vec<std::fs::DirEntry> = std::fs::read_dir(&look.notes).map(|dir| dir.flatten().collect()).unwrap_or_default();
    let notes: Vec<Option<SystemTime>> = entries.iter().filter(|e| e.path().extension().is_some_and(|x| x == "md")).map(|e| e.metadata().and_then(|m| m.modified()).ok()).collect();
    let open = look.open.as_deref().and_then(modified);
    Seen {
        repo: crate::repo::is_repo(&look.root),
        structure: modified(&look.root.join(structure::FILE)),
        notes: (notes.len(), notes.iter().copied().chain([open]).max().flatten()),
        backups: backups(&entries, look.open.as_deref()),
        open: look.open.clone().map(|path| (path.clone(), path.exists())),
        branches: look.branches.iter().map(|path| (path.clone(), git_branch(path))).collect(),
        worktrees: (1..look.sessions).filter(|n| worktree::of(&look.root, *n).is_some()).collect(),
        absent: look.exist.iter().filter(|path| !path.exists()).cloned().collect(),
        prompt: std::fs::read_to_string(crate::setup::state::prompt_file(&look.root)).ok(),
        git: git_moved(look.open.as_deref().unwrap_or(&look.root)),
        stamps: look.stamp.iter().map(|path| (path.clone(), file_stamp(path))).collect(),
        number: look.number,
    }
}

/// The files whose backup `name~~` is there, with their stamps: of the entries of the notes
/// folder, and of the open document `open`, whose backup is beside the file that a link names
/// (WRITE-24, WRITE-28, S71-27, W72-5).
fn backups(entries: &[std::fs::DirEntry], open: Option<&Path>) -> BTreeMap<PathBuf, Stamp> {
    use std::os::unix::ffi::OsStrExt;
    let file_of = |backup: PathBuf| backup.as_os_str().as_bytes().strip_suffix(b"~~").map(|file| PathBuf::from(std::ffi::OsStr::from_bytes(file)));
    let notes = entries.iter().map(std::fs::DirEntry::path).filter(|p| crate::atomic::is_backup(p)).filter_map(file_of);
    let open = open.filter(|p| std::fs::symlink_metadata(crate::atomic::backup_for(p)).is_ok()).map(Path::to_path_buf);
    notes.chain(open).map(|file| (file.clone(), stamp(&file))).collect()
}

/// When `file` and its backup changed last, and how long they are.
fn stamp(file: &Path) -> Stamp {
    Stamp { file: file_stamp(file), backup: file_stamp(&crate::atomic::backup_for(file)) }
}

/// When `path` changed last, and how long it is; none: it is not there.
fn file_stamp(path: &Path) -> Option<(SystemTime, u64)> {
    std::fs::metadata(path).ok().map(|m| (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len()))
}

/// The structure file of `root` as it is now.
#[derive(Clone, Debug, Default)]
pub struct StructureNow {
    /// None: no file. An error: the first line of why it does not parse.
    pub structure: Option<Result<Structure, String>>,
    /// The things in the file that zendo does not understand.
    pub issues: usize,
    pub seen: Option<SystemTime>,
}

pub fn load_structure(root: &Path) -> StructureNow {
    let structure = Structure::load(root);
    let issues = match (&structure, crate::setup::doctor::structure_problem(root)) {
        (Some(Ok(_)), Some(crate::setup::doctor::Problem::Issues(list))) => list.len(),
        _ => 0,
    };
    StructureNow { structure, issues, seen: std::fs::metadata(root.join(structure::FILE)).and_then(|m| m.modified()).ok() }
}

/// The files of `known`, relative to `root`, whose text has a different hash now; read under the
/// locks in `locks` (WRITE-17).
pub fn changed_files(root: &Path, locks: &Path, known: &[(String, String)]) -> BTreeSet<PathBuf> {
    let differs = |rel: &str, hash: &str| text_of(locks, &root.join(rel)).is_some_and(|text| crate::setup::state::hash(&text) != hash);
    known.iter().filter(|(rel, hash)| differs(rel, hash)).map(|(rel, _)| PathBuf::from(rel)).collect()
}

/// Where a text comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    File(PathBuf),
    /// Whether the path is a file: an empty text when it is, with no read of its content.
    IsFile(PathBuf),
    /// The file `rel`, from the root, in the last commit of its checkout: of its worktree when
    /// it is in one (FILES-34).
    Head { root: PathBuf, rel: String },
    /// The document `doc`, from the root, in the last commit of `main` (FILES-48).
    Main { root: PathBuf, doc: String },
    /// The file `rel`, from the root, in the commit `rev` of its checkout (WORK-6, WORK-14).
    At { root: PathBuf, rel: String, rev: crate::docs::tree::base::Rev },
}

/// The text of the file `path`, read under its lock in `locks`, so that a write of zendo is not
/// halfway (WRITE-17); none when it cannot be read or is not UTF-8.
fn text_of(locks: &Path, path: &Path) -> Option<String> {
    String::from_utf8(crate::atomic::read(locks, path).ok()?).ok()
}

/// The text of `source`; none when there is no such file or commit. Git runs as a process; a file
/// is read under its lock in `locks`.
pub fn read(locks: &Path, source: &Source) -> Option<String> {
    let show = |dir: &Path, spec: String| show(dir, &spec);
    match source {
        Source::File(path) => text_of(locks, path),
        Source::IsFile(path) => path.is_file().then(String::new),
        Source::Head { root, rel } => match worktree::split(rel) {
            Some((wt, rest)) => show(&root.join(wt), format!("HEAD:{rest}")),
            None => show(root, format!("HEAD:{rel}")),
        },
        Source::Main { root, doc } => show(root, format!("main:{doc}")),
        // The runtime reads a file at a commit of its checkout with `runtime::tree_git_read`, before
        // it reads any other source here.
        Source::At { .. } => None,
    }
}

/// The text of `spec` (`commit:path`) in the repository of `dir`; none when there is no such file
/// or commit. A spec that starts with `-` would be an option of git: none.
pub(crate) fn show(dir: &Path, spec: &str) -> Option<String> {
    if spec.starts_with('-') {
        return None;
    }
    let out = std::process::Command::new("git").args(["show", spec]).current_dir(dir).stderr(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The last commit that changed the file `rel`, from the root: its id, date, message and diff,
/// at most `max` chars. A file of a worktree: the branch of the worktree (FILES-34).
pub fn last_commit(root: &Path, rel: &str, max: usize) -> Option<String> {
    let (dir, rel) = match worktree::split(rel) {
        Some((wt, rest)) => (root.join(wt), rest),
        None => (root.to_path_buf(), rel),
    };
    let out = std::process::Command::new("git")
        .args(["log", "-1", "--date=short", "--format=%h %ad %s%n%b", "-p", "--", rel])
        .current_dir(dir)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    (out.status.success() && !text.trim().is_empty()).then(|| text.chars().take(max).collect())
}

/// The longest text of a commit in the input of a recap.
const COMMIT_MAX: usize = 8000;

/// What a recap of a file needs from the disk and from git.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecapInput {
    /// The path of the file, from the root.
    pub rel: String,
    pub text: String,
    /// The file in git HEAD; none: git does not have it.
    pub head: Option<String>,
    /// The last commit that changed the file.
    pub commit: Option<String>,
}

/// The input for the recap of the first file of `candidates` that needs one. A candidate is a
/// path from `root` and the hash of the text that its recap is of. With `auto`, a file without
/// text and a file whose recap is of its text need none.
pub fn recap_input(root: &Path, locks: &Path, candidates: &[(String, Option<String>)], auto: bool, hash: impl Fn(&str) -> String) -> Option<RecapInput> {
    let needs = |text: &str, of: &Option<String>| !auto || (!text.trim().is_empty() && of.as_deref() != Some(hash(text).as_str()));
    let (rel, text) = candidates.iter().find_map(|(rel, of)| {
        let text = text_of(locks, &root.join(rel))?;
        needs(&text, of).then(|| (rel.clone(), text))
    })?;
    let head = read(locks, &Source::Head { root: root.to_path_buf(), rel: rel.clone() });
    let commit = head.as_ref().and_then(|_| last_commit(root, &rel, COMMIT_MAX));
    Some(RecapInput { rel, text, head, commit })
}

/// The files of the repository, from its root; what git ignores and the backups `name~~` of zendo
/// are left out (WRITE-24).
pub fn repo_files(root: &Path) -> Vec<PathBuf> {
    let walk = ignore::WalkBuilder::new(root).hidden(true).git_ignore(true).require_git(false).build();
    walk.flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && !crate::atomic::is_backup(e.path()))
        .filter_map(|e| e.path().strip_prefix(root).ok().map(Path::to_path_buf))
        .take(20_000)
        .collect()
}

/// The names of the folders in the folder `parent` of the repository, without the hidden ones.
pub fn folders_in(root: &Path, parent: &str) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(root.join(parent)) else { return Vec::new() };
    let names = dir.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| PathBuf::from(e.file_name()));
    names.filter(|name| !name.to_string_lossy().starts_with('.')).collect()
}

/// What the file of a chip gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The text of the file, for the chip window.
    Text(String),
    /// The file is open in the program of the system (CLAUDE-52).
    Outside,
    /// The file is gone, or does not open: the words for the chip window (CLAUDE-53).
    Failed(String),
}

/// The most bytes of a file that the chip window reads.
const MOST: u64 = 1 << 20;

/// Open the file of a chip: its text, or, for an image and a file that is not text, the program
/// of the system through `outside`.
pub fn open_chip(path: &Path, image: bool, outside: fn(&Path) -> std::io::Result<()>) -> Opened {
    use std::io::Read;
    let failed = |error: std::io::Error| Opened::Failed(format!("{} does not open: {error}", path.display()));
    let in_system = || outside(path).map_or_else(failed, |()| Opened::Outside);
    if !path.exists() {
        return Opened::Failed(format!("{} is gone", path.display()));
    }
    if image {
        return in_system();
    }
    let mut bytes = Vec::new();
    match std::fs::File::open(path).and_then(|file| file.take(MOST).read_to_end(&mut bytes)) {
        Err(error) => failed(error),
        Ok(_) if bytes.contains(&0) => in_system(),
        Ok(_) => String::from_utf8(bytes).map_or_else(|_| in_system(), Opened::Text),
    }
}

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
