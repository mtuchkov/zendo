use super::{Attention, Msg, Out, PathBuf, SafeCmd};
use crate::text::session_ids as ids;
use std::time::Duration;
use zendo_test_support::testing;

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
    assert!(!off.view().sound);
    assert_eq!(
        off.config(),
        &config,
        "the sound button saves the setting in this file (ATTN-8)"
    );
    assert!(Attention::new(None, config, SLOTS).view().sound);
}

// ATTN-2, ATTN-4: a blink keeps the time it started; `stop` ends it.
#[test]
fn a_blink_keeps_its_start() {
    let mut at = attention();
    let then = testing::now() - Duration::from_secs(1);
    at.start(3, then);
    at.start(3, testing::now());
    assert_eq!(
        at.view().since(3),
        Some(then),
        "a second end does not start the pulse again"
    );
    at.stop(3);
    assert_eq!(at.view().since(3), None);
    assert!(!at.view().blinking());
}

// COMP-4, ATTN-1, ATTN-2, ATTN-4, ATTN-8: the attention alone: an end that the user does not see
// blinks and calls; one that the user sees does nothing; the sound button saves the setting.
#[test]
fn the_attention_runs_alone() {
    let (mut at, now) = (attention(), testing::now());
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
        [Out::Call, Out::LookAgain]
    );
    assert!(at.view().since(2).is_some());
    at.update(Msg::Seen(vec![2]));
    assert!(!at.view().blinking());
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
        [Out::LookAgain],
        "no call while silent; the blink starts"
    );
}

// COMP-4, COMP-6, ATTN-1, LOFI-13: a call that the music does not chime rings the bell: the
// attention counts it and asks the runtime for the bell with its own command.
#[test]
fn a_call_rings_the_bell_by_a_command() {
    let mut at = attention();
    assert_eq!(at.update(Msg::Ring), [Out::Safe(SafeCmd::Ring)]);
    assert_eq!(at.update(Msg::Ring), [Out::Safe(SafeCmd::Ring)]);
    assert_eq!(at.bells(), 2);
}

// ATTN-2, ATTN-4: each slot of the sessions and the terminals blinks on its own; the parent
// gives the count of these slots.
#[test]
fn each_slot_blinks_on_its_own() {
    let (mut at, now) = (attention(), testing::now());
    at.update(Msg::Blink {
        slot: SLOTS - 1,
        shown: false,
        at: now,
    });
    at.update(Msg::Blink {
        slot: 0,
        shown: false,
        at: now,
    });
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0, SLOTS - 1]);
    assert_eq!(
        (at.view().since(SLOTS - 1), at.view().since(5)),
        (Some(now), None)
    );
    at.update(Msg::Seen(vec![SLOTS - 1, SLOTS + 3]));
    assert_eq!(at.blinks().collect::<Vec<_>>(), [0]);
}

// ATTN-1, ATTN-2: a slot past the sessions and the terminals, a fork, does not blink by its id:
// its end still calls the user (a fork has no slot button; its tab shows it).
#[test]
fn a_slot_past_the_count_calls_and_does_not_blink() {
    let (mut at, now) = (attention(), testing::now());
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
        shown: false,
        at: now,
    });
    assert_eq!((at.view().since(fork), at.view().blinking()), (None, false));
}

// COMP-4, ATTN-13: the end of the turn of a fork that the user does not see blinks through the
// slot of its parent, not through a slot of its own: the fork blinks from its first end, the
// slots blink as before, and the fork stops when the parent says that the user sees it or that it
// closed. A parent past the slots gets no blink.
#[test]
fn a_fork_blinks_through_the_slot_of_its_parent() {
    let (mut at, now) = (attention(), testing::now());
    let fork = ids::fork(0, 0);
    let later = now + Duration::from_secs(1);
    assert_eq!(
        at.update(Msg::Fork {
            fork,
            parent: 0,
            seen: false,
            at: now
        }),
        [Out::LookAgain]
    );
    at.update(Msg::Fork {
        fork,
        parent: 0,
        seen: false,
        at: later,
    });
    assert_eq!(
        (at.view().fork_since(fork), at.view().forks_since(0)),
        (Some(now), Some(now))
    );
    assert_eq!(
        (
            at.view().forks_since(1),
            at.blinks().count(),
            at.view().blinking()
        ),
        (None, 0, true),
        "no slot of its own, and the screen moves"
    );
    at.update(Msg::Forks {
        seen: vec![fork],
        open: vec![fork],
    });
    assert_eq!(
        (at.view().fork_since(fork), at.view().blinking()),
        (None, false)
    );
    at.update(Msg::Fork {
        fork,
        parent: SLOTS,
        seen: false,
        at: now,
    });
    assert_eq!(
        (at.forks().count(), at.view().blinking()),
        (0, false),
        "no new slot"
    );
}

// COMP-4, ATTN-4, ATTN-13, seam 5: the attention decides which blinks end, with the facts of the
// screen that the root gives: a slot or a fork that the user sees, and a fork that closed; a fork
// that the user sees starts no blink.
#[test]
fn the_attention_ends_the_blinks_that_the_user_sees() {
    let (mut at, now) = (attention(), testing::now());
    let (a, b) = (ids::fork(0, 0), ids::fork(0, 1));
    let fork = |fork, seen| Msg::Fork {
        fork,
        parent: 0,
        seen,
        at: now,
    };
    at.update(fork(a, true));
    assert_eq!(at.forks().count(), 0, "a seen fork does not blink");
    at.update(Msg::Blink {
        slot: 1,
        shown: false,
        at: now,
    });
    at.update(Msg::Blink {
        slot: 2,
        shown: false,
        at: now,
    });
    at.update(fork(a, false));
    at.update(fork(b, false));
    at.update(Msg::Seen(vec![2, 3]));
    at.update(Msg::Forks {
        seen: vec![],
        open: vec![a],
    });
    assert_eq!(at.blinks().collect::<Vec<_>>(), [1], "the user sees 2");
    assert_eq!(at.forks().collect::<Vec<_>>(), [a], "b closed");
    at.update(Msg::Forks {
        seen: vec![a],
        open: vec![a],
    });
    assert_eq!(at.forks().count(), 0, "the user sees a");
}

// ATTN-4, ATTN-11, ATTN-13, seam 5: the attention decides with its own focus. Without the focus a
// slot or a fork on the screen blinks, and what the screen shows ends no blink; a fork that closed
// ends its blink. A blink that starts, and the focus that comes back, ask the parent to look again;
// with the focus, what the screen shows ends the blinks.
#[test]
fn the_attention_decides_with_its_own_focus() {
    let (mut at, now) = (attention(), testing::now());
    let (a, b) = (ids::fork(0, 0), ids::fork(0, 1));
    at.update(Msg::Focus(false));
    let ended = Msg::Ended {
        slot: 2,
        seen: true,
        at: now,
    };
    assert!(
        at.update(ended).contains(&Out::LookAgain),
        "unfocused, it blinks"
    );
    for fork in [a, b] {
        let msg = Msg::Fork {
            fork,
            parent: 0,
            seen: true,
            at: now,
        };
        assert_eq!(at.update(msg), [Out::LookAgain]);
    }
    at.update(Msg::Seen(vec![2]));
    at.update(Msg::Forks {
        seen: vec![a],
        open: vec![a],
    });
    assert_eq!(
        at.blinks().collect::<Vec<_>>(),
        [2],
        "no focus: the blink stays"
    );
    assert_eq!(at.forks().collect::<Vec<_>>(), [a], "b closed");
    assert_eq!(at.update(Msg::Focus(true)), [Out::LookAgain]);
    at.update(Msg::Seen(vec![2]));
    at.update(Msg::Forks {
        seen: vec![a],
        open: vec![a],
    });
    assert!(
        !at.view().blinking(),
        "with the focus, what the screen shows ends the blinks"
    );
    assert_eq!(
        at.update(Msg::Blink {
            slot: 3,
            shown: false,
            at: now
        }),
        [Out::LookAgain]
    );
}

// BOARD-2, ATTN-11, seam 5: a message of the board blinks a slot unless the user sees it: the
// screen shows it and the terminal has the focus, which the attention keeps itself.
#[test]
fn a_board_message_blinks_a_slot_that_the_user_does_not_see() {
    let (mut at, now) = (attention(), testing::now());
    let blink = |slot, shown| Msg::Blink {
        slot,
        shown,
        at: now,
    };
    assert_eq!(at.update(blink(1, true)), [], "the user sees it");
    assert_eq!(at.update(blink(2, false)), [Out::LookAgain]);
    at.update(Msg::Focus(false));
    assert_eq!(at.update(blink(1, true)), [Out::LookAgain], "no focus");
    assert_eq!(at.blinks().collect::<Vec<_>>(), [1, 2]);
}

// ATTN-2, ATTN-3, ATTN-8, ATTN-13, VIEW-1: the view of the attention gives what the screen draws of
// it: the sound, since when each slot blinks, since when each fork blinks and the first fork of a
// slot, and whether anything blinks.
#[test]
fn the_view_gives_the_sound_and_the_blinks() {
    let (mut at, now) = (attention(), testing::now());
    let fork = ids::fork(0, 0);
    let view = at.view();
    assert!(view.sound && !view.blinking() && view.since(2).is_none());
    at.update(Msg::Blink {
        slot: 2,
        shown: false,
        at: now,
    });
    let later = now + Duration::from_secs(1);
    at.update(Msg::Fork {
        fork,
        parent: 1,
        seen: false,
        at: later,
    });
    at.update(Msg::ToggleSound);
    let view = at.view();
    assert_eq!(
        (view.sound, view.since(2), view.since(3)),
        (false, Some(now), None)
    );
    assert_eq!(
        (
            view.fork_since(fork),
            view.forks_since(1),
            view.forks_since(0)
        ),
        (Some(later), Some(later), None)
    );
    assert!(view.blinking());
}
