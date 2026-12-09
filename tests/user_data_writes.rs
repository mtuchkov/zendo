//! FAIL-2: zendo writes user data only through `zendo::atomic`, so a write is complete or does not
//! happen. The writer of the documents is the writer of the runtime (`runtime/writer.rs`, one
//! queue for each path), which writes in place with a backup through `atomic::lock` and
//! `Locked::write` (ADR 0029, WRITE-8); the config, the keymap, doctor, setup and the fonts write
//! the same way through `atomic::update` and `atomic::in_place`, under the locks of the runtime
//! (WRITE-17). A file of `src` may write a file in another way only when it is in `OWN`: it writes
//! a file of zendo itself, not user data. The write by a temporary file and a rename (`atomic::write`) puts a new file in
//! place of the old one, so it is only for the files of `RENAMES` (ADR 0029, WRITE-5).

use std::path::{Path, PathBuf};

/// The files of `src` that write files of zendo itself, with what they write, and the files that
/// name a crate of system calls (`SYSTEM_CRATES`), with what they do with it.
const OWN: [(&str, &str); 30] = [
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
    ("src/board/mod.rs", "rustix: a test whether the process of a session lives; no file is written"),
    ("src/procs/macos.rs", "libc: the lists of the processes on macOS; no file is written"),
    ("src/procs/mod.rs", "rustix: the process group and its signals; no file is written"),
    ("src/session/pty_io.rs", "rustix: the poll of the terminal of a session and the writes to it, a pty; no file is written"),
    ("src/session/stops.rs", "rustix: the signals to the processes of a session; no file is written"),
    ("src/session/teller.rs", "rustix: the foreground group of the terminal of a session; no file is written"),
    ("src/setup/config/change.rs", "rustix: the check of the access of the user to a folder (A3R-14); no file is written"),
];

/// The calls that write a file: also `std::fs::…`, and `OpenOptions::new()` and `File::options()`
/// with their options on the next lines. A call of a crate of system calls is a possible write by
/// the closed rule of `SYSTEM_CRATES`.
const WRITES: [&str; 6] = ["fs::write(", "File::create(", "File::create_new(", "OpenOptions::new(", "File::options(", "fs::copy("];

/// The crates of system calls. A file of `src` that names one of them, by a path, an import, a glob
/// or in a macro, can open, make or rename a file in a form that no list of calls holds for good;
/// it is a possible write, and goes into `OWN` with its reason (A3R-70).
const SYSTEM_CRATES: [&str; 2] = ["libc", "rustix"];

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

/// What the code of a file says, read with `syn` (A3R-22, A3R-30, A3R-41): the names that its
/// `use` items and type aliases bind, with the paths that they name (`use std::{fs::write as w}`
/// binds `w` to `std::fs::write`); the path of each expression, a qualified type first
/// (`<std::fs::File>::create`); and the tokens of each macro, with no spaces.
#[derive(Default)]
struct Code {
    bound: Vec<(String, Vec<String>)>,
    paths: Vec<Vec<String>>,
    macros: Vec<String>,
}

fn names(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

impl Code {
    fn of(text: &str) -> Code {
        let mut code = Code::default();
        if let Ok(file) = syn::parse_file(text) {
            syn::visit::Visit::visit_file(&mut code, &file);
        }
        code
    }

    fn tree(&mut self, prefix: &[String], tree: &syn::UseTree) {
        let at = |name: &syn::Ident| prefix.iter().cloned().chain([name.to_string()]).collect::<Vec<_>>();
        let path = |name: &syn::Ident| if name == "self" { prefix.to_vec() } else { at(name) };
        match tree {
            syn::UseTree::Path(p) => self.tree(&at(&p.ident), &p.tree),
            syn::UseTree::Name(n) => self.bound.push((path(&n.ident).last().cloned().unwrap_or_default(), path(&n.ident))),
            syn::UseTree::Rename(r) => self.bound.push((r.rename.to_string(), path(&r.ident))),
            // Each name of `std::fs`, under its own name (A3R-30).
            syn::UseTree::Glob(_) => self.bound.push(("*".into(), prefix.to_vec())),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
        }
    }

    /// The paths that `path` can name: with any of its names replaced by a path that a `use` or a
    /// type alias binds it to, again for each path that comes, up to a bound (A3R-53: `m::G` for a
    /// `G` that the module `m` binds).
    fn resolve(&self, path: &[String]) -> Vec<Vec<String>> {
        let mut all = vec![path.to_vec()];
        let mut next = 0;
        while next < all.len() && all.len() < 64 {
            let p = all[next].clone();
            next += 1;
            for (i, (_, to)) in p.iter().enumerate().flat_map(|(i, seg)| self.bound.iter().filter(move |(n, _)| n == seg).map(move |b| (i, b))) {
                let q: Vec<String> = to.iter().chain(&p[i + 1..]).cloned().collect();
                if !all.contains(&q) {
                    all.push(q);
                }
            }
        }
        all
    }

    /// The tokens of a macro with each name that the code binds spelled as its path, where the name
    /// starts a path (A3R-53: `f::write` for `use std::fs as f`).
    fn spelled(&self, tokens: &str) -> String {
        let ident = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
        self.bound.iter().filter(|(name, _)| name != "*").fold(tokens.to_string(), |text, (name, to)| {
            let path = to.join("::");
            let mut out = String::new();
            let mut i = 0;
            while let Some(c) = text[i..].chars().next() {
                if text[i..].strip_prefix(name.as_str()).is_some_and(|rest| rest.starts_with("::")) && !text[..i].ends_with(ident) {
                    out.push_str(&path);
                    i += name.len();
                } else {
                    out.push(c);
                    i += c.len_utf8();
                }
            }
            out
        })
    }
}

impl<'a> syn::visit::Visit<'a> for Code {
    fn visit_item_use(&mut self, item: &'a syn::ItemUse) {
        self.tree(&[], &item.tree);
    }

    // `type F = std::fs::File;` names the type `F` too (A3R-30).
    fn visit_item_type(&mut self, item: &'a syn::ItemType) {
        if let syn::Type::Path(ty) = &*item.ty {
            self.bound.push((item.ident.to_string(), names(&ty.path)));
        }
        syn::visit::visit_item_type(self, item);
    }

    fn visit_expr_path(&mut self, expr: &'a syn::ExprPath) {
        let own = names(&expr.path);
        let path = match &expr.qself {
            Some(q) => match &*q.ty {
                syn::Type::Path(ty) => names(&ty.path).into_iter().chain(own.into_iter().skip(q.position)).collect(),
                _ => own,
            },
            None => own,
        };
        self.paths.push(path);
        syn::visit::visit_expr_path(self, expr);
    }

    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        self.macros.push(mac.tokens.to_string().split_whitespace().collect());
        syn::visit::visit_macro(self, mac);
    }
}

/// `text` calls a write of `calls`: by its text, in the tokens of a macro, or by a path of the
/// code through the names of its imports and type aliases (`use std::fs as f; f::write(…)`,
/// `type F = File; F::create(…)`, `let w = std::fs::write`). An import of a function of `imports`
/// from `std::fs`, under any name or by a glob, counts as a write too.
fn writes(text: &str, calls: &[&str], imports: &[&str]) -> bool {
    let code = Code::of(text);
    let targets: Vec<Vec<&str>> = calls.iter().map(|c| c.trim_end_matches('(').split("::").collect()).collect();
    let ends = |p: &[String]| targets.iter().any(|t| p.len() >= t.len() && p[p.len() - t.len()..].iter().zip(t).all(|(a, b)| a == b));
    let imported = |name: &str, path: &[String]| match path {
        [std, fs, f] if std == "std" && fs == "fs" => imports.contains(&f.as_str()),
        [std, fs] if std == "std" && fs == "fs" => name == "*" && !imports.is_empty(),
        _ => false,
    };
    calls.iter().any(|w| text.contains(w))
        || code.macros.iter().map(|m| code.spelled(m)).any(|m| calls.iter().any(|c| m.contains(c)))
        || code.paths.iter().any(|p| code.resolve(p).iter().any(|r| ends(r)))
        || code.bound.iter().any(|(name, path)| imported(name, path))
}

/// `text` names a crate of `SYSTEM_CRATES` anywhere in its code, also in the body of a macro; not
/// in a comment or a string.
fn names_a_system_crate(text: &str) -> bool {
    fn any(tokens: proc_macro2::TokenStream) -> bool {
        tokens.into_iter().any(|t| match t {
            proc_macro2::TokenTree::Ident(name) => SYSTEM_CRATES.iter().any(|c| name == c),
            proc_macro2::TokenTree::Group(group) => any(group.stream()),
            _ => false,
        })
    }
    text.parse::<proc_macro2::TokenStream>().is_ok_and(any)
}

/// `text` may write a file in another way than through `zendo::atomic`: a write of `std::fs`, or
/// a crate of system calls (A3R-70).
fn may_write(text: &str) -> bool {
    writes(text, &WRITES, &WRITE_IMPORTS) || names_a_system_crate(text)
}

/// The files of `src`, by their path from the root of the crate, with their text.
fn source_texts() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    let mut out: Vec<(String, String)> = files.iter().map(|p| (p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(p).unwrap())).collect();
    out.sort();
    out
}

/// The files of `files` whose text `does`.
fn writers(files: &[(String, String)], does: &dyn Fn(&str) -> bool) -> Vec<String> {
    files.iter().filter(|(_, text)| does(text)).map(|(file, _)| file.clone()).collect()
}

/// The files of `files` that may write a file and are not in `OWN`.
fn unlisted(files: &[(String, String)]) -> Vec<String> {
    writers(files, &may_write).into_iter().filter(|f| !listed(&OWN, f)).collect()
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
    let files = source_texts();
    let (writers, direct) = (writers(&files, &may_write), unlisted(&files));
    assert!(direct.is_empty(), "these files write a file without zendo::atomic (FAIL-2); write a document through the writer of the runtime (Cmd::WriteNote, atomic::Locked::write), other user data through zendo::atomic, or add the file to OWN when it writes a file of zendo itself:\n{direct:#?}");
    let stale = stale(&OWN, &writers);
    assert!(stale.is_empty(), "these entries of OWN write no file any more; remove them:\n{stale:#?}");
}

// FAIL-2, WRITE-5, WRITE-8, ADR 0029: user data goes in place, with a backup, under the lock:
// the config, the keymap, doctor, setup and the fonts too. Only the files of `RENAMES` write by a
// temporary file and a rename.
#[test]
fn user_data_is_written_in_place() {
    let writers = writers(&source_texts(), &|text| writes(text, &RENAME_WRITES, &RENAME_IMPORTS));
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

// FAIL-2, A3R-41: the check reads the code, not only its text: a type alias over a name of an
// import, a function of `std::fs` kept in a variable or called with its types, a write in the
// body of a macro, and a call on a qualified type.
#[test]
fn the_check_sees_the_writes_through_the_code() {
    let forms = [
        "use std::fs::File;\ntype F = File;\nfn p(a: &Path) { let _ = F::create(a); }",
        "use std::fs;\ntype F = fs::File;\nfn p(a: &Path) { let _ = F::create(a); }",
        "fn p(a: &Path) { let w = std::fs::write; let _ = w(a, b\"x\"); }",
        "fn p(a: &Path) { let _ = std::fs::write::<_, _>(a, b\"x\"); }",
        "macro_rules! put { ($p:expr) => { std::fs::write ($p, b\"x\") }; }",
        "fn p(a: &Path) { let _ = <std::fs::File>::create(a); }",
    ];
    for form in forms {
        assert!(writes(form, &WRITES, &WRITE_IMPORTS), "{form}");
    }
    assert!(writes("fn p(a: &Path, b: &Path) { let mv = std::fs::rename; let _ = mv(a, b); }", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(!writes("fn p(a: &Path) { let r = std::fs::read; let _ = <std::fs::File>::open(a); }", &WRITES, &WRITE_IMPORTS));
}

// FAIL-2, A3R-53: the check sees a write through a name of an import in the body of a macro, a name
// that a module or another file binds, and an open of a file for a write by a system call.
#[test]
fn the_check_sees_the_writes_through_macros_modules_and_system_calls() {
    let writes_by = [
        "use std::fs as f;\nmacro_rules! put { ($p:expr) => { f::write($p, b\"x\") }; }",
        "use std::fs::File as F;\nmacro_rules! put { ($p:expr) => { F::create($p) }; }",
        "mod m { pub use std::fs::File as G; }\nfn p(a: &Path) { let _ = m::G::create(a); }",
        "use self::inner::F;\nmod inner { pub type F = std::fs::File; }\nfn p(a: &Path) { let _ = F::create(a); }",
    ];
    for form in writes_by {
        assert!(writes(form, &WRITES, &WRITE_IMPORTS), "{form}");
    }
    assert!(writes("use std::fs as f;\nmacro_rules! mv { ($a:expr, $b:expr) => { f::rename($a, $b) }; }", &RENAME_WRITES, &RENAME_IMPORTS));
    assert!(!writes("use std::fs as f;\nmacro_rules! get { ($p:expr) => { f::read($p) }; }", &WRITES, &WRITE_IMPORTS));
}

// FAIL-2, A3R-53, A3R-61, A3R-70, A3R-71: a file that names a crate of system calls, `libc` or
// `rustix`, may open, make or rename a file by a system call: by a path, an import, a glob, an
// alias, in the body of a macro. Each such file is a possible write, whatever its form, and goes
// into `OWN` with its reason; a file that names neither is judged by its writes of `std::fs`.
#[test]
fn a_file_that_names_a_crate_of_system_calls_may_write() {
    let forms = [
        "fn p(a: &Path) { let _ = rustix::fs::open(a, OFlags::WRONLY | OFlags::CREATE, Mode::RUSR); }",
        "fn p(a: &CStr) { unsafe { libc::open(a.as_ptr(), libc::O_WRONLY) }; }",
        "fn p(a: &Path) { let _ = rustix::fs::openat2(CWD, a, OFlags::WRONLY, Mode::RUSR, ResolveFlags::empty()); }",
        "fn p(a: &CStr) { unsafe { libc::creat(a.as_ptr(), 0o600) }; }",
        "fn p(a: &Path, b: &Path) { let _ = rustix::fs::renameat_with(CWD, a, CWD, b, RenameFlags::NOREPLACE); }",
        "fn p(a: &CStr, b: &CStr) { unsafe { libc::renameat2(libc::AT_FDCWD, a.as_ptr(), libc::AT_FDCWD, b.as_ptr(), 0) }; }",
        "use rustix::*;\nfn p(a: &Path) { let _ = fs::open(a, fs::OFlags::WRONLY, fs::Mode::RUSR); }",
        "use rustix::*;\nfn p(a: &Path, b: &Path) { let _ = fs::renameat(fs::CWD, a, fs::CWD, b); }",
        "use libc::*;\nfn p(a: &CStr, b: &CStr) { unsafe { rename(a.as_ptr(), b.as_ptr()) }; }",
        "use rustix::fs as rfs;\nuse rfs::open as o;\nmacro_rules! put { ($p:expr) => { o($p, OFlags::WRONLY, Mode::RUSR) }; }",
        "macro_rules! put { ($p:expr) => { ::rustix::fs::open($p, OFlags::WRONLY, Mode::RUSR) }; }",
    ];
    for form in forms {
        assert!(may_write(form), "{form}");
    }
    assert!(!may_write("use std::fs::{metadata, File};\n// rustix::fs::open is not called here\nfn p(a: &Path) { let _ = metadata(a); let _ = File::open(a); let _ = \"libc::open\"; }"));
}

// FAIL-2, A3R-70: a file of `OWN` may name a crate of system calls, with its reason, also for no
// write, such as a signal; the same file outside `OWN` is a possible write that the check names.
#[test]
fn a_file_that_names_a_crate_of_system_calls_needs_its_place_in_own() {
    let text = "use libc::*;\nfn stop(pid: i32) { unsafe { kill(pid, SIGTERM) }; }".to_string();
    assert!(unlisted(&[("src/procs/mod.rs".into(), text.clone())]).is_empty(), "a file of OWN");
    assert_eq!(unlisted(&[("src/procs/other.rs".into(), text)]), ["src/procs/other.rs"]);
}
