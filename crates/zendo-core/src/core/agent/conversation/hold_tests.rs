//! The waiting view alone (COMP-4).
use super::{Duration, HOLD_AGAIN, Msg, Out, update};
use crate::core::shared::agent::Held;
use zendo_test_support::testing;

// COMP-4, HANDOFF-3 to HANDOFF-6: a second `ctrl-o` within 5 s stops the turn; its end starts
// Claude Code with the prompt to continue; a turn that does not stop in time starts it anyway.
#[test]
fn the_waiting_view_runs_alone() {
    let (mut hold, at) = (None, testing::now());
    update(&mut hold, Msg::Start { n: 2, at });
    assert_eq!(
        update(&mut hold, Msg::Again(at + Duration::from_secs(1))),
        [Out::Cancel(2)]
    );
    assert_eq!(update(&mut hold, Msg::TurnEnded(1)), [], "another session");
    assert_eq!(
        update(&mut hold, Msg::TurnEnded(2)),
        [Out::Start {
            n: 2,
            stopped: true
        }]
    );
    assert!(hold.is_none());
    update(&mut hold, Msg::Start { n: 0, at });
    update(&mut hold, Msg::Again(at));
    assert_eq!(
        update(
            &mut hold,
            Msg::Tick(at + HOLD_AGAIN + Duration::from_secs(1))
        ),
        [
            Out::Late(0),
            Out::Start {
                n: 0,
                stopped: true
            }
        ]
    );
}

// HANDOFF-1, HANDOFF-4, VIEW-1: the view of the waiting view gives what the screen draws of it: the
// session, the time of the last `ctrl-o`, and the time of the stop once the user stopped the turn.
#[test]
fn the_view_gives_the_session_and_the_times_of_the_hold() {
    let (mut hold, at) = (None, testing::now());
    update(&mut hold, Msg::Start { n: 3, at });
    let view = hold.map(|h| h.view());
    assert_eq!(
        view,
        Some(Held {
            n: 3,
            pressed: at,
            stopped: None
        })
    );
    let again = at + Duration::from_secs(1);
    update(&mut hold, Msg::Again(again));
    assert_eq!(hold.map(|h| h.view().stopped), Some(Some(again)));
}
