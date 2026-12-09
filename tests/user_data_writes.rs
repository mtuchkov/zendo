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
    ("src/test_folder.rs", "the lock file of the folder of a test, in the folder of the locks of the checkout, which a second run of the test waits for"),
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

/// The names that the `use` items of `text` bind, anywhere in the file, with the paths that they
/// name: `use std::{fs::write as w, io}` binds `w` to `std::fs::write` (A3R-22).
fn bound(text: &str) -> Vec<(String, Vec<String>)> {
    struct Uses(Vec<(String, Vec<String>)>);
    impl Uses {
        fn tree(&mut self, prefix: &[String], tree: &syn::UseTree) {
            let at = |name: &syn::Ident| prefix.iter().cloned().chain([name.to_string()]).collect::<Vec<_>>();
            let path = |name: &syn::Ident| if name == "self" { prefix.to_vec() } else { at(name) };
            match tree {
                syn::UseTree::Path(p) => self.tree(&at(&p.ident), &p.tree),
                syn::UseTree::Name(n) => self.0.push((path(&n.ident).last().cloned().unwrap_or_default(), path(&n.ident))),
                syn::UseTree::Rename(r) => self.0.push((r.rename.to_string(), path(&r.ident))),
                // Each name of `std::fs`, under its own name (A3R-30).
                syn::UseTree::Glob(_) => self.0.push(("*".into(), prefix.to_vec())),
                syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
            }
        }
    }
    impl<'a> syn::visit::Visit<'a> for Uses {
        fn visit_item_use(&mut self, item: &'a syn::ItemUse) {
            self.tree(&[], &item.tree);
        }
        // `type F = std::fs::File;` names the type `F` too (A3R-30).
        fn visit_item_type(&mut self, item: &'a syn::ItemType) {
            if let syn::Type::Path(ty) = &*item.ty {
                self.0.push((item.ident.to_string(), ty.path.segments.iter().map(|s| s.ident.to_string()).collect()));
            }
        }
    }
    let mut uses = Uses(Vec::new());
    if let Ok(file) = syn::parse_file(text) {
        syn::visit::Visit::visit_file(&mut uses, &file);
    }
    uses.0
}

/// `text` calls a write of `calls`, also through a name of its own for `std::fs`, `File` or
/// `OpenOptions` (`use std::fs as f; f::write(…)`), or imports a function of `imports` from
/// `std::fs` under any name.
fn writes(text: &str, calls: &[&str], imports: &[&str]) -> bool {
    let named = |name: &str, path: &[String]| match path {
        [std, fs, f] if std == "std" && fs == "fs" && imports.contains(&f.as_str()) => true,
        [std, fs] if std == "std" && fs == "fs" && name == "*" => !imports.is_empty(),
        [std, fs, ..] if std == "std" && fs == "fs" => {
            let last = path.last().map(String::as_str).unwrap_or_default();
            calls.iter().filter_map(|c| c.strip_prefix(&format!("{last}::"))).any(|rest| text.contains(&format!("{name}::{rest}")))
        }
        _ => false,
    };
    calls.iter().any(|w| text.contains(w)) || bound(text).iter().any(|(name, path)| named(name, path))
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
    assert!(writes("use std::fs::rename as mv;\nfn f() { mv(a, b); }", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(writes("use std::fs::{self, write};\nfn f() { write(p, b); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::{File, copy as dup};", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("use std::fs::{self, File, OpenOptionsExt};\nuse std::fs::read;", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("use std::fs::{self, File};", &RENAME_WRITES, &RENAME_IMPORTS));
}

// FAIL-2, A3R-22: the check sees a write through an import in a `use std::{…}` list, through a
// name of its own for the module `std::fs`, and through a name of its own for `File` and
// `OpenOptions`.
#[test]
fn the_check_sees_the_writes_of_each_import() {
    assert!(writes("use std::{fs::write as w, io as _};\nfn f() { w(a, b\"x\"); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs as f;\nfn g() { f::write(a, b\"x\"); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::File as F;\nfn g() { F::create(a); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::OpenOptions as O;\nfn g() { O::new().write(true).open(a); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("fn g() { use std::fs::{self as f}; f::rename(a, b); }", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(!writes("use std::fs as f;\nfn g() { f::read(a); }", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("use std::fs::File as F;\nfn g() { F::open(a); }", &WRITES, &WRITE_IMPORTS));
}

// FAIL-2, A3R-30: a glob import of `std::fs` brings each function that writes, and a type alias
// of `File` or `OpenOptions` is a name of its own for it.
#[test]
fn the_check_sees_a_glob_import_and_a_type_alias() {
    assert!(writes("use std::fs::*;\nfn p(a: &Path) { let _ = write(a, b\"x\"); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("use std::fs::*;\nfn p(a: &Path, b: &Path) { let _ = rename(a, b); }", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(writes("type F = std::fs::File;\nfn p(a: &Path) { let _ = F::create(a); }", &WRITES, &WRITE_IMPORTS));
    assert!(writes("type O = std::fs::OpenOptions;\nfn p(a: &Path) { let _ = O::new().write(true).open(a); }", &WRITES, &WRITE_IMPORTS));
    assert!(!writes("type F = std::fs::File;\nfn p(a: &Path) { let _ = F::open(a); }", &WRITES, &WRITE_IMPORTS));
}
