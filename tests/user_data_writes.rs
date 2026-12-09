//! FAIL-2: zendo writes user data only through `zendo::atomic`, so a write is complete or does not
//! happen. The writer of the documents is the writer of the runtime (`runtime/writer.rs`, one
//! queue for each path), which writes in place with a backup through `atomic::lock` and
//! `Locked::write` (ADR 0029, WRITE-8); the config, the keymap, doctor, setup and the fonts write
//! the same way through `atomic::update` and `atomic::in_place`, under the locks of the runtime
//! (WRITE-17). A file of `src` may write a file in another way only when it is in `OWN`: it writes
//! a file of zendo itself, not user data. The write by a temporary file and a rename (`atomic::write`) puts a new file in
//! place of the old one, so it is only for the files of `RENAMES` (ADR 0029, WRITE-5).

use std::path::{Path, PathBuf};

/// The files of `src` that write files of zendo itself, with what they write.
const OWN: [(&str, &str); 23] = [
    ("src/atomic.rs", "the atomic write itself, to a temporary file and a rename"),
    ("src/atomic/in_place.rs", "the writer of user data: the write in place with a backup, under a lock, that the writer of the runtime calls for each document (ADR 0029, WRITE-8)"),
    ("src/atomic/lock.rs", "the lock files of zendo itself in the folder of the locks (WRITE-17)"),
    ("src/telemetry/log.rs", "the telemetry log: whole lines appended to the files of this process (ADR 0025)"),
    ("src/agent/acp.rs", "the log of the agent"),
    ("src/session/pty.rs", "the hook settings and the MCP config of a session"),
    ("src/setup/state.rs", "the .gitignore of .zendo"),
    ("src/runtime/perform.rs", "the files of zendo itself in .zendo: the state and the index of the logs, each to a temporary file and a rename, and the lines of the log of the background mode"),
    ("src/setup/logs.rs", "the index of the logs"),
    ("src/setup/doctor/upgrade.rs", "the cache of the update check"),
    ("src/setup/fonts/mod.rs", "the list of the recommended fonts that zendo named"),
    ("src/setup/fonts/install.rs", "the font files, with a temporary file and a rename"),
    ("src/text/clipboard.rs", "a pasted image in the data folder"),
    ("src/board/journal.rs", "the journal of the message board: appends under a lock, compaction through zendo::atomic (ADR 0021)"),
    ("src/bin/", "the mock programs of the tests"),
    ("src/tea_demo/runtime/safe_file.rs", "the files of the tea demo, in place with a backup (WRITE-8); the demo uses no zendo code (TEA-1)"),
    ("src/tea_demo/runtime/telemetry.rs", "the telemetry lines of the tea demo"),
    ("src/runtime/test_folder.rs", "the lock file of the folder of a test, in the folder of the locks of the checkout, which a second run of the test waits for"),
    ("src/setup/sync/pull.rs", "the mark of a pull of the notes sync in `.git/zendo/pulling`: each note that it wrote, appended after the write (B4B-100)"),
    ("src/setup/sync/lock.rs", "the lock file of the notes sync, `~/.zendo/notes-sync.lock`, with the pid and the folder of its holder (NOTESREP-15)"),
    ("src/setup/sync/mirror.rs", "the stage of the sync of the notes in `.git/zendo/stage`: copies of the notes that only git reads, so that no git reads a note that a write changes in place (B4B-1)"),
    ("src/runtime/tty.rs", "the terminal of stdout, opened again by its name for the writer of the frames; no file is written (FAIL-8)"),
    ("src/tea_demo/runtime/test_folder.rs", "the lock file of the folder of a test of the tea demo, in the folder of the locks of the checkout"),
];

/// The calls that write a file: also `std::fs::…`, and `OpenOptions::new()` and `File::options()`
/// with their options on the next lines.
const WRITES: [&str; 6] = ["fs::write(", "File::create(", "File::create_new(", "OpenOptions::new(", "File::options(", "fs::copy("];

/// The functions of `std::fs` that write a file, which an import can name with no `fs::` before
/// them, also under a name of its own (`use std::fs::write as put`, A3R-13).
const WRITE_IMPORTS: [&str; 2] = ["write", "copy"];

/// The files of `src` that write a file by a temporary file and a rename, with what they write:
/// files of zendo itself, a link that becomes a file, and a move that the user asks for.
const RENAMES: [(&str, &str); 10] = [
    ("src/atomic.rs", "the write by a temporary file and a rename itself, for the files of this list"),
    ("src/atomic/backup.rs", "the backup that zendo keeps beside a file in a conflict, a whole new file that gets the name of the backup by a rename where the file system has no links (WRITE-19, WRITE-30)"),
    ("src/runtime/perform_files.rs", "the move of a note or a folder that the user asks for: the file keeps its content and its identity under the new name"),
    ("src/runtime/perform.rs", "the files of zendo itself in .zendo: the state and the index of the logs"),
    ("src/setup/logs.rs", "the index of the logs of zendo"),
    ("src/setup/fonts/install.rs", "the font files that zendo installs, with a temporary file and a rename"),
    ("src/board/beats.rs", "the heartbeats of the sessions on the message board"),
    ("src/board/journal.rs", "the compaction of the journal of the message board (ADR 0021)"),
    ("src/setup/doctor/fix.rs", "the copy of the structure file in the data folder of zendo, before a fix"),
    ("src/setup/sync/", "the files of the notes sync in its folders and in `.git/zendo`, and a link of the notes that the remote made a file: the link becomes a file, and the file that it named stays"),
];

/// The calls of the write by a temporary file and a rename, and the rename itself, which also
/// puts a new file in place of a file of the user (A3R-3).
const RENAME_WRITES: [&str; 4] = ["atomic::write(", "atomic::write_with(", "atomic::replace(", "fs::rename("];

/// The rename of `std::fs` by an import (`use std::fs::rename as mv`, A3R-13).
const RENAME_IMPORTS: [&str; 1] = ["rename"];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") && !p.to_string_lossy().ends_with("_tests.rs") {
            out.push(p);
        }
    }
}

/// The names that the `use std::fs::…;` imports of `text` take from `std::fs`, before any `as`.
fn fs_imports(text: &str) -> Vec<&str> {
    let lists = text.split("use std::fs::").skip(1).filter_map(|rest| rest.split(';').next());
    lists.flat_map(|list| list.trim().trim_start_matches('{').trim_end_matches('}').split(',')).filter_map(|item| item.split_whitespace().next()).collect()
}

/// `text` calls a write of `calls`, or imports a function of `imports` from `std::fs`.
fn writes(text: &str, calls: &[&str], imports: &[&str]) -> bool {
    calls.iter().any(|w| text.contains(w)) || fs_imports(text).iter().any(|name| imports.contains(name))
}

/// The files of `src`, from the root of the crate, that call a write of `calls` or import a
/// function of `imports`.
fn writers(calls: &[&str], imports: &[&str]) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    let mut out: Vec<String> = files
        .iter()
        .filter(|p| writes(&std::fs::read_to_string(p).unwrap(), calls, imports))
        .map(|p| p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    out.sort();
    out
}

/// `file` is in `list`: its name, or a folder that ends with `/`.
fn listed(list: &[(&str, &str)], file: &str) -> bool {
    list.iter().any(|(p, _)| if p.ends_with('/') { file.starts_with(p) } else { file == *p })
}

/// The entries of `list` that no file of `writers` matches.
fn stale<'a>(list: &[(&'a str, &str)], writers: &[String]) -> Vec<&'a str> {
    list.iter().map(|(p, _)| *p).filter(|p| !writers.iter().any(|f| listed(&[(p, "")], f))).collect()
}

#[test]
fn user_data_goes_through_the_atomic_write() {
    let writers = writers(&WRITES, &WRITE_IMPORTS);
    let direct: Vec<&String> = writers.iter().filter(|f| !listed(&OWN, f)).collect();
    assert!(direct.is_empty(), "these files write a file without zendo::atomic (FAIL-2); write a document through the writer of the runtime (Cmd::WriteNote, atomic::Locked::write), other user data through zendo::atomic, or add the file to OWN when it writes a file of zendo itself:\n{direct:#?}");
    let stale = stale(&OWN, &writers);
    assert!(stale.is_empty(), "these entries of OWN write no file any more; remove them:\n{stale:#?}");
}

// FAIL-2, WRITE-5, WRITE-8, ADR 0029: user data goes in place, with a backup, under the lock:
// the config, the keymap, doctor, setup and the fonts too. Only the files of `RENAMES` write by a
// temporary file and a rename.
#[test]
fn user_data_is_written_in_place() {
    let writers = writers(&RENAME_WRITES, &RENAME_IMPORTS);
    let renames: Vec<&String> = writers.iter().filter(|f| !listed(&RENAMES, f)).collect();
    assert!(renames.is_empty(), "these files write a file by a temporary file and a rename (atomic::write), which replaces the file of the user; write user data in place with atomic::in_place or atomic::Locked::write, or add the file to RENAMES when it writes a file of zendo itself:\n{renames:#?}");
    let stale = stale(&RENAMES, &writers);
    assert!(stale.is_empty(), "these entries of RENAMES write no file by a rename any more; remove them:\n{stale:#?}");
}

// FAIL-2, A3R-13: the check sees a write by `File::create_new` and a write or a rename that an
// import of `std::fs` names, also under a name of its own; an import of `File` or of the module
// alone is no write.
#[test]
fn the_check_sees_each_form_of_a_write() {
    assert!(writes("let f = File::create_new(path)?;", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::rename as mv;\nmv(a, b)?;", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(writes("use std::fs::{self, write};\nwrite(p, b)?;", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::{File, copy as dup};", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("use std::fs::{self, File, OpenOptionsExt};\nuse std::fs::read;", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("use std::fs::{self, File};", &RENAME_WRITES, &RENAME_IMPORTS));
}
