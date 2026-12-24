//! ADR 0049 (Version and build values): the version of the root package is the one version of
//! zendo. A crate of `crates/` has the version `0.0.0` and `publish = false`, and reads neither
//! `CARGO_PKG_VERSION`, which would be `0.0.0` there, nor a build value of `build.rs`: the root
//! reads them and passes them down. The check reads the tokens of each file, so a name in a string
//! or in a comment is no read.

use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{TokenStream, TokenTree};

/// TEMPORARY until step C5 of the plan of real boundaries (#177): the folders of `src` that
/// become the crates `zendo-base` and `zendo-core` (ADR 0049), checked as a crate of `crates/` is.
/// The runtime still reads the version in `src` until C5 moves it with its crate.
const FUTURE_MEMBERS: [&str; 4] = ["src/core", "src/keys", "src/responsiveness", "src/text"];

/// The values that only the root reads: the version of its package and the build values.
const ROOT_ONLY: [&str; 6] = [
    "CARGO_PKG_VERSION",
    "ZENDO_COMMIT",
    "ZENDO_DIRTY",
    "ZENDO_SRC",
    "ZENDO_DEV_BUILD",
    "ZENDO_RELEASE",
];

/// Each read of a value of `ROOT_ONLY` in the source `text`, as `env!("<name>")` or
/// `option_env!("<name>")`, also inside another macro and with a path such as `std::env!`.
fn reads(text: &str) -> Vec<String> {
    let tokens = TokenStream::from_str(text).unwrap_or_default();
    let mut found = Vec::new();
    reads_in(tokens, &mut found);
    found
}

/// Push to `found` each read of a value of `ROOT_ONLY` in `tokens` and in its groups.
fn reads_in(tokens: TokenStream, found: &mut Vec<String>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, token) in tokens.iter().enumerate() {
        let TokenTree::Group(group) = token else {
            continue;
        };
        let called = match &tokens[..at] {
            [.., TokenTree::Ident(name), TokenTree::Punct(bang)] if bang.as_char() == '!' => {
                Some(name.to_string())
            }
            _ => None,
        };
        let name = group.stream().into_iter().find_map(|inner| match inner {
            TokenTree::Literal(literal) => syn::parse_str::<syn::LitStr>(&literal.to_string())
                .ok()
                .map(|literal| literal.value()),
            _ => None,
        });
        if let (Some(called @ ("env" | "option_env")), Some(name)) = (called.as_deref(), name)
            && ROOT_ONLY.contains(&name.as_str())
        {
            found.push(format!("{called}!(\"{name}\")"));
        }
        reads_in(group.stream(), found);
    }
}

/// The Rust files below the folder `dir`, by their paths from the root.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in fs::read_dir(zendo_checks::at(&d)).unwrap().flatten() {
            let path = d.join(entry.file_name());
            if zendo_checks::at(&path).is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The crates of `crates/`, by their paths from the root.
fn members() -> Vec<PathBuf> {
    zendo_checks::crates()
        .into_iter()
        .filter(|krate| !krate.as_os_str().is_empty())
        .collect()
}

// ADR 0049 (Version and build values), CORE-6: no file of a crate of `crates/`, nor of the
// folders of `src` that become base and core, reads the version of its package or a build value.
#[test]
fn no_crate_of_crates_reads_the_version_or_a_build_value() {
    let future = FUTURE_MEMBERS.map(PathBuf::from);
    let found: Vec<String> = members()
        .iter()
        .chain(&future)
        .flat_map(|krate| rust_files(krate))
        .flat_map(|file| {
            let text = fs::read_to_string(zendo_checks::at(&file)).unwrap();
            reads(&text)
                .into_iter()
                .map(move |read| format!("{}: {read}", file.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a crate of crates/, or a folder of src that becomes base or core, reads the version or a build value; the root reads them and passes them down (ADR 0049):\n{found:#?}"
    );
}

// ADR 0049 (Version and build values): planted reads in each form are found; another variable, a
// string and a comment are not.
#[test]
fn a_read_of_the_version_in_a_crate_is_found() {
    let text = r#"
        const V: &str = env!("CARGO_PKG_VERSION");
        fn f() -> String {
            let line = concat!("zendo ", env!("CARGO_PKG_VERSION"));
            let commit = option_env!("ZENDO_COMMIT");
            let release = std::env!("ZENDO_RELEASE");
            let dir = env!("CARGO_MANIFEST_DIR");
            let text = "env!(\"ZENDO_DIRTY\")";
            // option_env!("ZENDO_SRC")
            format!("{line}{commit:?}{release}{dir}{text}")
        }
    "#;
    assert_eq!(
        reads(text),
        [
            "env!(\"CARGO_PKG_VERSION\")",
            "env!(\"CARGO_PKG_VERSION\")",
            "option_env!(\"ZENDO_COMMIT\")",
            "env!(\"ZENDO_RELEASE\")",
        ]
    );
}

// ADR 0049 (Version and build values): each crate of `crates/` has the version 0.0.0 and
// `publish = false`; only the root package has the version of zendo.
#[test]
fn each_crate_of_crates_has_no_version_of_its_own() {
    let found: Vec<String> = members()
        .iter()
        .filter_map(|krate| {
            let manifest = krate.join("Cargo.toml");
            let text = fs::read_to_string(zendo_checks::at(&manifest)).unwrap();
            let table: toml::Table = toml::from_str(&text).unwrap();
            let package = &table["package"];
            let version = package.get("version").and_then(toml::Value::as_str);
            let publish = package.get("publish").and_then(toml::Value::as_bool);
            (version != Some("0.0.0") || publish != Some(false)).then(|| {
                format!(
                    "{}: version {version:?}, publish {publish:?}",
                    manifest.display()
                )
            })
        })
        .collect();
    assert!(
        found.is_empty(),
        "a crate of crates/ shall have the version 0.0.0 and publish = false (ADR 0049):\n{found:#?}"
    );
}
