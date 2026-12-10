//! The scripts of a development build at the root: `install-dev.sh` builds this checkout and
//! installs it as `zendo-dev`, and `run-dev.sh` starts that build with the usual config and data.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A folder of this test only, emptied first: an interrupted run leaves nothing behind for the next.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("zendo-dev-scripts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_dev_scripts_are_posix_sh() {
    for script in ["install-dev.sh", "run-dev.sh"] {
        let path = root().join(script);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("#!/bin/sh\n"), "{script} is a POSIX sh script");
        let check = Command::new("sh").arg("-n").arg(&path).status().unwrap();
        assert!(check.success(), "{script} parses with sh -n");
    }
}

#[test]
fn run_dev_starts_the_dev_build_with_its_arguments_and_no_upgrade_offer() {
    let dir = folder("run");
    let fake = dir.join("zendo-dev");
    let out = dir.join("out");
    std::fs::write(&fake, format!("#!/bin/sh\necho \"$ZENDO_NO_UPDATE_CHECK|$*\" > {}\n", out.display())).unwrap();
    std::process::Command::new("chmod").arg("755").arg(&fake).status().unwrap();
    let status = Command::new("sh")
        .arg(root().join("run-dev.sh"))
        .args(["doctor", "--x"])
        .env("ZENDO_DEV_BIN", &fake)
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "1|doctor --x\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_dev_without_a_dev_build_says_to_install_it() {
    let dir = folder("missing");
    let out = Command::new("sh")
        .arg(root().join("run-dev.sh"))
        .env("ZENDO_DEV_BIN", dir.join("none"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("install-dev.sh"));
    let _ = std::fs::remove_dir_all(&dir);
}
