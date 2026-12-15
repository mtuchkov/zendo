//! The scripts of a development build at the root: `install-dev.sh` builds this checkout and
//! installs it as `zendo-dev`, and `run-dev.sh` starts that build with the usual config and data.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, process};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A folder of this test only, emptied first: an interrupted run leaves nothing behind for the next.
fn folder(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("zendo-dev-scripts-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_dev_scripts_are_posix_sh() {
    for script in ["install-dev.sh", "run-dev.sh"] {
        let path = root().join(script);
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.starts_with("#!/bin/sh\n"),
            "{script} is a POSIX sh script"
        );
        let check = Command::new("sh").arg("-n").arg(&path).status().unwrap();
        assert!(check.success(), "{script} parses with sh -n");
    }
}

#[test]
fn run_dev_starts_the_dev_build_with_its_arguments_and_no_upgrade_offer() {
    let dir = folder("run");
    let fake = dir.join("zendo-dev");
    let out = dir.join("out");
    fs::write(
        &fake,
        format!(
            "#!/bin/sh\necho \"$ZENDO_NO_UPDATE_CHECK|$*\" > {}\n",
            out.display()
        ),
    )
    .unwrap();
    Command::new("chmod")
        .arg("755")
        .arg(&fake)
        .status()
        .unwrap();
    let status = Command::new("sh")
        .arg(root().join("run-dev.sh"))
        .args(["doctor", "--x"])
        .env("ZENDO_DEV_BIN", &fake)
        .env_remove("ZENDO_NO_UPDATE_CHECK")
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(fs::read_to_string(&out).unwrap(), "1|doctor --x\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_dev_without_a_dev_build_says_to_install_it() {
    let dir = folder("missing");
    let out = Command::new("sh")
        .arg(root().join("run-dev.sh"))
        .env("ZENDO_DEV_BIN", dir.join("none"))
        .env_remove("ZENDO_NO_UPDATE_CHECK")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("install-dev.sh"));
    let _ = fs::remove_dir_all(&dir);
}

// CMD-29: install-dev.sh builds with the mark of a development build (ZENDO_DEV_BUILD=1) and
// installs what it built as `zendo-dev`.
#[test]
fn install_dev_marks_the_build_as_a_dev_build() {
    let dir = folder("install");
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let seen = dir.join("seen");
    let cargo = bin.join("cargo");
    let fake = format!(
        "#!/bin/sh\necho \"${{ZENDO_DEV_BUILD-unset}}|$1\" > {}\nmkdir -p \"$CARGO_TARGET_DIR/release\"\n: > \"$CARGO_TARGET_DIR/release/zendo\"\nchmod 755 \"$CARGO_TARGET_DIR/release/zendo\"\n",
        seen.display()
    );
    fs::write(&cargo, fake).unwrap();
    Command::new("chmod")
        .arg("755")
        .arg(&cargo)
        .status()
        .unwrap();
    let installed = dir.join("installed/zendo-dev");
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let out = Command::new("sh")
        .arg(root().join("install-dev.sh"))
        .env("PATH", path)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("ZENDO_DEV_BIN", &installed)
        .env_remove("ZENDO_DEV_BUILD")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(fs::read_to_string(&seen).unwrap(), "1|build\n");
    assert!(installed.is_file());
    let _ = fs::remove_dir_all(&dir);
}
