use super::{NodeFix, Out, config, missing};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use tokio::runtime::Builder;
use zendo_test_support::test_folder;

/// The folder of a test with the empty folders `bin`, the `PATH` of the agent environment, and
/// `home`, its home folder.
fn folder(name: &str) -> PathBuf {
    let d = test_folder::temp(name);
    fs::create_dir_all(d.join("bin")).unwrap();
    fs::create_dir_all(d.join("home")).unwrap();
    d
}

/// A mock agent: it writes the number of its arguments and each argument into `log`, then runs
/// `then`.
fn mock_agent(d: &Path, then: &str) -> PathBuf {
    let path = d.join("agent");
    let log = d.join("log");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$#\" > '{log}'\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >> '{log}'; done\n{then}\n",
        log = log.display()
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// The session for the missing `node` in the folder `d`, with `claude` at `agent`: whether Node.js
/// works at its end, and what doctor wrote.
fn node_fix(d: &Path, tty: bool, agent: Option<PathBuf>) -> (bool, String) {
    let env = BTreeMap::from([
        ("PATH".to_string(), d.join("bin").display().to_string()),
        ("HOME".to_string(), d.join("home").display().to_string()),
    ]);
    let find = move |name: &str| agent.clone().filter(|_| name == "claude");
    let fix = NodeFix {
        env: &env,
        kind: config::Kind::Claude,
        tty,
        find: &find,
    };
    let mut o = Out::new();
    o.color = false;
    let rt = Builder::new_current_thread().enable_all().build().unwrap();
    let works = rt.block_on(fix.run(&o, "node"));
    (works, o.text())
}

// CMD-43, CMD-44, CMD-45: in a terminal, the agent starts once for the missing Node.js, with one
// argument, its first message, which names the operating system, the program, the version and the
// home folder; no flag changes its approval mode.
#[test]
fn the_agent_installs_node_with_its_own_approval_mode() {
    let d = folder("zendo-node-fix-start");
    let agent = mock_agent(&d, "");

    let (_, text) = node_fix(&d, true, Some(agent));

    let log = fs::read_to_string(d.join("log")).unwrap_or_default();
    let (count, message) = log.split_once('\n').unwrap_or_default();
    assert_eq!(count, "1", "the agent got a flag:\n{log}");
    let os = if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "Linux"
    };
    for part in [
        os,
        "`node`",
        "Node.js 22 LTS",
        &d.join("home").display().to_string(),
    ] {
        assert!(
            message.contains(part),
            "no {part} in the first message:\n{message}"
        );
    }
    assert!(text.contains("✓ claude starts"), "{text}");
}

// CMD-46: after the session, doctor checks Node.js and npm again with the agent environment. When
// they are still not there, it names a new terminal and `zendo doctor --fix`; when the agent
// installed them, it says that they work.
#[test]
fn after_the_session_doctor_checks_node_again() {
    let d = folder("zendo-node-fix-again");
    let (works, text) = node_fix(&d, true, Some(mock_agent(&d, "")));
    assert!(!works, "{text}");
    assert!(
        text.contains("Open a new terminal") && text.contains("`zendo doctor --fix`"),
        "{text}"
    );

    let bin = d.join("bin").display().to_string();
    let install = format!(
        "for p in node npm; do printf '#!/bin/sh\\necho v22.15.0\\n' > '{bin}/'$p; /bin/chmod 755 '{bin}/'$p; done"
    );
    let (works, text) = node_fix(&d, true, Some(mock_agent(&d, &install)));
    assert!(works, "{text}");
    assert!(text.contains("✓ node Node.js and npm work now"), "{text}");
}

// CMD-47: without a terminal, or with neither `claude` nor `codex`, no session starts, and doctor
// names the install of Node.js 22 LTS and of Claude Code by its own installer.
#[test]
fn without_a_terminal_or_an_agent_no_session_starts() {
    let d = folder("zendo-node-fix-none");
    let agent = mock_agent(&d, "");
    let cases = [(false, Some(agent)), (true, None)];
    for (tty, agent) in cases {
        let (works, text) = node_fix(&d, tty, agent);
        assert!(!works, "{text}");
        assert!(!d.join("log").exists(), "the agent started:\n{text}");
        assert!(
            text.contains("Install Node.js 22 LTS")
                && text.contains("Claude Code with its own installer"),
            "{text}"
        );
    }
}

// CMD-43: the session is for a failed check of Node.js or npm, not for another failed check.
#[test]
fn the_session_is_for_a_missing_node_or_npm() {
    let mut o = Out::new();
    o.color = false;
    o.fail("registry", "npm cannot reach the registry");
    assert_eq!(missing(&o), None);
    o.fail("npm", "not found");
    assert_eq!(missing(&o), Some("npm"));
    o.fail("node", "not found");
    assert_eq!(missing(&o), Some("node"));
}
