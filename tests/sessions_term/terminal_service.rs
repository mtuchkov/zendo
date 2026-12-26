//! The terminals as a service, with a real shell: what wakes the loop, the prompt and the end of a
//! shell, and the end of a command in the foreground (ADR 0049, Tests: a test that starts a program
//! is in the root `tests/`).
use rustix::process as rustix_process;
use rustix::process::{Pid, Signal};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, thread, time as std_time};
use tokio::sync::Notify;
use tokio::time as tokio_time;
use zendo::core::shared::session::News;
use zendo::procs;
use zendo::session::Sessions;
use zendo::text::terminal::shell;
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

/// The pid that a program of the test wrote to `file`, when it is there.
fn pid_in(file: &Path) -> u32 {
    waits::wait_until(&format!("the pid in {}", file.display()), || {
        fs::read_to_string(file).is_ok_and(|t| !t.trim().is_empty())
    });
    fs::read_to_string(file).unwrap().trim().parse().unwrap()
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
