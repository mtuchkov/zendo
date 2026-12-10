//! The terminals as a service: what wakes the loop.
use super::*;

/// A clean folder of the test `name`.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sessions-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// True when the terminals woke the loop within `wait`; a wake that came before counts too.
async fn woke(notify: &tokio::sync::Notify, wait: Duration) -> bool {
    tokio::time::timeout(wait, notify.notified()).await.is_ok()
}

// SUB-2, ASYNC-7: the output of a terminal wakes the loop only while the model watches its
// screen: a terminal that does not show prints without a wake, and its screen comes when the
// model watches it again.
#[tokio::test]
async fn only_a_watched_terminal_wakes_the_loop() {
    let dir = folder("wake");
    let mut s = Sessions::default();
    let n = shell(0);
    s.open_shell(0, &dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 40)).unwrap();
    s.write(n, b"echo first\r");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!woke(&s.notify, Duration::from_millis(200)).await, "a terminal that the model does not watch printed and woke the loop");
    s.watch(n, true);
    assert!(woke(&s.notify, Duration::from_millis(200)).await, "a new watch asks for a snapshot");
    s.write(n, b"echo second\r");
    assert!(woke(&s.notify, Duration::from_secs(5)).await, "a watched terminal printed");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let _ = woke(&s.notify, Duration::from_millis(10)).await;
    s.watch(n, false);
    s.write(n, b"echo third\r");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!woke(&s.notify, Duration::from_millis(200)).await, "the watch ended, and the output woke the loop");
    assert!(s.text(n).contains("third"), "the screen of the service still follows the output: {}", s.text(n));
    s.stop_all();
    let _ = std::fs::remove_dir_all(&dir);
}

/// The news of `s` after each wake of its changes, until `done` holds or `wait` passes.
async fn news_until(s: &mut Sessions, wait: Duration, done: impl Fn(&Sessions, &News) -> bool) -> bool {
    let end = tokio::time::Instant::now() + wait;
    loop {
        let news = s.news().unwrap_or_default();
        if done(s, &news) {
            return true;
        }
        if tokio::time::timeout_at(end, s.changed.notified()).await.is_err() {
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
    s.open_shell(1, &dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 60)).unwrap();
    s.put(1, "echo put-$((40+2))", true);
    assert!(news_until(&mut s, Duration::from_secs(10), |s, _| s.text(n).contains("put-42")).await, "the text went in: {}", s.text(n));
    s.write(n, b"exit\r");
    assert!(news_until(&mut s, Duration::from_secs(10), |_, news| news.ended == [n]).await, "the end came");
    assert!(!s.running(n));
    let _ = std::fs::remove_dir_all(&dir);
}

// ASYNC-1: a change of a terminal that is gone does not reach the terminal that took its slot.
#[tokio::test]
async fn a_change_of_a_gone_terminal_changes_nothing() {
    let dir = folder("gone");
    let mut s = Sessions::default();
    let n = shell(2);
    s.open_shell(2, &dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 60)).unwrap();
    let old = s.cli(n).map(Cli::id).unwrap_or_default() + 1000;
    s.to.send((old, Change::Ended)).unwrap();
    let news = s.news().unwrap_or_default();
    assert!(news.ended.is_empty() && s.running(n), "{news:?}");
    s.stop_all();
    let _ = std::fs::remove_dir_all(&dir);
}

/// The process `pid` is gone: no entry, or a zombie that its waiter reaps.
fn gone(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).map_or(true, |stat| stat.rsplit(')').next().is_some_and(|rest| rest.trim_start().starts_with('Z')))
}

/// A terminal whose shell ignores the hang-up and keeps a loop running; its pid.
async fn stubborn(s: &mut Sessions, dir: &std::path::Path, i: usize) -> u32 {
    s.open_shell(i, dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 60)).unwrap();
    s.write(shell(i), b"trap '' HUP; while :; do sleep 0.1; done\r");
    tokio::time::sleep(Duration::from_millis(300)).await;
    s.cli(shell(i)).and_then(Cli::pid).expect("a shell")
}

// SESSIONS-19, TERM-18 (S81-53): at the end of the exit, a program that ignores the hang-up does
// not outlive zendo: the end waits for the programs within its limit, and kills the ones left.
#[tokio::test]
async fn the_end_stops_a_program_that_ignores_the_hang_up() {
    let dir = folder("stubborn");
    let mut s = Sessions::default();
    let programs = [stubborn(&mut s, &dir, 3).await, stubborn(&mut s, &dir, 4).await];
    s.finish(std::time::Instant::now() + Duration::from_secs(5));
    assert!(programs.into_iter().all(gone), "the programs ended within the limit");
    let mut late = Sessions::default();
    let killed_late = stubborn(&mut late, &dir, 0).await;
    late.finish(std::time::Instant::now());
    // As zendo exits now: the kill comes before the grace of the waiter (200 ms) ends.
    let until = std::time::Instant::now() + Duration::from_millis(150);
    while !gone(killed_late) && std::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(gone(killed_late), "the end of the limit killed the program");
    let _ = std::fs::remove_dir_all(&dir);
}

// SESSIONS-19, TERM-18 (S81-70, S81-71): the end of the limit also kills the command that runs in
// the foreground of a terminal, in a group of its own, though its shell ended at the hang-up and
// the command ignores it.
#[tokio::test]
async fn the_end_kills_the_foreground_command_of_a_terminal() {
    let dir = folder("foreground");
    let mut s = Sessions::default();
    let pid_file = dir.join("job.pid");
    s.open_shell(2, &dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 60)).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let job = format!("sh -c 'echo $$ > {}; trap \"\" HUP; while :; do sleep 0.1; done'\r", pid_file.display());
    s.write(shell(2), job.as_bytes());
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&pid_file).map_or(true, |t| t.trim().is_empty()) && std::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let job: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    s.finish(std::time::Instant::now() + Duration::from_millis(500));
    let until = std::time::Instant::now() + Duration::from_millis(300);
    while !gone(job) && std::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let left = !gone(job);
    if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(job).unwrap_or(0)).filter(|_| left) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
    assert!(!left, "the foreground command of the terminal outlived the end");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A process of the test in a session and a group of its own, as a program of the system that is
/// no program of zendo; its pid.
fn stranger() -> std::process::Child {
    use std::os::unix::process::CommandExt;
    let mut sleep = std::process::Command::new("sleep");
    sleep.arg("1000");
    // SAFETY: `setsid` is async-signal-safe; the closure allocates nothing.
    unsafe {
        sleep.pre_exec(|| rustix::process::setsid().map(drop).map_err(std::io::Error::from));
    }
    sleep.spawn().expect("a process of the test")
}

/// True when the process `pid` ignores the hang-up, within 10 s: the pid file of a `nohup` child
/// is written at its fork, and `nohup` sets the hang-up aside only later. An end before that kills
/// the child, so a test waits for it (the bit of SIGHUP in `SigIgn` of its status).
fn ignores_the_hang_up(pid: u32) -> bool {
    let ignores = || {
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        status.lines().find_map(|line| line.strip_prefix("SigIgn:")).and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok()).is_some_and(|mask| mask & 1 == 1)
    };
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while !ignores() && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    ignores()
}

/// The process `pid` is there and not a zombie, after a moment for a kill to land.
fn alive(pid: u32) -> bool {
    std::thread::sleep(Duration::from_millis(150));
    !gone(pid)
}

// SESSIONS-19 (S81-100): the end does not kill the group of a program that its waiter reaped: an
// unrelated process that has the same id now survives.
#[test]
fn the_end_kills_no_group_of_a_reaped_program() {
    let mut other = stranger();
    let mut s = Sessions::default();
    s.stopped.push(stops::Stopped { pid: Some(other.id()), master: None, foreground: None, reaped: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)) });
    s.finish(std::time::Instant::now());
    let survived = alive(other.id());
    let _ = other.kill();
    let _ = other.wait();
    assert!(survived, "the end killed a group that is not the program's any more");
}

// SESSIONS-19, C46 (S81-100, S81-82): a child that the program put out of the hang-up in its own
// group, as a server that a tool starts with `nohup`, survives the quit.
#[test]
fn a_nohup_child_of_the_program_survives_the_end() {
    let dir = folder("nohup-child");
    let pid_file = dir.join("child.pid");
    let script = format!("nohup sleep 1000 >/dev/null 2>&1 & echo $! > {}; exec sleep 1000", pid_file.display());
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script(&script));
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&pid_file).map_or(true, |t| t.trim().is_empty()) && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    let child: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    assert!(ignores_the_hang_up(child), "nohup set its child out of the hang-up");
    s.finish(std::time::Instant::now() + Duration::from_secs(2));
    let survived = alive(child);
    if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(child).unwrap_or(0)) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
    assert!(survived, "the end killed the nohup child of the program");
    let _ = std::fs::remove_dir_all(&dir);
}

// SESSIONS-19, C46 (S81-110): a program that ignores the hang-up is killed at the end of the limit,
// and the kill does not reach the `nohup` child in its group.
#[test]
fn the_kill_of_a_program_spares_its_nohup_child() {
    let dir = folder("nohup-child-of-a-live-program");
    let pid_file = dir.join("child.pid");
    let script = format!("trap '' HUP; nohup sleep 1000 >/dev/null 2>&1 & echo $! > {}; exec sleep 1000", pid_file.display());
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script(&script));
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&pid_file).map_or(true, |t| t.trim().is_empty()) && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    let child: u32 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    assert!(ignores_the_hang_up(child), "nohup set its child out of the hang-up");
    s.finish(std::time::Instant::now());
    let survived = alive(child);
    if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(child).unwrap_or(0)) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
    assert!(survived, "the kill of the program reached its nohup child");
    let _ = std::fs::remove_dir_all(&dir);
}

// SESSIONS-19 (S81-104): a foreground group that is in another session is no job of the terminal:
// the end does not kill it.
#[test]
fn the_end_kills_no_foreground_group_of_another_session() {
    let mut other = stranger();
    let mut s = Sessions::default();
    let foreground = i32::try_from(other.id()).ok();
    s.stopped.push(stops::Stopped { pid: Some(std::process::id()), master: None, foreground, reaped: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)) });
    s.finish(std::time::Instant::now());
    let survived = alive(other.id());
    let _ = other.kill();
    let _ = other.wait();
    assert!(survived, "the end killed a group of another session");
}

// SESSIONS-19 (S81-81): a stop whose program and groups are all gone keeps no id: a later end does
// not kill a group that the system gave the same id again.
#[test]
fn a_stop_with_nothing_left_keeps_no_id() {
    let mut s = Sessions::default();
    s.slots[0] = Some(Cli::of_script("exec sleep 1000"));
    s.stop_all();
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while s.stopped.iter().any(|program| !program.reaped.load(std::sync::atomic::Ordering::SeqCst)) && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(s.stopped.len(), 1, "the stop waits for the end of the exit");
    s.stop_all();
    assert!(s.stopped.is_empty(), "the program and its group are gone: no id stays");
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
    let pair = portable_pty::native_pty_system().openpty(portable_pty::PtySize::default()).expect("a terminal of the test");
    let mut sh = portable_pty::CommandBuilder::new("/bin/sh");
    sh.args(["-c", &format!("set -m; sleep 1000 & echo $! > {}; exec sleep 1000", job_file.display())]);
    let mut leader = pair.slave.spawn_command(sh).expect("a process of the test");
    let leader_pid = leader.process_id().expect("the pid of the shell");
    let until = std::time::Instant::now() + Duration::from_secs(10);
    while std::fs::read_to_string(&job_file).map_or(true, |t| t.trim().is_empty()) && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    let job: i32 = std::fs::read_to_string(&job_file).unwrap().trim().parse().unwrap();
    let mut s = Sessions::default();
    s.stopped.push(stops::Stopped { pid: Some(leader_pid), master: None, foreground: Some(job), reaped: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)) });
    s.finish(std::time::Instant::now());
    let (survived, job_gone) = (alive(leader_pid), gone(u32::try_from(job).unwrap()));
    let _ = leader.kill();
    let _ = leader.wait();
    if let Some(pid) = rustix::process::Pid::from_raw(job) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
    drop(pair);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(job_gone, "the job in the foreground is killed");
    assert!(survived, "the end killed a pid that its waiter reaped");
}
