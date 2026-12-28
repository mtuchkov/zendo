//! Looks at the disk beside the documents themselves: the structure file, which files differ from
//! a known text, and the text of a source. The values that these functions give, and what a look
//! asks and finds, are `core::shared::disk`. Each function here reads the disk, so the runtime
//! calls it away from the UI loop (ADR 0028).
use super::{delta, structure};
use crate::atomic;
use crate::core::shared::RecapInput;
use crate::core::shared::disk::{Opened, Source, StructureNow};
use crate::core::shared::structure::Structure;
use crate::text::{fnv, worktree};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::{fs, io, process};

/// The structure file of `root` as it is now.
pub fn load_structure(root: &Path) -> StructureNow {
    let structure = structure::load(root);
    let issues = match &structure {
        Some(Ok(_)) => structure_issues(root),
        _ => 0,
    };
    StructureNow {
        structure,
        issues,
        seen: fs::metadata(root.join(Structure::FILE))
            .and_then(|m| m.modified())
            .ok(),
    }
}

/// The things in the structure file of `root` that zendo does not understand, as `zendo doctor`
/// counts them: none in a file that cannot be read or does not parse.
fn structure_issues(root: &Path) -> usize {
    let Ok(text) = fs::read_to_string(root.join(Structure::FILE)) else {
        return 0;
    };
    let report = structure::check(&text, root);
    report.parsed.map_or(0, |_| report.issues.len())
}

/// The files of `known`, relative to `root`, whose text has a different hash now; read under the
/// locks in `locks` (WRITE-17).
pub fn changed_files(root: &Path, locks: &Path, known: &[(String, String)]) -> BTreeSet<PathBuf> {
    let differs = |rel: &str, hash: &str| {
        text_of(locks, &root.join(rel)).is_some_and(|text| fnv::hash(&text) != hash)
    };
    known
        .iter()
        .filter(|(rel, hash)| differs(rel, hash))
        .map(|(rel, _)| PathBuf::from(rel))
        .collect()
}

/// The text of the file `path`, read under its lock in `locks`, so that a write of zendo is not
/// halfway (WRITE-17); none when it cannot be read or is not UTF-8.
fn text_of(locks: &Path, path: &Path) -> Option<String> {
    String::from_utf8(atomic::read(locks, path).ok()?).ok()
}

/// The text of `source`; none when there is no such file or commit. Git runs as a process; a file
/// is read under its lock in `locks`.
pub fn read(locks: &Path, source: &Source) -> Option<String> {
    let show = |dir: &Path, spec: String| show(dir, &spec);
    match source {
        Source::File(path) => text_of(locks, path),
        Source::IsFile(path) => path.is_file().then(String::new),
        Source::Identity(path) => identity(path),
        Source::Head { root, rel } => match worktree::split(rel) {
            Some((wt, rest)) => show(&root.join(wt), format!("HEAD:{rest}")),
            None => show(root, format!("HEAD:{rel}")),
        },
        Source::Main { root, doc } => show(root, format!("main:{doc}")),
        // The runtime reads a file at a commit of its checkout with `runtime::docs::tree_git_read`,
        // before it reads any other source here.
        Source::At { .. } => None,
    }
}

/// The file that `path` names, through symbolic links: its device and its inode, which a hard link
/// and another case of the letters share too (TABS-29).
#[cfg(unix)]
fn identity(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path).ok()?;
    Some(format!("{}:{}", meta.dev(), meta.ino()))
}

/// The file that `path` names, through symbolic links: its path with the links resolved (TABS-29).
#[cfg(not(unix))]
fn identity(path: &Path) -> Option<String> {
    Some(fs::canonicalize(path).ok()?.display().to_string())
}

/// The text of `spec` (`commit:path`) in the repository of `dir`; none when there is no such file
/// or commit. A spec that starts with `-` would be an option of git: none.
pub(crate) fn show(dir: &Path, spec: &str) -> Option<String> {
    if spec.starts_with('-') {
        return None;
    }
    let out = process::Command::new("git")
        .args(["show", spec])
        .current_dir(dir)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The last commit that changed the file `rel`, from the root: its id, date, message and diff,
/// at most `max` chars. A file of a worktree: the branch of the worktree (FILES-34).
pub fn last_commit(root: &Path, rel: &str, max: usize) -> Option<String> {
    let (dir, rel) = match worktree::split(rel) {
        Some((wt, rest)) => (root.join(wt), rest),
        None => (root.to_path_buf(), rel),
    };
    let out = process::Command::new("git")
        .args([
            "log",
            "-1",
            "--date=short",
            "--format=%h %ad %s%n%b",
            "-p",
            "--",
            rel,
        ])
        .current_dir(dir)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    (out.status.success() && !text.trim().is_empty()).then(|| text.chars().take(max).collect())
}

/// The longest text of a commit in the input of a recap.
const COMMIT_MAX: usize = 8000;

/// The input for the recap of the first file of `candidates` that needs one. A candidate is a
/// path from `root` and the hash of the text that its recap is of. With `auto`, a file without
/// text and a file whose recap is of its text need none.
pub fn recap_input(
    root: &Path,
    locks: &Path,
    candidates: &[(String, Option<String>)],
    auto: bool,
    hash: impl Fn(&str) -> String,
) -> Option<RecapInput> {
    let needs = |text: &str, of: &Option<String>| {
        !auto || (!text.trim().is_empty() && of.as_deref() != Some(hash(text).as_str()))
    };
    let (rel, text) = candidates.iter().find_map(|(rel, of)| {
        let text = text_of(locks, &root.join(rel))?;
        needs(&text, of).then(|| (rel.clone(), text))
    })?;
    let head = read(
        locks,
        &Source::Head {
            root: root.to_path_buf(),
            rel: rel.clone(),
        },
    );
    let commit = head
        .as_ref()
        .and_then(|_| last_commit(root, &rel, COMMIT_MAX));
    let diff = head
        .as_deref()
        .map(|h| delta::unified(h, &text, &rel))
        .unwrap_or_default();
    Some(RecapInput {
        rel,
        text,
        head,
        commit,
        diff,
    })
}

/// The files of the repository, from its root; what git ignores and the backups `name~~` of zendo
/// are left out (WRITE-24).
pub fn repo_files(root: &Path) -> Vec<PathBuf> {
    let walk = ignore::WalkBuilder::new(root)
        .hidden(true)
        .git_ignore(true)
        .require_git(false)
        .build();
    walk.flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && !atomic::is_backup(e.path()))
        .filter_map(|e| e.path().strip_prefix(root).ok().map(Path::to_path_buf))
        .take(20_000)
        .collect()
}

/// The names of the folders in the folder `parent` of the repository, without the hidden ones.
pub fn folders_in(root: &Path, parent: &str) -> Vec<PathBuf> {
    let Ok(dir) = fs::read_dir(root.join(parent)) else {
        return Vec::new();
    };
    let names = dir
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| PathBuf::from(e.file_name()));
    names
        .filter(|name| !name.to_string_lossy().starts_with('.'))
        .collect()
}

/// The most bytes of a file that the chip window reads.
const MOST: u64 = 1 << 20;

/// Open the file of a chip: its text, or, for an image and a file that is not text, the program
/// of the system through `outside`.
pub fn open_chip(path: &Path, image: bool, outside: fn(&Path) -> io::Result<()>) -> Opened {
    use std::io::Read;
    let failed =
        |error: io::Error| Opened::Failed(format!("{} does not open: {error}", path.display()));
    let in_system = || outside(path).map_or_else(failed, |()| Opened::Outside);
    if !path.exists() {
        return Opened::Failed(format!("{} is gone", path.display()));
    }
    if image {
        return in_system();
    }
    let mut bytes = Vec::new();
    match fs::File::open(path).and_then(|file| file.take(MOST).read_to_end(&mut bytes)) {
        Err(error) => failed(error),
        Ok(_) if bytes.contains(&0) => in_system(),
        Ok(_) => String::from_utf8(bytes).map_or_else(|_| in_system(), Opened::Text),
    }
}

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
