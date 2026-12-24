//! ADR 0049 (The standard library): clippy reads only the nearest `clippy.toml`, the one in the
//! folder of the crate or else the first one above it. So the `clippy.toml` of a crate of
//! `crates/` repeats each key of the root `clippy.toml` with its value, and may add keys of its own,
//! such as the lists of the methods that the crate shall not call.

use std::fs;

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

/// The methods that base and the core shall not call, also in their tests (ADR 0049, The standard
/// library): a sample of each kind of IO, the files, a process, a thread, the clock, the
/// environment and the network.
const IO_BANS: [&str; 21] = [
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
];

/// The methods of the terminal that the core shall not call, also in its tests: the core takes
/// crossterm through ratatui. Base has no crate of the terminal at all (ADR 0049, step K1), so its
/// file names none.
const TERMINAL_BANS: [&str; 5] = [
    "crossterm::terminal::enable_raw_mode",
    "crossterm::terminal::size",
    "crossterm::event::read",
    "crossterm::event::poll",
    "ratatui::init",
];

/// The types of the terminal that the core shall not name, also in its tests (step K1): the event
/// stream of crossterm reads the terminal, should a crate turn on its feature `event-stream`.
const TERMINAL_TYPE_BANS: [&str; 2] = ["crossterm::event::EventStream", "ratatui::Terminal"];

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

// ADR 0049 (The standard library): the clippy files of base and of the core forbid each kind of
// IO, so that clippy fails a call of base, of the core or of their tests that does IO; the file of
// the core forbids the methods and the types of the terminal too, which only the core can reach
// (step K1).
#[test]
fn the_clippy_files_of_base_and_the_core_forbid_the_io() {
    let terminal = [IO_BANS.as_slice(), TERMINAL_BANS.as_slice()].concat();
    let (base, core) = (
        "crates/zendo-base/clippy.toml",
        "crates/zendo-core/clippy.toml",
    );
    let missing: Vec<String> = [
        (base, "disallowed-methods", IO_BANS.as_slice()),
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
    assert!(
        missing.is_empty(),
        "a clippy file of base or of the core does not forbid these methods (ADR 0049): {missing:?}"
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
