//! The commands of the core that the runtime performs with a program: the stop of a group of the
//! background processes, and the read of git HEAD for the delta (ADR 0049, Tests: a test that starts
//! a program is in the root `tests/`). Each test gives the command to `perform` and checks its
//! answers.
use std::path::{Path, PathBuf};
use std::{fs, process};
use zendo::core::shared::work_io;
use zendo::core::{agent, app, docs};
use zendo::runtime::perform::{Context, perform};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A folder of the test of its own, `files` in a folder `zendo-perform-<name>`; a run that stopped
/// before leaves nothing behind.
fn folder(name: &str) -> PathBuf {
    let top = test_folder::temp(&format!("zendo-perform-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    top.join("files")
}

/// The context of the commands of a test whose files are in `dir`: its lock files are beside
/// them, in the folder of the test.
fn context(dir: &Path) -> Context {
    let mut context = Context::new(dir.to_path_buf());
    context.locks = dir.with_file_name("locks");
    context
}

/// A process in a group of its own that ignores TERM; killed when the test ends, also when it fails.
struct Deaf(process::Child);

impl Drop for Deaf {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_stop_by_force_kills_a_group_that_ignores_the_end() {
    // BG-9, BG-3: a stop with `force` sends the kill signal itself: a group of the test that
    // ignores TERM ends by the kill, and the line of the log says so.
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::process::{Command, Stdio};
    let dir = folder("stop-kill");
    let child = Command::new("sh")
        .args(["-c", "trap '' TERM; echo ready; exec sleep 60"])
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("sh starts");
    let mut deaf = Deaf(child);
    let pgid = deaf.0.id();
    let mut ready = String::new();
    let out = deaf.0.stdout.take().expect("the output of sh");
    BufReader::new(out).read_line(&mut ready).unwrap();
    assert_eq!(ready.trim(), "ready", "sh ignores TERM before the stop");
    let stop = agent::Cmd::Stop {
        pgid,
        force: true,
        label: "deaf".into(),
    };
    let answers = perform(app::Cmd::Agent(stop), &context(&dir));
    assert!(answers.is_empty(), "a signal that went out: {answers:?}");
    let mut status = None;
    waits::wait_until("the group that ignores TERM ends", || {
        status = deaf.0.try_wait().unwrap();
        status.is_some()
    });
    assert_eq!(status.and_then(|s| s.signal()), Some(9), "the kill signal");
    let log = fs::read_to_string(dir.join(".zendo/agent.log")).unwrap_or_default();
    assert!(
        log.contains(&format!("sent SIGKILL to the group {pgid} (deaf)")),
        "{log}"
    );
    fs::remove_dir_all(dir).unwrap();
}

// WORK-15, WORK-17: the delta reads git HEAD with the rules of a base: the answer tells a text, a
// new file, and a file that was not read, as in a worktree that is gone.
#[test]
fn the_head_of_the_delta_is_read_as_a_base() {
    let dir = folder("delta-head");
    let git = |args: &[&str]| {
        assert!(
            process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap()
                .status
                .success(),
            "{args:?}"
        )
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(dir.join("a.md"), "# a\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "a"]);
    let read = |rel: &str| {
        let ticket = app::Latest::<()>::default().start().0;
        let ask = work_io::Cmd::Read {
            rel: rel.into(),
            ticket,
            root: dir.clone(),
            rev: None,
        };
        match &perform(app::Cmd::docs(docs::Cmd::Work(ask)), &context(&dir))[..] {
            [app::Msg::Docs(docs::News::Work(work_io::News::Read { read, .. }))] => *read.clone(),
            other => panic!("not the text of a base: {other:?}"),
        }
    };
    assert!(read("a.md").text.as_deref() == Some("# a\n"));
    let new = read("new.md");
    assert!(new.text.is_none() && new.said.unread.is_none());
    let gone = read(".worktrees/9/a.md");
    assert!(
        gone.text.is_none() && gone.said.unread.is_some(),
        "a worktree that is gone"
    );
    let _ = fs::remove_dir_all(dir.parent().unwrap());
}
