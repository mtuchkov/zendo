//! The terminals as a service: what wakes the loop.
use super::{Change, Cli, Sessions, stops};
use crate::core::shared::session::News;
use crate::procs;
use crate::text::terminal::shell;
use rustix::process as rustix_process;
use rustix::process::{Pid, Signal};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, fs, io, process as std_process, thread, time as std_time};
use tokio::sync::Notify;
use tokio::time as tokio_time;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A clean folder of the test `name`.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-sessions-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// True when the terminals woke the loop within `wait`; a wake that came before counts too. The
/// wait looks at the wake first, so a wait of zero tells whether a wake waits now.
async fn woke(notify: &Notify, wait: Duration) -> bool {
    tokio_time::timeout(wait, notify.notified()).await.is_ok()
}

/// What the shell prints for `printed(…, word)`: a sum that the shell computes, so that the typed
/// command does not show it. A shell without line editing, as `dash`, the `/bin/sh` of Ubuntu,
/// does not echo the text itself: the terminal echoes a text typed before the first prompt above
/// that prompt, and the output then follows the prompt on its line.
fn output_of(word: &str) -> String {
    format!("{word}-42")
}

/// Runs `echo word-$((6*7))` in the shell of slot `n`, and waits until the output of the command is
/// on its screen. The output of each command before it went through the thread of the output
/// first, with its wake, if any.
fn printed(s: &Sessions, n: usize, word: &str) {
    s.write(n, format!("echo {word}-$((6*7))\r").as_bytes());
    let out = output_of(word);
    waits::wait_until_telling(
        &format!("the output {out} of the shell"),
        || s.text(n).contains(&out),
        || format!("the screen:\n{}", s.text(n)),
    );
}

// SUB-2, ASYNC-7: the output of a terminal wakes the loop only while the model watches its
// screen: a terminal that does not show prints without a wake, and its screen comes when the
// model watches it again.
#[tokio::test]
async fn only_a_watched_terminal_wakes_the_loop() {
    let dir = folder("wake");
    let mut s = Sessions::default();
    let n = shell(0);
    s.open_shell(
        0,
        &dir,
        (Some("/bin/sh".into()), &Default::default()),
        None,
        (10, 40),
    )
    .unwrap();
    printed(&s, n, "first");
    printed(&s, n, "first-done");
    assert!(
        !woke(&s.notify, Duration::ZERO).await,
        "a terminal that the model does not watch printed and woke the loop"
    );
    s.watch(n, true);
    assert!(
        woke(&s.notify, waits::WITHIN).await,
        "a new watch asks for a snapshot"
    );
    s.write(n, b"echo second\r");
    assert!(
        woke(&s.notify, waits::WITHIN).await,
        "a watched terminal printed"
    );
    printed(&s, n, "second");
    s.watch(n, false);
    // The output of the watched command and its wakes are over when a later output is there.
    printed(&s, n, "between");
    let _ = woke(&s.notify, Duration::ZERO).await;
    printed(&s, n, "third");
    printed(&s, n, "third-done");
    assert!(
        !woke(&s.notify, Duration::ZERO).await,
        "the watch ended, and the output woke the loop"
    );
    assert!(
        s.text(n).contains(&output_of("third-done")),
        "the screen of the service still follows the output: {}",
        s.text(n)
    );
    s.stop_all();
    let _ = fs::remove_dir_all(&dir);
}

/// The news of `s` after each wake of its changes, until `done` holds or `wait` passes.
async fn news_until(
    s: &mut Sessions,
    wait: Duration,
    done: impl Fn(&Sessions, &News) -> bool,
) -> bool {
    let end = tokio_time::Instant::now() + wait;
    loop {
        let news = s.news().unwrap_or_default();
        if done(s, &news) {
            return true;
        }
        if tokio_time::timeout_at(end, s.changed.notified())
            .await
            .is_err()
        {
            return false;
        }
    }
}

// ASYNC-1, TERM-1: the text for a shell goes in when the terminal tells that its prompt is ready,
// and the end of the shell comes as news with a wake of its own: the loop asks no process.
#[tokio::test]
async fn a_shell_tells_its_prompt_and_its_end() {
    let dir = folder("told");
    let mut s = Sessions::default();
    let n = shell(1);
    s.open_shell(
        1,
        &dir,
        (Some("/bin/sh".into()), &Default::default()),
        None,
        (10, 60),
    )
    .unwrap();
    s.put(1, "echo put-$((40+2))", true);
    assert!(
        news_until(&mut s, waits::WITHIN, |s, _| s.text(n).contains("put-42")).await,
        "the text went in: {}",
        s.text(n)
    );
    s.write(n, b"exit\r");
    assert!(
        news_until(&mut s, waits::WITHIN, |_, news| news.ended == [n]).await,
        "the end came"
    );
    assert!(!s.running(n));
    let _ = fs::remove_dir_all(&dir);
}

// ASYNC-1: a change of a terminal that is gone does not reach the terminal that took its slot.
#[tokio::test]
async fn a_change_of_a_gone_terminal_changes_nothing() {
    let dir = folder("gone");
    let mut s = Sessions::default();
    let n = shell(2);
    s.open_shell(
        2,
        &dir,
        (Some("/bin/sh".into()), &Default::default()),
        None,
        (10, 60),
    )
    .unwrap();
    let old = s.cli(n).map(Cli::id).unwrap_or_default() + 1000;
    s.to.send((old, Change::Ended)).unwrap();
    let news = s.news().unwrap_or_default();
    assert!(news.ended.is_empty() && s.running(n), "{news:?}");
    s.stop_all();
    let _ = fs::remove_dir_all(&dir);
}

/// The process `pid` is gone: no entry, or a zombie that its waiter reaps.
fn gone(pid: u32) -> bool {
    !procs::runs(pid)
}

/// The process `pid` is gone within `WITHIN`: a kill that the end sent lands.
fn killed(pid: u32) -> bool {
    let until = std_time::Instant::now() + waits::WITHIN;
    while !gone(pid) && std_time::Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    gone(pid)
}

/// A terminal whose shell ignores the hang-up and keeps a loop running; its pid. The shell writes
/// a mark after its trap, so the test knows that it ignores the hang-up.
fn stubborn(s: &mut Sessions, dir: &Path, i: usize) -> u32 {
    s.open_shell(
        i,
        dir,
        (Some("/bin/sh".into()), &Default::default()),
        None,
        (10, 60),
    )
    .unwrap();
    let mark = dir.join(format!("stubborn-{i}"));
    s.write(
        shell(i),
        format!(
            "trap '' HUP; echo $$ > {}; while :; do sleep 0.1; done\r",
            mark.display()
        )
        .as_bytes(),
    );
    let pid = s.cli(shell(i)).and_then(Cli::pid).expect("a shell");
    assert_eq!(pid_in(&mark), pid, "the shell ignores the hang-up");
    pid
}

/// The pid that a program of the test wrote to `file`, when it is there.
fn pid_in(file: &Path) -> u32 {
    waits::wait_until(&format!("the pid in {}", file.display()), || {
        fs::read_to_string(file).is_ok_and(|t| !t.trim().is_empty())
    });
    fs::read_to_string(file).unwrap().trim().parse().unwrap()
}

// SESSIONS-19, TERM-18 (S81-53): at the end of the exit, a program that ignores the hang-up does
// not outlive zendo: the end waits for the programs within its limit, and kills the ones left.
#[test]
fn the_end_stops_a_program_that_ignores_the_hang_up() {
    let dir = folder("stubborn");
    let mut s = Sessions::default();
    let programs = [stubborn(&mut s, &dir, 3), stubborn(&mut s, &dir, 4)];
    s.finish(std_time::Instant::now() + waits::WITHIN);
    assert!(
        programs.into_iter().all(gone),
        "the programs ended within the limit"
    );
    let mut late = Sessions::default();
    let killed_late = stubborn(&mut late, &dir, 0);
    // As zendo exits now: the end kills the program itself, before the grace of the waiter ends.
    late.finish(std_time::Instant::now());
    assert!(
        killed(killed_late),
        "the end of the limit killed the program"
    );
    let _ = fs::remove_dir_all(&dir);
}

// SESSIONS-19, TERM-18 (S81-70, S81-71): the end of the limit also kills the command that runs in
// the foreground of a terminal, in a group of its own, though its shell ended at the hang-up and
// the command ignores it.
#[test]
fn the_end_kills_the_foreground_command_of_a_terminal() {
    let dir = folder("foreground");
    let mut s = Sessions::default();
    let pid_file = dir.join("job.pid");
    s.open_shell(
        2,
        &dir,
        (Some("/bin/sh".into()), &Default::default()),
        None,
        (10, 60),
    )
    .unwrap();
    waits::wait_until("the prompt of the shell", || {
        !s.text(shell(2)).trim().is_empty()
    });
    // The command writes its pid after its trap: then it ignores the hang-up.
    let job = format!(
        "sh -c 'trap \"\" HUP; echo $$ > {}; while :; do sleep 0.1; done'\r",
        pid_file.display()
    );
    s.write(shell(2), job.as_bytes());
    let job = pid_in(&pid_file);
    s.finish(std_time::Instant::now() + Duration::from_millis(500));
    let left = !killed(job);
    if let Some(pid) = Pid::from_raw(i32::try_from(job).unwrap_or(0)).filter(|_| left) {
        let _ = rustix_process::kill_process(pid, Signal::KILL);
    }
    assert!(
        !left,
        "the foreground command of the terminal outlived the end"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// A shell script of the test, a witness: it answers SIGUSR1 with the file `<$1>.answer`, and
/// writes its pid to `<$1>.pid` once its trap is set. It runs `sleep 1` in a loop.
const WITNESS: &str =
    "trap 'echo > \"$1.answer\"' USR1\necho $$ > \"$1.pid\"\nwhile :; do sleep 1; done\n";

/// The witness script in `dir`, and the base of the files of the witness `name`.
fn witness(dir: &Path, name: &str) -> (PathBuf, PathBuf) {
    let script = dir.join("witness.sh");
    fs::write(&script, WITNESS).unwrap();
    (script, dir.join(name))
}

/// A witness of the test in a session and a group of its own, as a program of the system that is
/// no program of zendo; it has set its trap.
fn stranger(dir: &Path) -> (Child, PathBuf) {
    use std::os::unix::process::CommandExt;
    let (script, base) = witness(dir, "stranger");
    let mut sh = std_process::Command::new("sh");
    sh.arg(script)
        .arg(&base)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: `setsid` is async-signal-safe; the closure allocates nothing.
    unsafe {
        sh.pre_exec(|| rustix_process::setsid().map(drop).map_err(io::Error::from));
    }
    let child = sh.spawn().expect("a process of the test");
    assert_eq!(
        pid_in(&base.with_extension("pid")),
        child.id(),
        "the stranger set its trap"
    );
    (child, base)
}

/// True when the witness `pid` with the files at `base` answers SIGUSR1: no signal that would end
/// it came before, as a kill or a hang-up of the end, which were sent before the end returned.
/// Such a signal ends the process before it can answer: Linux ends a process at once at a signal
/// that kills it, and macOS takes the lower signals first, all of them below SIGUSR1. False when
/// the process ends first, or does not answer within `WITHIN`.
fn answers(pid: u32, base: &Path) -> bool {
    let answer = base.with_extension("answer");
    let _ = fs::remove_file(&answer);
    let Some(id) = Pid::from_raw(i32::try_from(pid).unwrap_or(0)) else {
        return false;
    };
    let _ = rustix_process::kill_process(id, Signal::USR1);
    let until = std_time::Instant::now() + waits::WITHIN;
    while !answer.exists() && !gone(pid) && std_time::Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    answer.exists()
}

// SESSIONS-19 (S81-100): the end does not kill the group of a program that its waiter reaped: an
// unrelated process that has the same id now survives.
#[test]
fn the_end_kills_no_group_of_a_reaped_program() {
    let dir = folder("reaped-group");
    let (mut other, base) = stranger(&dir);
    let mut s = Sessions::default();
    s.stopped.push(stops::Stopped {
        pid: Some(other.id()),
        master: None,
        foreground: None,
        reaped: Arc::new(AtomicBool::new(true)),
    });
    s.finish(std_time::Instant::now());
    let survived = answers(other.id(), &base);
    let _ = other.kill();
    let _ = other.wait();
    assert!(
        survived,
        "the end killed a group that is not the program's any more"
    );
    let _ = fs::remove_dir_all(&dir);
}

// SESSIONS-19, C46 (S81-100, S81-82): a child that the program put out of the hang-up in its own
// group, as a server that a tool starts with `nohup`, survives the quit.
#[test]
fn a_nohup_child_of_the_program_survives_the_end() {
    let dir = folder("nohup-child");
    let (witness, base) = witness(&dir, "child");
    // The witness writes its pid after `nohup` set the hang-up aside and `sh` set its trap.
    let script = format!(
        "nohup sh {} {} >/dev/null 2>&1 & exec sleep 1000",
        witness.display(),
        base.display()
    );
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script(&script));
    let child = pid_in(&base.with_extension("pid"));
    s.finish(std_time::Instant::now() + Duration::from_secs(2));
    let survived = answers(child, &base);
    if let Some(pid) = Pid::from_raw(i32::try_from(child).unwrap_or(0)) {
        let _ = rustix_process::kill_process(pid, Signal::KILL);
    }
    assert!(survived, "the end killed the nohup child of the program");
    let _ = fs::remove_dir_all(&dir);
}

// SESSIONS-19, C46 (S81-110): a program that ignores the hang-up is killed at the end of the limit,
// and the kill does not reach the `nohup` child in its group.
#[test]
fn the_kill_of_a_program_spares_its_nohup_child() {
    let dir = folder("nohup-child-of-a-live-program");
    let (witness, base) = witness(&dir, "child");
    let script = format!(
        "trap '' HUP; nohup sh {} {} >/dev/null 2>&1 & exec sleep 1000",
        witness.display(),
        base.display()
    );
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script(&script));
    let child = pid_in(&base.with_extension("pid"));
    s.finish(std_time::Instant::now());
    let survived = answers(child, &base);
    if let Some(pid) = Pid::from_raw(i32::try_from(child).unwrap_or(0)) {
        let _ = rustix_process::kill_process(pid, Signal::KILL);
    }
    assert!(survived, "the kill of the program reached its nohup child");
    let _ = fs::remove_dir_all(&dir);
}

// SESSIONS-19 (S81-104): a foreground group that is in another session is no job of the terminal:
// the end does not kill it.
#[test]
fn the_end_kills_no_foreground_group_of_another_session() {
    let dir = folder("foreground-of-another-session");
    let (mut other, base) = stranger(&dir);
    let mut s = Sessions::default();
    let foreground = i32::try_from(other.id()).ok();
    s.stopped.push(stops::Stopped {
        pid: Some(std_process::id()),
        master: None,
        foreground,
        reaped: Arc::new(AtomicBool::new(true)),
    });
    s.finish(std_time::Instant::now());
    let survived = answers(other.id(), &base);
    let _ = other.kill();
    let _ = other.wait();
    assert!(survived, "the end killed a group of another session");
    let _ = fs::remove_dir_all(&dir);
}

// SESSIONS-19 (S81-81): a stop whose program and groups are all gone keeps no id: a later end does
// not kill a group that the system gave the same id again.
#[test]
fn a_stop_with_nothing_left_keeps_no_id() {
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script("exec sleep 1000"));
    s.stop_all();
    waits::wait_until("the waiter reaps the stopped program", || {
        s.stopped
            .iter()
            .all(|program| program.reaped.load(Ordering::SeqCst))
    });
    assert_eq!(s.stopped.len(), 1, "the stop waits for the end of the exit");
    s.stop_all();
    assert!(
        s.stopped.is_empty(),
        "the program and its group are gone: no id stays"
    );
}

// SESSIONS-19 (S81-100, B4B-5): the end kills the job in the foreground of the terminal of a stop
// that its waiter reaped, and not the pid of the program: the system can give it to another
// process, here a stranger in its own session that has the job. The shell has a terminal, as each
// program of zendo does: without one, a shell such as dash turns job control off and its job
// stays in the group of the shell (issue #70).
#[test]
fn the_end_kills_no_reaped_pid() {
    let dir = folder("reaped-pid");
    let job_file = dir.join("job.pid");
    let (witness, base) = witness(&dir, "leader");
    let pair = portable_pty::native_pty_system()
        .openpty(portable_pty::PtySize::default())
        .expect("a terminal of the test");
    let mut sh = portable_pty::CommandBuilder::new("sh");
    sh.args([
        "-c",
        &format!(
            "set -m; sleep 1000 & echo $! > {}; exec sh {} {}",
            job_file.display(),
            witness.display(),
            base.display()
        ),
    ]);
    let mut leader = pair.slave.spawn_command(sh).expect("a process of the test");
    let leader_pid = leader.process_id().expect("the pid of the shell");
    let job = i32::try_from(pid_in(&job_file)).unwrap();
    assert_eq!(
        pid_in(&base.with_extension("pid")),
        leader_pid,
        "the leader set its trap"
    );
    let mut s = Sessions::default();
    s.stopped.push(stops::Stopped {
        pid: Some(leader_pid),
        master: None,
        foreground: Some(job),
        reaped: Arc::new(AtomicBool::new(true)),
    });
    s.finish(std_time::Instant::now());
    let (survived, job_gone) = (
        answers(leader_pid, &base),
        killed(u32::try_from(job).unwrap()),
    );
    let _ = leader.kill();
    let _ = leader.wait();
    if let Some(pid) = Pid::from_raw(job) {
        let _ = rustix_process::kill_process(pid, Signal::KILL);
    }
    drop(pair);
    let _ = fs::remove_dir_all(&dir);
    assert!(job_gone, "the job in the foreground is killed");
    assert!(survived, "the end killed a pid that its waiter reaped");
}
