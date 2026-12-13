use super::*;

/// The slots of a run in these tests: five sessions and five terminals.
const SLOTS: usize = 10;

/// The attention of a run with no config file.
fn attention() -> Attention {
    Attention::new(None, PathBuf::new(), SLOTS)
}

// ATTN-9: the config sets the sound; without the setting the sound is on.
#[test]
fn the_config_sets_the_sound() {
    let config = PathBuf::from("zendo-config.toml");
    let off = Attention::new(Some(false), config.clone(), SLOTS);
    assert!(!off.sound());
    assert_eq!(
        off.config(),
        &config,
        "the sound button saves the setting in this file (ATTN-8)"
    );
    assert!(Attention::new(None, config, SLOTS).sound());
}

// ATTN-2, ATTN-4: a blink keeps the time it started; `stop` ends it.
#[test]
fn a_blink_keeps_its_start() {
    let mut at = attention();
    let then = Instant::now() - std::time::Duration::from_secs(1);
    at.start(3, then);
    at.start(3, Instant::now());
    assert_eq!(
        at.since(3),
        Some(then),
        "a second end does not start the pulse again"
    );
    at.stop(3);
    assert_eq!(at.since(3), None);
    assert!(!at.blinking());
}

// COMP-4, ATTN-1, ATTN-2, ATTN-4, ATTN-8: the attention alone: an end that the user does not see
// blinks and calls; one that the user sees does nothing; the sound button saves the setting.
#[test]
fn the_attention_runs_alone() {
    let (mut at, now) = (attention(), Instant::now());
    assert_eq!(
        at.update(Msg::Ended {
            slot: 2,
            seen: true,
            at: now
        }),
        []
    );
    assert_eq!(
        at.update(Msg::Ended {
            slot: 2,
            seen: false,
            at: now
        }),
        [Out::Call]
    );
    assert!(at.since(2).is_some());
    at.update(Msg::Seen(vec![2]));
    assert!(!at.blinking());
    assert_eq!(
        at.update(Msg::ToggleSound),
        [Out::Save {
            config: PathBuf::new(),
            on: false
        }]
    );
    assert_eq!(
        at.update(Msg::Ended {
            slot: 1,
            seen: false,
            at: now
        }),
        [],
        "no call while silent"
    );
}

// COMP-4, COMP-6, ATTN-1, LOFI-13: a call that the music does not chime rings the bell: the
// attention counts it and asks the runtime for the bell with its own command.
#[test]
fn a_call_rings_the_bell_by_a_command() {
    let mut at = attention();
    assert_eq!(at.update(Msg::Ring), [Out::Do(Cmd::Ring)]);
    assert_eq!(at.update(Msg::Ring), [Out::Do(Cmd::Ring)]);
    assert_eq!(at.bells(), 2);
}

// ATTN-2, ATTN-4: each slot of the sessions and the terminals blinks on its own; the parent
// gives the count of these slots.
#[test]
fn each_slot_blinks_on_its_own() {
    let (mut at, now) = (attention(), Instant::now());
    at.update(Msg::Blink {
        slot: SLOTS - 1,
        at: now,
    });
    at.update(Msg::Blink { slot: 0, at: now });
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0, SLOTS - 1]);
    assert_eq!((at.since(SLOTS - 1), at.since(5)), (Some(now), None));
    at.update(Msg::Seen(vec![SLOTS - 1, SLOTS + 3]));
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0]);
}

// ATTN-1, ATTN-2: a slot past the sessions and the terminals, a fork, does not blink by its id:
// its end still calls the user, and the blink of a fork comes with its tab (ASIDE-20).
#[test]
fn a_slot_past_the_count_calls_and_does_not_blink() {
    let (mut at, now) = (attention(), Instant::now());
    let fork = SLOTS + 2;
    assert_eq!(
        at.update(Msg::Ended {
            slot: fork,
            seen: false,
            at: now
        }),
        [Out::Call]
    );
    at.update(Msg::Blink {
        slot: fork,
        at: now,
    });
    assert_eq!((at.since(fork), at.blinking()), (None, false));
}
