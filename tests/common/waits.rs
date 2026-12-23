//! The waits of the integration tests (AGENTS.md, Tests): a poll for another thread or process
//! with a deadline far above its normal time, whose failure names what it waited for, and the
//! three runs of a test of a bound on the time of a run. `src/testing/waits.rs` and
//! `src/testing.rs` have the same for the unit tests, which these tests cannot use.
use std::future::Future;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, thread};
use tokio::time;
use zendo::core::app::query;
use zendo::runtime::platform::Driver as App;

/// The deadline of a wait of a test for another thread or process: far above its time, also on a
/// loaded machine.
pub const WITHIN: Duration = Duration::from_secs(30);

/// Tries `attempt` each 10 ms until it gives `Ok`, at most `WITHIN`; the failure names `what` and
/// what the last try told.
pub fn wait_for<T>(what: &str, mut attempt: impl FnMut() -> Result<T, String>) -> T {
    let end = Instant::now() + WITHIN;
    loop {
        match attempt() {
            Ok(done) => return done,
            Err(told) => assert!(
                Instant::now() < end,
                "not within {WITHIN:?}: {what}\n{told}"
            ),
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// `wait_for` in a task: it awaits 10 ms between the tries, so that the other tasks of the runtime
/// of the test run.
pub async fn wait_for_async<T>(what: &str, mut attempt: impl FnMut() -> Result<T, String>) -> T {
    let end = Instant::now() + WITHIN;
    loop {
        match attempt() {
            Ok(done) => return done,
            Err(told) => assert!(
                Instant::now() < end,
                "not within {WITHIN:?}: {what}\n{told}"
            ),
        }
        time::sleep(Duration::from_millis(10)).await;
    }
}

/// Waits until `done` holds, trying again each 10 ms, at most `WITHIN`; the failure names `what`.
pub fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    wait_for(what, || if done() { Ok(()) } else { Err(String::new()) });
}

/// Ticks `a` until `done` holds, at most `WITHIN`: the screens of the terminals, the find service
/// and the board come with a tick. The failure names `what`.
pub fn tick_until(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |_| String::new());
}

/// `tick_until`, whose failure also shows what `tell` tells of the app then.
pub fn tick_until_told(
    a: &mut App,
    what: &str,
    done: impl Fn(&App) -> bool,
    tell: impl Fn(&App) -> String,
) {
    wait_for(what, || {
        if done(a) {
            return Ok(());
        }
        let told = tell(a);
        a.tick();
        Err(told)
    });
}

/// WHERE a test checks a bound on the time of a run, it runs the timed work at most three times
/// (AGENTS.md, Tests): `run` runs one after the other, and the first run within its bound counts.
/// Each run checks what does not hang on time itself, and returns what it found over the bound.
pub fn within_three_runs(mut run: impl FnMut() -> Result<(), String>) {
    let over: Vec<String> = (0..3).map_while(|_| run().err()).collect();
    assert!(over.len() < 3, "no run within its bound: {over:#?}");
}

/// `within_three_runs` for a run that awaits.
pub async fn within_three_runs_async<F: Future<Output = Result<(), String>>>(
    mut run: impl FnMut() -> F,
) {
    let mut over = Vec::new();
    for _ in 0..3 {
        match run().await {
            Ok(()) => return,
            Err(found) => over.push(found),
        }
    }
    panic!("no run within its bound: {over:#?}");
}

/// The error of a run over the bound `bound`, named `what`: none within it.
pub fn over(what: &str, took: Duration, bound: Duration) -> Result<(), String> {
    (took < bound)
        .then_some(())
        .ok_or_else(|| format!("{what}: {took:?}, the bound {bound:?}"))
}

/// The thread of the terminal of slot `n`, a session of `root` with the hooks of zendo, looks
/// again after now, and zendo has what it took: a hook reports *waits*, *idle*, *waits* and
/// *idle*, and the test waits until zendo has each word. A look sends its word before its
/// messages, and zendo can take the word alone; but the look of each word begins after the look
/// of the word before has ended. The look of the second word took each message that the session
/// wrote before this call, and sent it before the look of the third word sent that word: when
/// zendo has the third word, it has those messages (ASYNC-1). The fourth word leaves the session
/// reported idle.
pub fn looked_again(a: &mut App, root: &Path, n: usize) {
    use zendo::core::shared::session::State::{Idle, Waits};
    let state = root
        .join(".zendo/sessions")
        .join(format!("{}.state", n + 1));
    for (word, seen) in [
        ("waits", Waits),
        ("idle", Idle),
        ("waits", Waits),
        ("idle", Idle),
    ] {
        fs::write(&state, word).unwrap();
        tick_until(a, &format!("the hook word {word}"), |a| {
            query::agent(a).slot_state(n) == Some(seen)
        });
    }
}
