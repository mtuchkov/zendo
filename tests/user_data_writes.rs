//! FAIL-2: zendo writes user data only through `zendo::atomic`, so a write is complete or does not
//! happen. The writer of the documents is the writer of the runtime (`runtime/writer.rs`, one
//! queue for each path), which writes in place with a backup through `atomic::lock` and
//! `Locked::write` (ADR 0029, WRITE-8); the config and the setup write through `atomic::write`. A
//! file of `src` may write a file in another way only when it is in `OWN`: it writes a file of
//! zendo itself, not user data.

use std::path::{Path, PathBuf};

/// The files of `src` that write files of zendo itself, with what they write.
const OWN: [(&str, &str); 22] = [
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
    ("src/setup/sync/mirror.rs", "the stage of the sync of the notes in `.git/zendo/stage`: copies of the notes that only git reads, so that no git reads a note that a write changes in place (B4B-1)"),
    ("src/runtime/tty.rs", "the terminal of stdout, opened again by its name for the writer of the frames; no file is written (FAIL-8)"),
    ("src/tea_demo/runtime/test_folder.rs", "the lock file of the folder of a test of the tea demo, in the folder of the locks of the checkout"),
];

/// The calls that write a file.
const WRITES: [&str; 3] = ["fs::write(", "File::create(", "OpenOptions::new("];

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

/// The files of `src`, from the root of the crate, that call a write of `WRITES`.
fn writers() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    let mut out: Vec<String> = files
        .iter()
        .filter(|p| WRITES.iter().any(|w| std::fs::read_to_string(p).unwrap().contains(w)))
        .map(|p| p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    out.sort();
    out
}

fn own(file: &str) -> bool {
    OWN.iter().any(|(p, _)| if p.ends_with('/') { file.starts_with(p) } else { file == *p })
}

#[test]
fn user_data_goes_through_the_atomic_write() {
    let writers = writers();
    let direct: Vec<&String> = writers.iter().filter(|f| !own(f)).collect();
    assert!(direct.is_empty(), "these files write a file without zendo::atomic (FAIL-2); write a document through the writer of the runtime (Cmd::WriteNote, atomic::Locked::write), other user data through zendo::atomic, or add the file to OWN when it writes a file of zendo itself:\n{direct:#?}");
    let stale: Vec<&str> = OWN.iter().map(|(p, _)| *p).filter(|p| !writers.iter().any(|f| if p.ends_with('/') { f.starts_with(p) } else { f == p })).collect();
    assert!(stale.is_empty(), "these entries of OWN write no file any more; remove them:\n{stale:#?}");
}
