//! `install.sh` with no terminal: stdin gives no input, and the machine is a scratch folder of the
//! test. `HOME` and `CARGO_HOME` are in the folder, `ZENDO_RELEASES` names a release folder with a
//! tiny fake archive, and stubs of `uname`, `sysctl`, `git`, `cargo` and `rustc` come first on
//! `PATH`, so the script never reaches GitHub, never builds, and never writes outside the folder.
//! The script comes on stdin, as in `curl … | sh`.
use sha2::Digest;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::{env, fs};
use zendo_test_support::test_folder;

const VERSION: &str = "9.8.7";
const LINUX_X64: &str = "x86_64-unknown-linux-gnu";
const DARWIN_ARM: &str = "aarch64-apple-darwin";
const RELEASE_BIN: &str = "#!/bin/sh\necho \"zendo 9.8.7 (release)\"\n";
const OLD_BIN: &str = "#!/bin/sh\necho \"zendo 1.0.0 (old)\"\n";
const MOCK_BIN: &str = "#!/bin/sh\necho \"mock agent (release)\"\n";

/// A scratch machine: the folder of one case of a test, owned by the test, so an interrupted
/// earlier run leaves nothing behind and the end of the test removes it, also after a failure.
struct Machine {
    dir: PathBuf,
}

fn write_exe(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
}

fn sha256(path: &Path) -> String {
    let bytes = fs::read(path).unwrap();
    sha2::Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Machine {
    /// A machine whose `uname -s` is `os` and `uname -m` is `arch`; `translated` is what
    /// `sysctl -n sysctl.proc_translated` prints (1 under Rosetta).
    fn new(case: &str, os: &str, arch: &str, translated: &str) -> Machine {
        let dir = test_folder::own(env::temp_dir().join(format!(
            "zendo-install-script-{case}-{}",
            test_folder::tag()
        )));
        for sub in ["home", "cargo", "tmp", "releases"] {
            fs::create_dir_all(dir.join(sub)).unwrap();
        }
        let stubs = dir.join("stubs");
        write_exe(
            &stubs.join("uname"),
            &format!("#!/bin/sh\ncase \"$1\" in -m) echo {arch} ;; *) echo {os} ;; esac\n"),
        );
        write_exe(
            &stubs.join("sysctl"),
            &format!("#!/bin/sh\necho {translated}\n"),
        );
        write_exe(&stubs.join("git"), "#!/bin/sh\nexit 1\n");
        write_exe(
            &stubs.join("rustc"),
            "#!/bin/sh\necho \"rustc 1.95.0 (stub)\"\n",
        );
        let cargo = format!(
            "#!/bin/sh\necho \"$*\" > {}\nmkdir -p \"$CARGO_HOME/bin\"\nprintf '#!/bin/sh\\necho \"zendo 9.8.7 (source)\"\\n' > \"$CARGO_HOME/bin/zendo\"\nchmod 755 \"$CARGO_HOME/bin/zendo\"\n",
            dir.join("cargo-called").display()
        );
        write_exe(&stubs.join("cargo"), &cargo);
        // The page that GitHub's `releases/latest` leads to; the script reads its tag the same way.
        fs::write(
            dir.join("releases/latest"),
            format!("https://github.com/mtuchkov/zendo/releases/tag/v{VERSION}\n"),
        )
        .unwrap();
        Machine { dir }
    }

    fn release(&self) -> PathBuf {
        self.dir.join(format!("releases/download/v{VERSION}"))
    }

    /// Puts the archive of `target` with the program `bin` and a mock agent into the release, and
    /// gives its name and its sum.
    fn archive(&self, target: &str, bin: &str) -> (String, String) {
        let pack = self.dir.join(format!("pack-{target}"));
        write_exe(&pack.join("zendo"), bin);
        write_exe(&pack.join("zendo-mock-agent"), MOCK_BIN);
        let name = format!("zendo-{VERSION}-{target}.tar.gz");
        fs::create_dir_all(self.release()).unwrap();
        let tar = Command::new("tar")
            .arg("-czf")
            .arg(self.release().join(&name))
            .arg("-C")
            .arg(&pack)
            .args(["zendo", "zendo-mock-agent"])
            .status()
            .unwrap();
        assert!(tar.success(), "tar packs the fake archive");
        let sum = sha256(&self.release().join(&name));
        (name, sum)
    }

    /// Writes `lines` as the `SHA256SUMS` of the release.
    fn sums(&self, lines: &[String]) {
        fs::write(
            self.release().join("SHA256SUMS"),
            lines.iter().map(|l| format!("{l}\n")).collect::<String>(),
        )
        .unwrap();
    }

    /// A release with the archive of `target` and its right line in `SHA256SUMS`.
    fn good_release(&self, target: &str, bin: &str) {
        let (name, sum) = self.archive(target, bin);
        self.sums(&[format!("{sum}  {name}")]);
    }

    fn installed_mock(&self) -> PathBuf {
        self.dir.join("cargo/bin/zendo-mock-agent")
    }

    fn installed(&self) -> PathBuf {
        self.dir.join("cargo/bin/zendo")
    }

    fn cargo_called(&self) -> Option<String> {
        fs::read_to_string(self.dir.join("cargo-called")).ok()
    }

    /// Runs install.sh as the line does: `sh` reads the script from stdin, with no terminal.
    fn install(&self) -> Output {
        let path = format!("{}:/usr/bin:/bin", self.dir.join("stubs").display());
        let script =
            fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("install.sh")).unwrap();
        Command::new("sh")
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.dir.join("home"))
            .env("CARGO_HOME", self.dir.join("cargo"))
            .env("TMPDIR", self.dir.join("tmp"))
            .env(
                "ZENDO_RELEASES",
                format!("file://{}", self.dir.join("releases").display()),
            )
            .env("ZENDO_NO_SETUP", "1")
            .stdin(Stdio::from(script))
            .output()
            .unwrap()
    }

    /// Asserts the stop of CMD-37: an error, the old zendo as it was, and no build.
    fn stopped_with_the_old_zendo(&self, out: &Output) {
        assert!(!out.status.success(), "the install fails: {}", text(out));
        assert_eq!(
            fs::read_to_string(self.installed()).unwrap(),
            OLD_BIN,
            "the old zendo stays: {}",
            text(out)
        );
        assert!(
            !self.installed_mock().exists(),
            "no program of the archive is installed: {}",
            text(out)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("sum"),
            "the error names the sum: {}",
            text(out)
        );
        assert_eq!(
            self.cargo_called(),
            None,
            "the stop does not build from source: {}",
            text(out)
        );
        let left: Vec<_> = fs::read_dir(self.dir.join("tmp"))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        assert!(left.is_empty(), "the download folder is removed: {left:?}");
    }
}

fn text(out: &Output) -> String {
    format!(
        "status {:?}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

// CMD-36: a release with the checked archive of the machine installs that program, with no build.
fn a_good_archive_installs_it() {
    let m = Machine::new("good", "Linux", "x86_64", "0");
    m.good_release(LINUX_X64, RELEASE_BIN);
    let out = m.install();
    assert!(
        out.status.success(),
        "the install of a good archive succeeds: {}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(m.installed()).unwrap(),
        RELEASE_BIN,
        "the program of the archive is installed: {}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(m.installed_mock()).unwrap(),
        MOCK_BIN,
        "the mock agent of the archive is installed: {}",
        text(&out)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("installed zendo 9.8.7 (release)"),
        "{}",
        text(&out)
    );
    assert_eq!(
        m.cargo_called(),
        None,
        "a release install does not build: {}",
        text(&out)
    );
}

// CMD-37: a wrong sum stops the install with an error, and the old zendo stays as it was.
fn a_wrong_sum_stops_and_keeps_the_old_zendo() {
    let m = Machine::new("wrong-sum", "Linux", "x86_64", "0");
    write_exe(&m.installed(), OLD_BIN);
    let (name, _) = m.archive(LINUX_X64, RELEASE_BIN);
    m.sums(&[format!("{}  {name}", "0".repeat(64))]);
    let out = m.install();
    m.stopped_with_the_old_zendo(&out);
}

// CMD-38: a release with no archive for the machine falls back to the build from source.
fn no_archive_for_the_machine_builds_from_source() {
    let m = Machine::new("no-archive", "Linux", "aarch64", "0");
    m.good_release(LINUX_X64, RELEASE_BIN);
    let out = m.install();
    assert!(
        out.status.success(),
        "the source build succeeds: {}",
        text(&out)
    );
    let called = m
        .cargo_called()
        .unwrap_or_else(|| panic!("cargo builds from source: {}", text(&out)));
    assert!(
        called.starts_with("install --git https://github.com/mtuchkov/zendo.git"),
        "{called}"
    );
    assert!(
        fs::read_to_string(m.installed())
            .unwrap()
            .contains("(source)"),
        "{}",
        text(&out)
    );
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

// CMD-39: under Rosetta (`uname -m` x86_64 on Darwin, `sysctl.proc_translated` 1), the archive of
// the machine is the arm64 archive.
#[test]
fn rosetta_counts_as_arm64() {
    let m = Machine::new("rosetta", "Darwin", "x86_64", "1");
    m.good_release(DARWIN_ARM, RELEASE_BIN);
    let out = m.install();
    assert!(
        out.status.success(),
        "the arm64 archive installs under Rosetta: {}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(m.installed()).unwrap(),
        RELEASE_BIN,
        "{}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(m.installed_mock()).unwrap(),
        MOCK_BIN,
        "{}",
        text(&out)
    );
    assert_eq!(m.cargo_called(), None, "{}", text(&out));
}

// CMD-38: an archive whose program does not start falls back to the build from source, and its
// program is never installed.
#[test]
fn a_program_that_does_not_start_builds_from_source() {
    let m = Machine::new("no-start", "Linux", "x86_64", "0");
    m.good_release(LINUX_X64, "#!/bin/sh\nexit 3\n");
    let out = m.install();
    assert!(
        out.status.success(),
        "the source build succeeds: {}",
        text(&out)
    );
    assert!(
        m.cargo_called().is_some(),
        "cargo builds from source: {}",
        text(&out)
    );
    assert!(
        fs::read_to_string(m.installed())
            .unwrap()
            .contains("(source)"),
        "{}",
        text(&out)
    );
}

// CMD-37: a `SHA256SUMS` with no line of the archive, only lines of other files whose names hold
// its name, stops the install and keeps the old zendo.
#[test]
fn a_sum_file_without_the_line_of_the_archive_stops() {
    for (case, other) in [("sig", "{name}.sig"), ("prefix", "x{name}")] {
        let m = Machine::new(&format!("no-line-{case}"), "Linux", "x86_64", "0");
        write_exe(&m.installed(), OLD_BIN);
        let (name, sum) = m.archive(LINUX_X64, RELEASE_BIN);
        m.sums(&[format!("{sum}  {}", other.replace("{name}", &name))]);
        let out = m.install();
        m.stopped_with_the_old_zendo(&out);
    }
}

// CMD-38: the page of the latest release names no tag (GitHub leads to `…/releases` when there is
// no release), or a tag that is not safe in a path: the installer builds from source and installs
// no program of the release.
#[test]
fn a_latest_page_without_a_safe_tag_builds_from_source() {
    let pages = [
        (
            "no-tag",
            "https://github.com/mtuchkov/zendo/releases".to_string(),
        ),
        (
            "unsafe-tag",
            format!("https://github.com/mtuchkov/zendo/releases/tag/v{VERSION}/../../x"),
        ),
    ];
    for (case, page) in pages {
        let m = Machine::new(&format!("page-{case}"), "Linux", "x86_64", "0");
        m.good_release(LINUX_X64, RELEASE_BIN);
        fs::write(m.dir.join("releases/latest"), format!("{page}\n")).unwrap();
        let out = m.install();
        assert!(
            out.status.success(),
            "the source build succeeds: {}",
            text(&out)
        );
        assert!(
            m.cargo_called().is_some(),
            "cargo builds from source: {}",
            text(&out)
        );
        assert!(
            fs::read_to_string(m.installed())
                .unwrap()
                .contains("(source)"),
            "{}",
            text(&out)
        );
        assert!(
            !m.installed_mock().exists(),
            "no program of the release is installed: {}",
            text(&out)
        );
    }
}
