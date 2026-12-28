//! The rows after the items with no theme, and what fills their places at the draw (MODEL-7,
//! VIEW-8, KEYMAP-11).
use super::{Duration, Instant, Place, Thread, fill, queue, session, status};
use crate::core::shared::Outgoing;
use crate::core::shared::session as crate_session;
use zendo_test_support::testing;

fn at(t0: Instant, ms: u64) -> Option<Instant> {
    Some(t0 + Duration::from_millis(ms))
}

fn no_key(_: &str) -> Option<String> {
    None
}

// VIEW-8: the model keeps the start of a spinner and of the time of a turn, and the draw computes
// the phase, the seconds and the minutes with no news from its own time.
#[test]
fn a_place_shows_its_phase_at_the_time_of_the_draw() {
    let t0 = testing::now();
    let spin = |ms| fill(Place::Spin(t0), at(t0, ms), no_key);
    assert_eq!(
        [
            spin(0),
            spin(299),
            spin(300),
            spin(600),
            spin(900),
            spin(1200)
        ],
        ["·  ", "·  ", "·· ", "···", " ··", "·  "]
    );
    assert_eq!(fill(Place::Secs(t0), at(t0, 61_999), no_key), "61");
    // ACT-2: from 60 s on, in whole minutes that have passed.
    let quiet = |ms| fill(Place::Quiet(t0), at(t0, ms), no_key);
    assert_eq!(
        quiet(59_999),
        "",
        "no news for less than a minute says nothing"
    );
    assert_eq!(
        [quiet(60_000), quiet(119_999), quiet(125_000)],
        [
            " · no news for 1 min",
            " · no news for 1 min",
            " · no news for 2 min"
        ]
    );
    assert_eq!(
        fill(Place::Secs(t0 + Duration::from_secs(5)), Some(t0), no_key),
        "0",
        "a start after the draw is now"
    );
    assert_eq!(
        fill(Place::Spin(t0), None, no_key),
        "·  ",
        "no time: the start"
    );
}

// KEYMAP-11: the name of a key comes from the keymap of the draw, and a place with no key shows
// nothing.
#[test]
fn a_place_of_a_key_shows_the_key_of_the_keymap() {
    let key = |action: &str| (action == "handoff").then(|| "ctrl-o".to_string());
    assert_eq!(fill(Place::Key("handoff"), None, key), "ctrl-o");
    assert_eq!(fill(Place::Key("other"), None, key), "");
    let row = session("claude", crate_session::State::Idle, None, Some("handoff"))
        .with_places(|p| fill(p, None, key));
    assert_eq!(row.text, "claude is idle · ctrl-o shows it");
}

// MODEL-7, VIEW-8: each row of the turn that changes with the time is one row with places, so its
// count does not change with the time; the queue wraps at the width.
#[test]
fn the_rows_of_a_turn_keep_their_count_at_each_time() {
    let t0 = testing::now();
    let mut th = Thread::default();
    th.busy = Some(t0);
    let question = "a question that is longer than the width of the pane".to_string();
    th.queue.push(Outgoing {
        question,
        text: String::new(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
        instructions: None,
    });
    let status = status(&th, 80, t0).expect("a status row");
    assert_eq!(
        status.places.len(),
        3,
        "the spinner, the seconds and the minutes with no news"
    );
    for ms in [0, 999, 61_000, 3_600_000] {
        let filled = status.clone().with_places(|p| fill(p, at(t0, ms), no_key));
        assert!(
            filled.places.is_empty() && filled.text.contains(" thinking · "),
            "{}",
            filled.text
        );
    }
    assert!(queue(&th, 20).len() > 1, "the queue wraps at the width");
    assert!(status.text.contains("thinking ·  s"), "{}", status.text);
}
