//! `install.sh` with no terminal: stdin gives no input, and the machine is a scratch folder of the
//! test. `HOME` and `CARGO_HOME` are in the folder, `ZENDO_RELEASES` names a release folder with a
//! tiny fake archive, and stubs of `uname`, `sysctl`, `git`, `cargo` and `rustc` come first on
//! `PATH`, so the script never reaches GitHub, never builds, and never writes outside the folder.
use sha2::Digest;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const VERSION: &str = "9.8.7";
const LINUX_X64: &str = "x86_64-unknown-linux-gnu";
const DARWIN_ARM: &str = "aarch64-apple-darwin";
const RELEASE_BIN: &str = "#!/bin/sh\necho \"zendo 9.8.7 (release)\"\n";
const OLD_BIN: &str = "#!/bin/sh\necho \"zendo 1.0.0 (old)\"\n";

/// A scratch machine: the folder of one case of this test, emptied first, so an interrupted run
/// leaves nothing behind for the next.
struct Machine {
    dir: PathBuf,
}

fn write_exe(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn sha256(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap();
    sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect()
}

impl Machine {
    /// A machine whose `uname -s` is `os` and `uname -m` is `arch`; `translated` is what
    /// `sysctl -n sysctl.proc_translated` prints (1 under Rosetta).
    fn new(case: &str, os: &str, arch: &str, translated: &str) -> Machine {
        let dir = std::env::temp_dir().join(format!("zendo-install-script-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["home", "cargo", "tmp", "script", "releases"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        let stubs = dir.join("stubs");
        write_exe(&stubs.join("uname"), &format!("#!/bin/sh\ncase \"$1\" in -m) echo {arch} ;; *) echo {os} ;; esac\n"));
        write_exe(&stubs.join("sysctl"), &format!("#!/bin/sh\necho {translated}\n"));
        write_exe(&stubs.join("git"), "#!/bin/sh\nexit 1\n");
        write_exe(&stubs.join("rustc"), "#!/bin/sh\necho \"rustc 1.95.0 (stub)\"\n");
        let cargo = format!(
            "#!/bin/sh\necho \"$*\" > {}\nmkdir -p \"$CARGO_HOME/bin\"\nprintf '#!/bin/sh\\necho \"zendo 9.8.7 (source)\"\\n' > \"$CARGO_HOME/bin/zendo\"\nchmod 755 \"$CARGO_HOME/bin/zendo\"\n",
            dir.join("cargo-called").display()
        );
        write_exe(&stubs.join("cargo"), &cargo);
        // A copy outside the checkout: run from a clone, the script builds the clone.
        let script = dir.join("script/install.sh");
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("install.sh"), &script).unwrap();
        std::fs::write(dir.join("releases/latest"), format!("{{\n  \"tag_name\": \"v{VERSION}\",\n  \"name\": \"zendo {VERSION}\"\n}}\n")).unwrap();
        Machine { dir }
    }

    fn release(&self) -> PathBuf {
        self.dir.join(format!("releases/download/v{VERSION}"))
    }

    /// Puts the archive of `target` with the program `bin` into the release, and its line into
    /// `SHA256SUMS`; `sum` replaces the right sum when it is given.
    fn archive(&self, target: &str, bin: &str, sum: Option<&str>) {
        let pack = self.dir.join(format!("pack-{target}"));
        write_exe(&pack.join("zendo"), bin);
        let name = format!("zendo-{VERSION}-{target}.tar.gz");
        std::fs::create_dir_all(self.release()).unwrap();
        let tar = Command::new("tar").arg("-czf").arg(self.release().join(&name)).arg("-C").arg(&pack).arg("zendo").status().unwrap();
        assert!(tar.success(), "tar packs the fake archive");
        let sum = sum.map_or_else(|| sha256(&self.release().join(&name)), str::to_string);
        let sums = self.release().join("SHA256SUMS");
        let mut text = std::fs::read_to_string(&sums).unwrap_or_default();
        text.push_str(&format!("{sum}  {name}\n"));
        std::fs::write(sums, text).unwrap();
    }

    fn installed(&self) -> PathBuf {
        self.dir.join("cargo/bin/zendo")
    }

    fn cargo_called(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("cargo-called")).ok()
    }

    /// Runs the copy of install.sh as the line does, with no input and no terminal.
    fn install(&self) -> Output {
        let path = format!("{}:/usr/bin:/bin", self.dir.join("stubs").display());
        Command::new("sh")
            .arg(self.dir.join("script/install.sh"))
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.dir.join("home"))
            .env("CARGO_HOME", self.dir.join("cargo"))
            .env("TMPDIR", self.dir.join("tmp"))
            .env("ZENDO_RELEASES", format!("file://{}", self.dir.join("releases").display()))
            .env("ZENDO_NO_SETUP", "1")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn done(self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn text(out: &Output) -> String {
    format!("status {:?}\nstdout:\n{}\nstderr:\n{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

// CMD-36: a release with the checked archive of the machine installs that program, with no build.
fn a_good_archive_installs_it() {
    let m = Machine::new("good", "Linux", "x86_64", "0");
    m.archive(LINUX_X64, RELEASE_BIN, None);
    let out = m.install();
    assert!(out.status.success(), "the install of a good archive succeeds: {}", text(&out));
    assert_eq!(std::fs::read_to_string(m.installed()).unwrap(), RELEASE_BIN, "the program of the archive is installed: {}", text(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("installed zendo 9.8.7 (release)"), "{}", text(&out));
    assert_eq!(m.cargo_called(), None, "a release install does not build: {}", text(&out));
    m.done();
}

// CMD-37: a wrong sum stops the install with an error, and the old zendo stays as it was.
fn a_wrong_sum_stops_and_keeps_the_old_zendo() {
    let m = Machine::new("wrong-sum", "Linux", "x86_64", "0");
    write_exe(&m.installed(), OLD_BIN);
    m.archive(LINUX_X64, RELEASE_BIN, Some(&"0".repeat(64)));
    let out = m.install();
    assert!(!out.status.success(), "a wrong sum fails the install: {}", text(&out));
    assert_eq!(std::fs::read_to_string(m.installed()).unwrap(), OLD_BIN, "the old zendo stays: {}", text(&out));
    assert!(String::from_utf8_lossy(&out.stderr).contains("sum"), "the error names the sum: {}", text(&out));
    assert_eq!(m.cargo_called(), None, "a wrong sum does not build from source: {}", text(&out));
    m.done();
}

// CMD-38: a release with no archive for the machine falls back to the build from source.
fn no_archive_for_the_machine_builds_from_source() {
    let m = Machine::new("no-archive", "Linux", "aarch64", "0");
    m.archive(LINUX_X64, RELEASE_BIN, None);
    let out = m.install();
    assert!(out.status.success(), "the source build succeeds: {}", text(&out));
    let called = m.cargo_called().unwrap_or_else(|| panic!("cargo builds from source: {}", text(&out)));
    assert!(called.starts_with("install --git https://github.com/mtuchkov/zendo.git"), "{called}");
    assert!(std::fs::read_to_string(m.installed()).unwrap().contains("(source)"), "{}", text(&out));
    m.done();
}

// CMD-3, CMD-36, CMD-37, CMD-38: the installer, piped with no terminal, finishes or fails with a
// fix and asks nothing: a good archive installs it, a wrong sum stops and keeps the old zendo, and
// no archive for the machine builds from source.
#[test]
fn installer_runs_without_a_terminal() {
    a_good_archive_installs_it();
    a_wrong_sum_stops_and_keeps_the_old_zendo();
    no_archive_for_the_machine_builds_from_source();
}

// CMD-36: under Rosetta (`uname -m` x86_64 on Darwin, `sysctl.proc_translated` 1), the archive of
// the machine is the arm64 archive.
#[test]
fn rosetta_counts_as_arm64() {
    let m = Machine::new("rosetta", "Darwin", "x86_64", "1");
    m.archive(DARWIN_ARM, RELEASE_BIN, None);
    let out = m.install();
    assert!(out.status.success(), "the arm64 archive installs under Rosetta: {}", text(&out));
    assert_eq!(std::fs::read_to_string(m.installed()).unwrap(), RELEASE_BIN, "{}", text(&out));
    assert_eq!(m.cargo_called(), None, "{}", text(&out));
    m.done();
}

// CMD-38: an archive whose program does not start falls back to the build from source, and its
// program is never installed.
#[test]
fn a_program_that_does_not_start_builds_from_source() {
    let m = Machine::new("no-start", "Linux", "x86_64", "0");
    m.archive(LINUX_X64, "#!/bin/sh\nexit 3\n", None);
    let out = m.install();
    assert!(out.status.success(), "the source build succeeds: {}", text(&out));
    assert!(m.cargo_called().is_some(), "cargo builds from source: {}", text(&out));
    assert!(std::fs::read_to_string(m.installed()).unwrap().contains("(source)"), "{}", text(&out));
    m.done();
}
