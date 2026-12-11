//! What the servers show on the tab row, and their wakes (NAV-4, LSP-15, LSP-16).
use super::super::tests::*;
use super::*;
use crate::lsp::client::Event;

// NAV-4: while the server of the active checkout reads the code, the tab row shows its name and
// its progress; a server of another checkout shows nothing, and only a reading server animates.
#[test]
fn the_tab_row_shows_the_progress_of_the_server_of_the_active_checkout() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust"]);
    assert_eq!(l.shows(), None);
    event(&mut l, &key(0, "rust"), Event::Ready { encoding: Default::default() }, 1);
    event(&mut l, &key(0, "rust"), reading(42), 2);
    let shows = l.shows().expect("the progress shows");
    assert_eq!((shows.text(at(3)), l.animates()), ("rust-analyzer 42%".to_string(), true));
    assert!(matches!(shows, Shows::Reading { since, .. } if since == at(2)));
    active(&mut l, 3, 1, &[]);
    assert_eq!((l.shows(), l.animates()), (None, false), "the checkout of another session");
}

// LSP-16: while a failed server of the active checkout waits, the tab row counts the seconds to
// its next start, and the model wakes at each new second and at the start.
#[test]
fn the_tab_row_counts_down_to_the_next_start() {
    let mut l = lsp();
    let k = key(0, "rust");
    active(&mut l, 0, 0, &["rust"]);
    event(&mut l, &k, failed(), 0);
    follow(&mut l, 0, 0);
    event(&mut l, &k, failed(), 10);
    let shows = l.shows().expect("the wait shows");
    assert_eq!(shows.text(at(10)), "rust-analyzer: starts again in 60 s");
    let later = at(27) + Duration::from_millis(500);
    assert_eq!(shows.text(later), "rust-analyzer: starts again in 43 s");
    assert_eq!(l.wake_at(later), Some(at(28)), "the next second");
    assert_eq!(l.wake_at(at(69) + Duration::from_millis(1)), Some(at(70)), "the start");
    assert!(!l.animates());
}

// LSP-15, LSP-16, NAV-40: the model wakes at the end of the wait for a first work, at the end of
// the wait of a request, for the next measure of the memory, and at the idle stop of a server of
// another checkout.
#[test]
fn the_model_wakes_for_a_request_and_for_an_idle_server() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust"]);
    assert_eq!(l.wake_at(at(0)), None, "nothing waits");
    ready(&mut l, &key(0, "rust"));
    assert_eq!(l.wake_at(at(1)), Some(at(0) + SETTLE), "the end of the wait for a first work (NAV-40)");
    follow(&mut l, 5, 0);
    l.update(Msg::Ask { kind: Kind::Hover, path: checkout(0).join("a.rs"), line: 0, column: 0, at: at(5) });
    assert_eq!(l.wake_at(at(6)), Some(at(35)));
    active(&mut l, 6, 1, &[]);
    assert_eq!(l.wake_at(at(7)), Some(at(35)));
    event(&mut l, &key(0, "rust"), Event::Answer { ticket: 1, answer: Answer::Hover(None) }, 8);
    assert_eq!(l.wake_at(at(9)), Some(at(6) + MEASURE_EVERY), "the next measure of the memory comes before the idle stop");
    l.update(Msg::Follow(seen(36, Some(1))));
    l.update(Msg::News(News::Memory(None), at(36)));
    l.update(Msg::Follow(seen(600, Some(1))));
    assert!(l.wake_at(at(600)).is_some_and(|w| w <= at(5) + IDLE), "the idle stop of checkout 0 wakes the model at the latest");
}

// NAV-24, NAV-35: the wait of a request names the server of its file: while the server of `toy`
// indexes, a request on a file of rust says nothing of a wait, and one on a file of toy does.
#[test]
fn the_wait_names_the_server_of_the_file() {
    let mut l = lsp();
    active(&mut l, 0, 0, &["rust", "toy"]);
    let (rust, toy) = (key(0, "rust"), key(0, "toy"));
    event(&mut l, &rust, Event::Ready { encoding: Default::default() }, 1);
    event(&mut l, &toy, Event::Ready { encoding: Default::default() }, 1);
    event(&mut l, &toy, reading(42), 2);
    assert_eq!(l.indexing_of(&checkout(0).join("src/main.rs")), None, "the server of rust does not index");
    assert_eq!(l.indexing_of(&checkout(0).join("a.toy")), Some("rust-analyzer".to_string()), "the server of toy, whose program is named so");
    assert_eq!(l.indexing_of(&checkout(0).join("a.md")), None, "no server");
}
