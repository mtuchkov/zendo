use super::*;

// ATTN-9: the config sets the sound; without the setting the sound is on.
#[test]
fn the_config_sets_the_sound() {
    let config = PathBuf::from("zendo-config.toml");
    let off = Attention::new(Some(false), config.clone());
    assert!(!off.sound());
    assert_eq!(
        off.config(),
        &config,
        "the sound button saves the setting in this file (ATTN-8)"
    );
    assert!(Attention::new(None, config).sound());
}

// ATTN-2, ATTN-4: a blink keeps the time it started; `stop` ends it.
#[test]
fn a_blink_keeps_its_start() {
    let mut at = Attention::default();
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
    let (mut at, now) = (Attention::default(), Instant::now());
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
    let mut at = Attention::default();
    assert_eq!(at.update(Msg::Ring), [Out::Do(Cmd::Ring)]);
    assert_eq!(at.update(Msg::Ring), [Out::Do(Cmd::Ring)]);
    assert_eq!(at.bells(), 2);
}

// ATTN-2, ATTN-4: each slot blinks, the sessions and the terminals after them; the model does
// not name how many slots the run has.
#[test]
fn each_slot_blinks_on_its_own() {
    let (mut at, now) = (Attention::default(), Instant::now());
    at.update(Msg::Blink { slot: 9, at: now });
    at.update(Msg::Blink { slot: 0, at: now });
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0, 9]);
    assert_eq!(
        (at.since(9), at.since(5), at.since(40)),
        (Some(now), None, None)
    );
    at.update(Msg::Seen(vec![9, 40]));
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0]);
}
