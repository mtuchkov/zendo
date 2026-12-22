//! The changes that a terminal tells by itself, with the times of the test (ASYNC-1, ASYNC-7).
use super::{Change, Duration, Instant, Look, Seen, State, Watch};
use crate::core::shared::session::output;

fn at(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

/// A look at `now` with the hook word `hook`, the busy flag and the result of a shell.
fn look(now: Instant, hook: Option<State>, busy: bool) -> Look {
    Look {
        now,
        hook,
        busy,
        result: None,
        wants_ready: false,
    }
}

/// The states that `changes` tell.
fn states(changes: &[Change]) -> Vec<State> {
    changes
        .iter()
        .filter_map(|c| {
            if let Change::Seen(seen) = c {
                Some(seen.state)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_quiet_session_becomes_idle_once() {
    // SESSIONS-17, ASYNC-1: a session that reported *works* and printed nothing for 3 s is idle:
    // the terminal tells it once, at the first look after the 3 s, and nothing at the other looks.
    let start = Instant::now();
    let mut watch = Watch::new(false, start);
    watch.printed(at(start, 100));
    assert!(
        watch
            .look(look(at(start, 200), Some(State::Works), false))
            .is_empty(),
        "works is what the start shows"
    );
    let told: Vec<Vec<State>> = (3..100)
        .map(|n| states(&watch.look(look(at(start, n * 100), None, false))))
        .collect();
    assert_eq!(
        told.iter().flatten().collect::<Vec<_>>(),
        [&State::Idle],
        "{told:?}"
    );
    assert_eq!(
        told.iter().position(|s| !s.is_empty()),
        Some(32 - 3),
        "idle at the first look after 3 s of quiet"
    );
}

#[test]
fn a_session_with_no_hook_is_idle_after_one_quiet_second() {
    // SESSIONS-17, CODEXCLI-3: with no hook, the state follows the output: works while it prints,
    // idle after 1 s of quiet, each change told once.
    let start = Instant::now();
    let mut watch = Watch::new(false, start);
    watch.printed(at(start, 100));
    assert!(states(&watch.look(look(at(start, 600), None, false))).is_empty());
    assert_eq!(
        states(&watch.look(look(at(start, 1200), None, false))),
        [State::Idle]
    );
    watch.printed(at(start, 1300));
    assert_eq!(
        states(&watch.look(look(at(start, 1350), None, false))),
        [State::Works]
    );
}

#[test]
fn a_hook_word_is_told_and_the_end_of_a_turn_once() {
    // ATTN-1, ATTN-6: a hook that reports *works* and then *waits* ends a turn: the terminal tells
    // the new state and the end once; the same word again tells nothing.
    let start = Instant::now();
    let mut watch = Watch::new(false, start);
    watch.printed(at(start, 10));
    drop(watch.look(look(at(start, 100), Some(State::Works), false)));
    let changes = watch.look(look(at(start, 200), Some(State::Waits), false));
    assert_eq!(states(&changes), [State::Waits]);
    assert_eq!(
        changes
            .iter()
            .filter(|c| matches!(c, Change::Finished))
            .count(),
        1
    );
    assert!(
        watch
            .look(look(at(start, 300), Some(State::Waits), false))
            .is_empty()
    );
}

#[test]
fn a_shell_tells_its_busy_state_and_the_end_of_a_command() {
    // ATTN-6, ASYNC-1: a shell that runs a command works and is busy; when it is free again, the
    // command ended: told once.
    let start = Instant::now();
    let mut watch = Watch::new(true, start);
    assert!(
        watch.look(look(at(start, 100), None, false)).is_empty(),
        "a free shell is idle, as at its start"
    );
    let busy = watch.look(look(at(start, 200), None, true));
    assert!(
        matches!(
            &busy[..],
            [Change::Seen(Seen {
                state: State::Works,
                busy: true,
                ..
            })]
        ),
        "{busy:?}"
    );
    assert!(watch.look(look(at(start, 300), None, true)).is_empty());
    let free = watch.look(look(at(start, 400), None, false));
    assert!(
        matches!(
            &free[..],
            [
                Change::Seen(Seen {
                    state: State::Idle,
                    busy: false,
                    ..
                }),
                Change::Finished
            ]
        ),
        "{free:?}"
    );
}

#[test]
fn the_ready_prompt_is_told_only_while_text_waits_for_it() {
    // TERM-1, TERM-21: the prompt of a shell is ready when it printed and was quiet for 150 ms, or
    // 3 s after the start: the terminal tells it only while text waits for it.
    let start = Instant::now();
    let mut watch = Watch::new(true, start);
    let ready = |watch: &mut Watch, ms: u64, wants_ready: bool| {
        watch
            .look(Look {
                wants_ready,
                ..look(at(start, ms), None, false)
            })
            .iter()
            .any(|c| matches!(c, Change::Ready))
    };
    assert!(!ready(&mut watch, 100, true), "no output yet");
    watch.printed(at(start, 200));
    assert!(!ready(&mut watch, 300, true), "100 ms of quiet");
    assert!(!ready(&mut watch, 400, false), "nothing waits");
    assert!(ready(&mut watch, 400, true));
    let mut silent = Watch::new(true, start);
    assert!(
        !ready(&mut silent, 2900, true) && ready(&mut silent, 3100, true),
        "3 s after the start"
    );
}

#[test]
fn a_new_result_is_told() {
    // TERM-23, TERM-30: the result of the command of a shell is told when it changes.
    let start = Instant::now();
    let mut watch = Watch::new(true, start);
    let output = output::Output {
        command: "ls".into(),
        exit: None,
        text: "a".into(),
        dropped: 0,
        done: false,
    };
    let changes = watch.look(Look {
        result: Some(output.clone()),
        ..look(at(start, 100), None, false)
    });
    assert!(
        matches!(&changes[..], [Change::Seen(Seen { result: Some(r), .. })] if *r == output),
        "{changes:?}"
    );
    assert!(
        watch
            .look(Look {
                result: Some(output),
                ..look(at(start, 200), None, false)
            })
            .is_empty()
    );
}
