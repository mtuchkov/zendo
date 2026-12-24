use super::{Build, PathBuf, build, live};
use std::{env, fs};
use zendo_test_support::test_folder;

/// A folder of its own for a test; an earlier run of the test leaves nothing.
fn dir(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-exe-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// SESSIONS-21: after `cargo install` replaced the running binary, Linux names it
// "<path> (deleted)". The MCP config of a session must name the new file, else Claude Code
// cannot start the server `zendo`.
#[test]
fn a_replaced_binary_resolves_to_the_new_file() {
    let d = dir("replaced");
    let new = d.join("zendo");
    fs::write(&new, "").unwrap();
    assert_eq!(live(&d.join("zendo (deleted)")), new);
}

// SESSIONS-21: a path that exists stays as it is, even with the mark in its name.
#[test]
fn a_path_that_exists_stays() {
    let d = dir("exists");
    let odd = d.join("zendo (deleted)");
    fs::write(&odd, "").unwrap();
    assert_eq!(live(&odd), odd);
    assert_eq!(live(&d), d);
}

// CMD-34, CMD-35: build.rs passes `ZENDO_RELEASE` on; the build of the tests is no release build
// and no development build.
#[test]
fn build_rs_passes_the_release_mark_on() {
    assert_eq!(option_env!("ZENDO_RELEASE"), Some("0"));
    assert_eq!(build(), Build::Git);
}
