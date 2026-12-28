//! `zendo doctor` with no installed adapter (docs/zendo/cli/doctor.md): the agent then starts
//! through npx, which needs the npm registry.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use zendo_test_support::test_folder;

/// Write the program `name` into `bin`: a shell script with the body `body`.
fn program(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    let mut p = fs::metadata(&path).unwrap().permissions();
    p.set_mode(0o755);
    fs::set_permissions(&path, p).unwrap();
}

/// A home folder with no adapter that trusts `base`, a repository, and the folder `bin` with
/// `node`, `npm` and `npx`. `npm ping` ends with `ping`; `npx` writes the file `started`, and ends.
fn setup(base: &Path, ping: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (root, home, bin) = (base.join("repo"), base.join("home"), base.join("bin"));
    test_folder::make_repo(&root);
    fs::create_dir_all(home.join(".zendo")).unwrap();
    fs::write(
        home.join(".zendo/config.toml"),
        format!(
            "music = false\ntrusted_dirs = [{{ dir = \"{}\", user = \"tester\" }}]\n",
            base.display()
        ),
    )
    .unwrap();
    fs::create_dir_all(&bin).unwrap();
    program(&bin, "node", "echo v22.15.0");
    program(&bin, "npm", ping);
    let started = base.join("started");
    program(
        &bin,
        "npx",
        &format!("printf started > '{}'\nexit 1", started.display()),
    );
    (root, home, bin)
}

/// Run `zendo doctor` in `root`, with `home` as the home folder and only `bin` on the PATH.
fn doctor(root: &Path, home: &Path, bin: &Path) -> String {
    doctor_with(root, home, bin, &[])
}

/// Run `zendo doctor` with the flags `flags`, as `doctor` does; the input is no terminal.
fn doctor_with(root: &Path, home: &Path, bin: &Path, flags: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_zendo"))
        .arg("doctor")
        .args(flags)
        .current_dir(root)
        .env("GIT_CEILING_DIRECTORIES", root.parent().unwrap())
        .env("HOME", home)
        .env("USER", "tester")
        .env("PATH", bin)
        .env("ZENDO_NO_UPDATE_CHECK", "1")
        .env_remove("ZENDO_AGENT")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("CODEX_HOME")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The line of the handshake in `out`, and the line after it.
fn handshake(out: &str) -> (&str, &str) {
    let mut lines = out.lines().skip_while(|l| !l.contains("handshake"));
    (
        lines.next().unwrap_or_default(),
        lines.next().unwrap_or_default(),
    )
}

// CMD-40: with no installed adapter and an npm that does not trust the certificate of the network,
// `zendo doctor` starts no agent through npx, says that the handshake did not start and names
// `zendo setup`. With no npm, it names Node.js. With a registry that npm reaches, doctor starts the
// agent through npx, also when the registry answers the ping with an error, such as a company
// registry with no ping (E404): npm reached it.
#[test]
fn doctor_starts_no_npx_without_the_registry() {
    let base = test_folder::temp("zendo-doctor-npx");
    let tls = "echo 'npm error code UNABLE_TO_VERIFY_LEAF_SIGNATURE' >&2\nexit 1";
    let (root, home, bin) = setup(&base, tls);
    let out = doctor(&root, &home, &bin);
    assert!(
        !base.join("started").exists(),
        "doctor started npx without the registry:\n{out}"
    );
    let (line, fix) = handshake(&out);
    assert!(
        line.contains('✗') && line.contains("not started") && line.contains("registry"),
        "{out}"
    );
    assert!(fix.contains("→ Run `zendo setup`"), "{out}");

    // No npm: the fix is Node.js, not `zendo setup`, which needs npm.
    fs::remove_file(bin.join("npm")).unwrap();
    let out = doctor(&root, &home, &bin);
    assert!(
        !base.join("started").exists(),
        "doctor started npx without npm:\n{out}"
    );
    let (line, fix) = handshake(&out);
    assert!(
        line.contains('✗') && line.contains("not started") && line.contains("npm is not installed"),
        "{out}"
    );
    assert!(fix.contains("→ Install Node.js"), "{out}");

    // The registry answers: the handshake goes through npx.
    program(&bin, "npm", "exit 0");
    let out = doctor(&root, &home, &bin);
    assert!(
        base.join("started").exists(),
        "doctor did not start npx with the registry:\n{out}"
    );

    // The registry answers the ping with an error: npm reached it, and the handshake goes
    // through npx.
    fs::remove_file(base.join("started")).unwrap();
    program(&bin, "npm", "echo 'npm error code E404' >&2\nexit 1");
    let out = doctor(&root, &home, &bin);
    assert!(
        base.join("started").exists(),
        "doctor did not start npx with a registry that answered the ping:\n{out}"
    );
}

// CMD-47: `zendo doctor --fix --agent` without a terminal and without Node.js starts no session of
// the agent, and names the install of Node.js 22 LTS and of Claude Code by its own installer.
#[test]
fn doctor_fix_agent_without_a_terminal_names_the_install_of_node() {
    let base = test_folder::temp("zendo-doctor-node");
    let (root, home, bin) = setup(&base, "exit 0");
    fs::remove_file(bin.join("node")).unwrap();
    fs::remove_file(bin.join("npm")).unwrap();
    let log = base.join("claude-log");
    program(
        &bin,
        "claude",
        &format!("printf '%s\\n' \"$@\" >> '{}'\nexit 1", log.display()),
    );
    let out = doctor_with(&root, &home, &bin, &["--fix", "--agent"]);
    let started = fs::read_to_string(&log).unwrap_or_default();
    assert!(
        !started.contains("Node.js 22 LTS"),
        "the agent started for Node.js:\n{started}\n{out}"
    );
    assert!(
        out.contains("Install Node.js 22 LTS")
            && out.contains("Claude Code with its own installer"),
        "{out}"
    );
}
