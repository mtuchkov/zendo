use super::{Duration, Here, Hover, Instant, Laid, Msg, Name, Out, PAUSE, Row};
use crate::core::shared::Focus;
use crate::core::shared::nav::{HoverView, Spot};
use std::path::PathBuf;
use zendo_test_support::testing;

fn here(doc: &str) -> Here {
    let spot = Spot {
        session: 0,
        doc: Some(PathBuf::from(doc)),
        writes: false,
        float: false,
        find: false,
        focus: Focus::Note,
        version: None,
    };
    Here {
        spot,
        scroll: 0,
        width: 80,
    }
}

/// The rows of a hover of `n` rows.
fn laid(n: usize) -> Option<Laid> {
    Some((vec![Row::default(); n], 10))
}

fn name(line: usize, from: usize, to: usize) -> Name {
    Name {
        line,
        from,
        to,
        row: line,
        x: from as u16,
    }
}

fn moved(h: &mut Hover, on: Option<Name>, now: Instant) -> Out {
    h.update(Msg::Moved {
        on: on.map(|n| {
            let c = n.from;
            (n, c)
        }),
        over: false,
        now,
        at: here("a.rs"),
    })
}

/// The hover of `name` shows: the pointer rested on it, and the server answered.
fn shown(h: &mut Hover, n: &Name, t0: Instant) {
    moved(h, Some(n.clone()), t0);
    assert_eq!(
        h.update(Msg::Due(t0 + PAUSE)),
        Out::Ask(n.clone(), (n.line, n.from), here("a.rs"))
    );
    h.update(Msg::Asked {
        name: n.clone(),
        pointer: true,
        at: here("a.rs"),
    });
    h.update(Msg::Answer(laid(10), here("a.rs")));
    assert!(h.view().shown.is_some());
}

// NAV-11: a pause of the pointer on a name asks its hover once the pause is over, and only once;
// a shorter pause asks nothing.
#[test]
fn a_pause_on_a_name_asks_its_hover_once() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    moved(&mut h, Some(store.clone()), t0);
    assert_eq!(h.due_at(), Some(t0 + PAUSE));
    assert_eq!(
        h.update(Msg::Due(t0 + Duration::from_millis(200))),
        Out::Done,
        "the pause is not over"
    );
    h.update(Msg::Moved {
        on: Some((store.clone(), 14)),
        over: false,
        now: t0 + Duration::from_millis(300),
        at: here("a.rs"),
    });
    assert_eq!(
        h.due_at(),
        Some(t0 + PAUSE),
        "a move inside the name keeps the pause"
    );
    assert_eq!(
        h.update(Msg::Due(t0 + PAUSE)),
        Out::Ask(store.clone(), (4, 12), here("a.rs")),
        "at the char of the pointer in the line of the name"
    );
    assert_eq!(h.update(Msg::Due(t0 + PAUSE * 2)), Out::Done, "asked once");
    assert_eq!(
        h.due_at(),
        None,
        "no timer while nothing waits for the time"
    );
}

// NAV-16: a move off the name before the answer cancels the request; its late answer shows
// nothing. A move to another name starts a new pause.
#[test]
fn an_answer_after_the_pointer_left_shows_nothing() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    moved(&mut h, Some(store.clone()), t0);
    h.update(Msg::Due(t0 + PAUSE));
    h.update(Msg::Asked {
        name: store.clone(),
        pointer: true,
        at: here("a.rs"),
    });
    assert_eq!(
        moved(&mut h, Some(name(4, 19, 22)), t0 + PAUSE),
        Out::Cancelled
    );
    h.update(Msg::Answer(laid(10), here("a.rs")));
    assert_eq!(h.view().shown, None);
    assert_eq!(
        h.due_at(),
        Some(t0 + PAUSE * 2),
        "the new name has its own pause"
    );
}

// NAV-14: the pointer keeps the hover on its name and on the hover; off both, the hover goes.
#[test]
fn the_hover_stays_while_the_pointer_is_on_the_name_or_on_the_hover() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    shown(&mut h, &store, t0);
    assert_eq!(
        h.view()
            .shown
            .map(|s| (s.row, s.x, s.width, s.rows.len(), s.scroll)),
        Some((4, 12, 10, 10, 0)),
        "under its name, from its first row"
    );
    h.update(Msg::Moved {
        on: None,
        over: true,
        now: t0 + PAUSE,
        at: here("a.rs"),
    });
    assert!(h.view().shown.is_some(), "the pointer is on the hover");
    moved(&mut h, Some(store.clone()), t0 + PAUSE);
    assert!(h.view().shown.is_some(), "the pointer is back on the name");
    assert_eq!(
        h.update(Msg::Due(t0 + PAUSE * 3)),
        Out::Done,
        "the hover of the name is not asked again"
    );
    moved(&mut h, None, t0 + PAUSE * 3);
    assert_eq!(
        h.view().shown,
        None,
        "the pointer left the name and the hover"
    );
}

// NAV-14: a key, a click or the wheel over the code closes the hover, ends the request that
// waits, and spends the pause: the pointer must move to ask again.
#[test]
fn a_key_closes_the_hover_and_spends_the_pause() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    shown(&mut h, &store, t0);
    assert_eq!(
        h.update(Msg::Close),
        Out::Closed { cancelled: false },
        "the hover that showed went"
    );
    assert_eq!((h.view().shown, h.busy()), (None, false));
    assert_eq!(h.update(Msg::Due(t0 + PAUSE * 4)), Out::Done);
    h.update(Msg::Asked {
        name: store.clone(),
        pointer: false,
        at: here("a.rs"),
    });
    assert_eq!(
        h.update(Msg::Close),
        Out::Cancelled,
        "the request that waits ends"
    );
    h.update(Msg::Answer(laid(10), here("a.rs")));
    assert_eq!(h.view().shown, None);
    assert_eq!(h.update(Msg::Close), Out::Done, "nothing to close");
    shown(&mut h, &name(5, 0, 3), t0 + PAUSE * 5);
    h.update(Msg::Asked {
        name: store,
        pointer: false,
        at: here("a.rs"),
    });
    assert_eq!(
        h.update(Msg::Close),
        Out::Closed { cancelled: true },
        "the hover went, and the request that waited ends"
    );
}

// NAV-12, NAV-14: the hover of the cursor stays when the pointer moves; it goes when the tab, the
// mode or the scroll changes.
#[test]
fn the_hover_of_the_cursor_goes_with_its_place() {
    let mut h = Hover::default();
    let store = name(4, 12, 17);
    h.update(Msg::Asked {
        name: store.clone(),
        pointer: false,
        at: here("a.rs"),
    });
    h.update(Msg::Answer(laid(10), here("a.rs")));
    moved(&mut h, None, testing::now());
    assert!(
        h.view().shown.is_some(),
        "a move of the pointer keeps the hover of the cursor"
    );
    assert_eq!(h.update(Msg::Follow(here("a.rs"))), Out::Done);
    assert!(h.view().shown.is_some());
    h.update(Msg::Follow(Here {
        scroll: 1,
        ..here("a.rs")
    }));
    assert_eq!(h.view().shown, None, "a scroll");
    h.update(Msg::Asked {
        name: store,
        pointer: false,
        at: here("a.rs"),
    });
    assert_eq!(
        h.update(Msg::Follow(here("b.rs"))),
        Out::Cancelled,
        "another tab"
    );
    let mut write = here("a.rs");
    write.spot.writes = true;
    h.update(Msg::Answer(laid(10), write));
    assert_eq!(
        h.view().shown,
        None,
        "an answer for another place shows nothing"
    );
}

// NAV-15: an answer with nothing to show shows nothing.
#[test]
fn an_empty_answer_shows_nothing() {
    let mut h = Hover::default();
    for rows in [None, laid(0)] {
        h.update(Msg::Asked {
            name: name(0, 0, 1),
            pointer: false,
            at: here("a.rs"),
        });
        h.update(Msg::Answer(rows, here("a.rs")));
        assert_eq!((h.view().shown, h.busy()), (None, false));
    }
}

// NAV-13: the wheel scrolls the hover within its rows.
#[test]
fn the_wheel_scrolls_the_hover_within_its_rows() {
    let mut h = Hover::default();
    assert_eq!(
        h.update(Msg::Scroll(1, 5)),
        Out::Done,
        "no hover takes the wheel"
    );
    shown(&mut h, &name(4, 12, 17), testing::now());
    assert_eq!(
        h.update(Msg::Scroll(-1, 5)),
        Out::Scrolled,
        "the hover takes the wheel"
    );
    assert_eq!(h.view().shown.map(|s| s.scroll), Some(0));
    h.update(Msg::Scroll(3, 5));
    h.update(Msg::Scroll(3, 5));
    assert_eq!(
        h.view().shown.map(|s| s.scroll),
        Some(5),
        "at most the last first row"
    );
    h.update(Msg::Scroll(-2, 5));
    assert_eq!(h.view().shown.map(|s| s.scroll), Some(3));
}

// NAV-14: a key before the end of a pause spends it: no timer waits, and the pause asks nothing.
#[test]
fn a_key_during_a_pause_spends_it() {
    let (mut h, t0) = (Hover::default(), testing::now());
    moved(&mut h, Some(name(4, 12, 17)), t0);
    assert_eq!(h.due_at(), Some(t0 + PAUSE));
    assert_eq!(h.update(Msg::Close), Out::Done);
    assert_eq!(h.due_at(), None);
    assert_eq!(h.update(Msg::Due(t0 + PAUSE)), Out::Done);
    assert!(h.idle() || !h.busy(), "nothing waits");
}

// NAV-11: the model is idle with no pause, no request and no hover; a spent pause is no idle
// model, as a move off its name ends it.
#[test]
fn a_spent_pause_is_not_idle_until_the_pointer_leaves_its_name() {
    let (mut h, t0) = (Hover::default(), testing::now());
    assert!(h.idle());
    moved(&mut h, Some(name(4, 12, 17)), t0);
    h.update(Msg::Close);
    assert!(!h.idle() && !h.busy());
    moved(&mut h, None, t0);
    assert!(h.idle());
}

// NAV-14, BUDGET-1: the hover asks where the user is only while it shows, waits for its answer, or
// counts a pause; with nothing to follow a step costs nothing.
#[test]
fn a_step_asks_where_the_user_is_only_while_the_hover_is_busy() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    assert_eq!(h.update(Msg::Step), Out::Done, "idle");
    moved(&mut h, Some(store.clone()), t0);
    assert_eq!(h.update(Msg::Step), Out::Locate, "a pause counts");
    h.update(Msg::Due(t0 + PAUSE));
    assert_eq!(
        h.update(Msg::Step),
        Out::Done,
        "a spent pause waits for nothing"
    );
    h.update(Msg::Asked {
        name: store.clone(),
        pointer: true,
        at: here("a.rs"),
    });
    assert_eq!(h.update(Msg::Step), Out::Locate, "a request waits");
    h.update(Msg::Answer(laid(10), here("a.rs")));
    assert_eq!(h.update(Msg::Step), Out::Locate, "a hover shows");
    h.update(Msg::Close);
    assert_eq!(h.update(Msg::Step), Out::Done, "closed");
}

// NAV-14, BUDGET-1: a move off the text with nothing to follow costs nothing; on the text, on the
// hover, or with something to follow, the hover asks where the user is.
#[test]
fn a_move_off_the_text_with_nothing_to_follow_costs_nothing() {
    let (mut h, t0) = (Hover::default(), testing::now());
    assert_eq!(
        h.update(Msg::Moving {
            text: false,
            over: false
        }),
        Out::Done
    );
    assert_eq!(
        h.update(Msg::Moving {
            text: true,
            over: false
        }),
        Out::Locate
    );
    assert_eq!(
        h.update(Msg::Moving {
            text: false,
            over: true
        }),
        Out::Locate
    );
    moved(&mut h, Some(name(4, 12, 17)), t0);
    h.update(Msg::Close);
    assert_eq!(
        h.update(Msg::Moving {
            text: false,
            over: false
        }),
        Out::Locate,
        "a spent pause ends with the move"
    );
    assert_eq!(
        h.update(Msg::Off {
            over: false,
            now: t0
        }),
        Out::Done
    );
    assert_eq!(
        h.update(Msg::Moving {
            text: false,
            over: false
        }),
        Out::Done
    );
}

// NAV-14: every path that drops the hover that showed tells it: a move off the name, a follow of
// another place, a close.
#[test]
fn each_path_that_drops_a_hover_tells_it() {
    let (mut h, t0) = (Hover::default(), testing::now());
    let store = name(4, 12, 17);
    shown(&mut h, &store, t0);
    assert_eq!(
        moved(&mut h, None, t0 + PAUSE),
        Out::Closed { cancelled: false },
        "a move off the name"
    );
    shown(&mut h, &store, t0);
    assert_eq!(
        h.update(Msg::Off {
            over: false,
            now: t0 + PAUSE
        }),
        Out::Closed { cancelled: false },
        "a move where the hover does not apply"
    );
    assert_eq!(h.view().shown, None);
    shown(&mut h, &store, t0);
    assert_eq!(
        h.update(Msg::Follow(Here {
            scroll: 1,
            ..here("a.rs")
        })),
        Out::Closed { cancelled: false },
        "a scroll"
    );
    shown(&mut h, &store, t0);
    h.update(Msg::Asked {
        name: store.clone(),
        pointer: true,
        at: here("a.rs"),
    });
    assert_eq!(
        h.update(Msg::Follow(here("b.rs"))),
        Out::Closed { cancelled: true },
        "another tab, with a request that waited"
    );
    assert_eq!(
        h.update(Msg::Follow(here("b.rs"))),
        Out::Done,
        "nothing was left"
    );
}

// NAV-11, NAV-13, VIEW-1: the view of the hover gives what the screen draws of it: the hover that
// shows, with its rows and its scroll, and none once it closes.
#[test]
fn the_view_gives_the_hover_that_shows() {
    let (mut h, t0) = (Hover::default(), testing::now());
    assert_eq!(h.view(), HoverView { shown: None });
    let n = name(2, 4, 9);
    shown(&mut h, &n, t0);
    let view = h.view();
    let drawn = view.shown.expect("the hover shows");
    assert_eq!((drawn.rows.len(), drawn.width, drawn.scroll), (10, 10, 0));
    h.update(Msg::Close);
    assert_eq!(h.view(), HoverView { shown: None });
}
