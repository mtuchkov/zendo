//! ADR 0049 (The standard library): clippy reads only the nearest `clippy.toml`, the one in the
//! folder of the crate or else the first one above it. So the `clippy.toml` of a crate of
//! `crates/` repeats each key of the root `clippy.toml` with its value, and may add keys of its own,
//! such as the lists of the methods that the crate shall not call.

use std::fs;

#[path = "clippy_files/code_only.rs"]
mod code_only;
#[path = "clippy_files/doc_macros.rs"]
mod doc_macros;
#[path = "clippy_files/doc_tests.rs"]
mod doc_tests;
#[path = "clippy_files/hashes.rs"]
mod hashes;
#[path = "clippy_files/macro_tokens.rs"]
mod macro_tokens;
#[path = "clippy_files/outside_src.rs"]
mod outside_src;
#[path = "clippy_files/rule_statements.rs"]
mod rule_statements;

/// The keys of the root `clippy.toml` that the file `crate_file` of a crate does not repeat with
/// the same value, each as `<key>: <what is wrong>`.
fn not_repeated(root: &str, crate_file: &str) -> Vec<String> {
    let root: toml::Table = toml::from_str(root).expect("the root clippy.toml is TOML");
    let own: toml::Table = match toml::from_str(crate_file) {
        Ok(own) => own,
        Err(error) => return vec![format!("not TOML: {error}")],
    };
    let mut found: Vec<String> = root
        .iter()
        .filter_map(|(key, value)| match own.get(key) {
            None => Some(format!("{key}: missing, the root has {value}")),
            Some(other) if other != value => Some(format!("{key}: {other}, the root has {value}")),
            Some(_) => None,
        })
        .collect();
    found.sort();
    found
}

// ADR 0049 (The standard library): each `clippy.toml` of a crate of `crates/` repeats the keys of
// the root file; the tea demo, base and the core have their own files.
#[test]
fn the_clippy_file_of_a_crate_repeats_the_root_keys() {
    let root = fs::read_to_string(zendo_checks::at("clippy.toml")).unwrap();
    let files: Vec<_> = zendo_checks::crates()
        .into_iter()
        .filter(|krate| !krate.as_os_str().is_empty())
        .map(|krate| krate.join("clippy.toml"))
        .filter(|file| zendo_checks::at(file).is_file())
        .collect();
    assert!(
        [
            "crates/zendo-tea-demo",
            "crates/zendo-base",
            "crates/zendo-core"
        ]
        .iter()
        .all(|krate| files.iter().any(|file| file.starts_with(krate))),
        "the tea demo, base and the core have their own clippy.toml (ADR 0049, steps C2b, C3 and C5): {files:?}"
    );
    let found: Vec<String> = files
        .iter()
        .flat_map(|file| {
            let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
            not_repeated(&root, &text)
                .into_iter()
                .map(move |what| format!("{}: {what}", file.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a clippy.toml of a crate does not repeat the root keys; clippy reads only the nearest file (ADR 0049):\n{found:#?}"
    );
}

// ADR 0049 (The standard library): a planted file of a crate with a missing key, another value or
// no TOML is found; a file with each root key and keys of its own is not.
#[test]
fn a_root_key_that_a_crate_file_drops_is_found() {
    let root = "too-many-lines-threshold = 70\nabsolute-paths-max-segments = 2\n";
    let own = "too-many-lines-threshold = 70\nabsolute-paths-max-segments = 2\n\
               disallowed-methods = [\"std::fs::read\"]\n";
    assert_eq!(not_repeated(root, own), Vec::<String>::new());
    assert_eq!(
        not_repeated(root, "too-many-lines-threshold = 80\n"),
        [
            "absolute-paths-max-segments: missing, the root has 2",
            "too-many-lines-threshold: 80, the root has 70",
        ]
    );
    assert_eq!(not_repeated(root, "= 1").len(), 1);
}

/// The methods that base and the core shall not call, also in their tests (CORE-1, ADR 0049, The
/// standard library): a sample of each kind of IO, the files, a process, a thread, the clock, the
/// environment and the network; each method whose call only the source check of CORE-1 found
/// before step C6; the links, the owners, the sockets of unix, the lookup of a name and the
/// parent process, which it did not find; and the channels between threads, which no check of the
/// source finds outside `core/` (S6).
const IO_BANS: [&str; 53] = [
    "std::fs::read",
    "std::fs::write",
    "std::fs::File::open",
    "std::path::Path::exists",
    "std::process::Command::new",
    "std::thread::spawn",
    "std::time::Instant::now",
    "std::time::SystemTime::now",
    "chrono::Local::now",
    "std::env::var",
    "std::net::TcpStream::connect",
    "std::io::stdout",
    "std::env::temp_dir",
    "std::env::args",
    "std::env::set_var",
    "std::fs::remove_dir_all",
    "std::fs::create_dir",
    "std::fs::canonicalize",
    "std::thread::scope",
    "std::thread::Builder::spawn",
    "std::process::exit",
    "std::fs::DirBuilder::create",
    "std::process::id",
    "std::thread::current",
    "std::thread::yield_now",
    "std::thread::park",
    "std::thread::park_timeout",
    "std::thread::available_parallelism",
    "std::env::vars_os",
    "std::sync::mpsc::Receiver::try_recv",
    "std::time::SystemTime::elapsed",
    "std::os::unix::fs::symlink",
    "std::os::unix::fs::chown",
    "std::os::unix::fs::fchown",
    "std::os::unix::fs::lchown",
    "std::os::unix::fs::chroot",
    "std::path::Path::symlink_metadata",
    "std::path::Path::try_exists",
    "std::path::Path::read_link",
    "std::path::Path::is_symlink",
    "std::path::absolute",
    "std::os::unix::net::UnixStream::connect",
    "std::os::unix::net::UnixListener::bind",
    "std::os::unix::net::UnixDatagram::bind",
    "std::os::unix::net::UnixStream::pair",
    "std::os::unix::net::UnixDatagram::unbound",
    "std::os::unix::net::UnixDatagram::pair",
    "std::net::ToSocketAddrs::to_socket_addrs",
    "std::os::unix::process::parent_id",
    "std::sync::mpsc::channel",
    "std::sync::mpsc::sync_channel",
    "std::sync::mpsc::Receiver::recv",
    "std::sync::mpsc::Receiver::recv_timeout",
];

/// The methods of the terminal that the core shall not call, also in its tests, and those by which
/// crossterm reads the environment: the tests of the core take crossterm through the ratatui of
/// test-support, and a feature could bring it back. Base has no crate of the terminal at all (ADR
/// 0049, step K1), so its file names none.
const TERMINAL_BANS: [&str; 10] = [
    "crossterm::terminal::enable_raw_mode",
    "crossterm::terminal::size",
    "crossterm::event::read",
    "crossterm::event::poll",
    "ratatui::init",
    "crossterm::terminal::supports_keyboard_enhancement",
    "crossterm::tty::IsTty::is_tty",
    "crossterm::style::available_color_count",
    "crossterm::style::Colored::ansi_color_disabled",
    "crossterm::style::Colored::ansi_color_disabled_memoized",
];

/// The methods of syntect that read or write the disk, which base shall not call, also in its
/// tests: the runtime reads the files of the syntaxes and writes the disk, and base builds the
/// syntaxes from their text (S6).
const SYNTECT_BANS: [&str; 9] = [
    "syntect::parsing::SyntaxSet::load_from_folder",
    "syntect::parsing::SyntaxSetBuilder::add_from_folder",
    "syntect::dumps::from_dump_file",
    "syntect::dumps::from_uncompressed_dump_file",
    "syntect::parsing::SyntaxSet::find_syntax_for_file",
    "syntect::highlighting::ThemeSet::discover_theme_paths",
    "syntect::easy::HighlightFile::new",
    "syntect::dumps::dump_to_file",
    "syntect::dumps::dump_to_uncompressed_file",
];

/// The types of the terminal that the core shall not name, also in its tests (step K1): the event
/// stream of crossterm reads the terminal, should a crate turn on its feature `event-stream`.
const TERMINAL_TYPE_BANS: [&str; 2] = ["crossterm::event::EventStream", "ratatui::Terminal"];

/// The lints that the `lib.rs` of base and of the core forbid (CORE-1, ADR 0049): the bans of the
/// clippy file, and the macros of the standard streams, `print!`, `println!`, `eprint!`,
/// `eprintln!` and `dbg!`. No `allow` or `expect` turns a forbidden lint off (E0453), so no
/// attribute in either crate silences a ban.
const FORBIDDEN_LINTS: [&str; 5] = [
    "clippy::disallowed_methods",
    "clippy::disallowed_types",
    "clippy::print_stdout",
    "clippy::print_stderr",
    "clippy::dbg_macro",
];

/// The lints of `lints` that no `#![forbid(...)]` of the crate root `text` names in its list: a
/// forbid at the start of a line before the first item, which may span lines; the comments and
/// strings of the text do not count.
fn not_forbidden(text: &str, lints: &[&str]) -> Vec<String> {
    let text = code_only::code_only(text);
    let header: usize = text
        .split_inclusive('\n')
        .take_while(|line| !starts_an_item(line))
        .map(str::len)
        .sum();
    let header = &text[..header];
    let named: Vec<&str> = header
        .match_indices("#![forbid(")
        .filter(|(at, _)| *at == 0 || header[..*at].ends_with('\n'))
        .filter_map(|(at, mark)| header[at + mark.len()..].split_once(")]"))
        .flat_map(|(list, _)| list.split(','))
        .map(str::trim)
        .collect();
    lints
        .iter()
        .filter(|lint| !named.contains(lint))
        .map(|lint| lint.to_string())
        .collect()
}

/// Whether `line` of a crate root starts an item: it is no blank line, no comment, no inner
/// attribute and no line inside or at the end of one.
fn starts_an_item(line: &str) -> bool {
    let code = line.trim();
    !(code.is_empty()
        || code.starts_with("//")
        || line.starts_with("#![")
        || line.starts_with(char::is_whitespace)
        || code == ")]")
}

/// The paths of `bans` that the list `key` (`disallowed-methods` or `disallowed-types`) of the
/// clippy file `text` does not name.
fn not_banned(text: &str, key: &str, bans: &[&str]) -> Vec<String> {
    let table: toml::Table = toml::from_str(text).unwrap_or_default();
    let banned: Vec<&str> = table
        .get(key)
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|ban| {
            ban.get("path")
                .and_then(toml::Value::as_str)
                .or(ban.as_str())
        })
        .collect();
    bans.iter()
        .filter(|ban| !banned.contains(ban))
        .map(|ban| ban.to_string())
        .collect()
}

// CORE-1, ADR 0049 (The standard library): the clippy files of base and of the core forbid each
// kind of IO, and their `lib.rs` forbid those lints and the macros of the standard streams, so
// that clippy fails a call of base, of the core or of their tests that does IO, and no `allow`
// turns it off; the file of the core forbids the methods and the types of the terminal too, which
// only the core can reach (step K1), and the file of base the reads and writes of the disk by
// syntect. Neither crate depends on tokio or on the runtime (`workspace`), so the build fails each
// path to them.
#[test]
fn the_core_uses_no_io() {
    let terminal = [IO_BANS.as_slice(), TERMINAL_BANS.as_slice()].concat();
    let (base, core) = (
        "crates/zendo-base/clippy.toml",
        "crates/zendo-core/clippy.toml",
    );
    let mut missing: Vec<String> = [
        (base, "disallowed-methods", IO_BANS.as_slice()),
        (base, "disallowed-methods", SYNTECT_BANS.as_slice()),
        (core, "disallowed-methods", terminal.as_slice()),
        (core, "disallowed-types", TERMINAL_TYPE_BANS.as_slice()),
    ]
    .into_iter()
    .flat_map(|(file, key, bans)| {
        let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
        not_banned(&text, key, bans)
            .into_iter()
            .map(move |ban| format!("{file}: {ban}"))
    })
    .collect();
    missing.extend(
        [
            "crates/zendo-base/src/lib.rs",
            "crates/zendo-core/src/lib.rs",
        ]
        .iter()
        .flat_map(|file| {
            let text = fs::read_to_string(zendo_checks::at(file)).unwrap();
            not_forbidden(&text, &FORBIDDEN_LINTS)
                .into_iter()
                .map(move |lint| format!("{file}: forbid {lint}"))
        }),
    );
    assert!(
        missing.is_empty(),
        "base or the core does not forbid these methods or lints (CORE-1, ADR 0049): {missing:?}"
    );
}

// ADR 0049: a ban that a clippy file drops is found, in either form of an entry and in the list of
// its key only; a file that is no TOML bans nothing.
#[test]
fn a_ban_that_the_clippy_file_of_base_drops_is_found() {
    let text = "disallowed-methods = [\"std::fs::read\", { path = \"std::env::var\" }]\n\
                disallowed-types = [{ path = \"a::Stream\", allow-invalid = true }]\n";
    let methods = "disallowed-methods";
    assert_eq!(
        not_banned(
            text,
            methods,
            &["std::fs::read", "std::env::var", "std::thread::spawn"]
        ),
        ["std::thread::spawn"]
    );
    assert_eq!(not_banned(text, methods, &["a::Stream"]), ["a::Stream"]);
    assert_eq!(
        not_banned(text, "disallowed-types", &["a::Stream"]),
        Vec::<String>::new()
    );
    assert_eq!(
        not_banned("= 1", methods, &["std::fs::read"]),
        ["std::fs::read"]
    );
}

// CORE-1, ADR 0049: a lint that the forbid of a `lib.rs` drops is found; a `deny` or a comment
// forbids nothing; a forbid over lines counts.
#[test]
fn a_lint_that_the_lib_of_base_does_not_forbid_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let wrapped = "//! base\n#![forbid(\n    clippy::print_stdout,\n    clippy::dbg_macro\n)]\n";
    assert_eq!(not_forbidden(wrapped, &lints), Vec::<String>::new());
    assert_eq!(
        not_forbidden("#![forbid(clippy::print_stdout)]\n", &lints),
        ["clippy::dbg_macro"]
    );
    assert_eq!(
        not_forbidden(
            "#![deny(clippy::print_stdout, clippy::dbg_macro)]\n",
            &lints
        ),
        lints
    );
    assert_eq!(
        not_forbidden(
            "// #![forbid(clippy::print_stdout, clippy::dbg_macro)]\n",
            &lints
        ),
        lints
    );
}

// CORE-1, ADR 0049: only the lints in the list of a forbid of the crate root count: a forbid of
// other lints, with a lint of the list in the next line, forbids none of them; a forbid after the
// first item, in a module or in a raw string, forbids less than the crate.
#[test]
fn a_forbid_of_other_lints_or_after_an_item_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let other = "#![forbid(unsafe_code)]\n#![deny(clippy::print_stdout, clippy::dbg_macro)]\n";
    assert_eq!(not_forbidden(other, &lints), lints);
    let partly = "#![forbid(unsafe_code, clippy::dbg_macro)]\n";
    assert_eq!(not_forbidden(partly, &lints), ["clippy::print_stdout"]);
    let in_module = "pub mod core {\n#![forbid(clippy::print_stdout, clippy::dbg_macro)]\n}\n";
    assert_eq!(not_forbidden(in_module, &lints), lints);
    let in_string =
        "const S: &str = r#\"\n#![forbid(clippy::print_stdout, clippy::dbg_macro)]\n\"#;\n";
    assert_eq!(not_forbidden(in_string, &lints), lints);
}

// CORE-1, ADR 0049: a lint after a comma in a block comment of the list of a forbid is no lint of
// the forbid.
#[test]
fn a_lint_in_a_block_comment_of_the_forbid_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let text = "#![forbid(clippy::print_stdout /*,clippy::dbg_macro,*/)]\n";
    assert_eq!(not_forbidden(text, &lints), ["clippy::dbg_macro"]);
}

// CORE-1, ADR 0049: a lint after a comma in a line comment of the list of a forbid is no lint of
// the forbid.
#[test]
fn a_lint_in_a_line_comment_of_the_forbid_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let text = "#![forbid(\n    clippy::print_stdout, // was:,clippy::dbg_macro\n)]\n";
    assert_eq!(not_forbidden(text, &lints), ["clippy::dbg_macro"]);
}

// CORE-1, ADR 0049: a forbid line in the text of a doc attribute over lines is no forbid; a forbid
// after the attribute is.
#[test]
fn a_forbid_in_the_text_of_a_doc_attribute_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let text = "#![doc = \"\n#![forbid(clippy::print_stdout, clippy::dbg_macro)]\n\"]\n\
                #![forbid(clippy::print_stdout)]\n";
    assert_eq!(not_forbidden(text, &lints), ["clippy::dbg_macro"]);
}

// CORE-1, ADR 0049: a forbid line in a raw string of a doc attribute over lines is no forbid.
#[test]
fn a_forbid_in_a_raw_string_of_a_doc_attribute_is_found() {
    let lints = ["clippy::print_stdout", "clippy::dbg_macro"];
    let text = "#![doc = r#\"\n#![forbid(clippy::print_stdout, clippy::dbg_macro)]\n\"#]\n";
    assert_eq!(not_forbidden(text, &lints), lints);
}
