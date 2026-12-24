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
// the root file; the tea demo has its own file.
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
        files
            .iter()
            .any(|file| file.starts_with("crates/zendo-tea-demo")),
        "the tea demo has its own clippy.toml (ADR 0049, step C2b): {files:?}"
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
