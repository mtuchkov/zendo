use super::{History, LastDoc, MAX_PLACES, Saved, Visit, Went};
use crate::core::docs::editing::tabs::saved;

/// A place in `path` with the cursor on the source line `line`, from 0.
fn at(path: &str, line: usize) -> LastDoc {
    LastDoc {
        path: path.into(),
        scroll: line.saturating_sub(3),
        row: line,
        col: 0,
        text: Some((line, 0)),
        ..LastDoc::default()
    }
}

/// The documents and the lines of the places, and the index of the current one.
fn shape(h: &History) -> (Vec<(String, usize)>, usize) {
    let (places, i) = h.places();
    (
        places
            .iter()
            .map(|v| (v.place.path.clone(), v.place.text.map_or(0, |t| t.0)))
            .collect(),
        i,
    )
}

fn list(items: &[(&str, usize)]) -> Vec<(String, usize)> {
    items.iter().map(|(p, l)| (p.to_string(), *l)).collect()
}

fn none(_: &str) -> bool {
    false
}

// HIST-2: a move adds the place that the user leaves and the place where the user lands; a move
// from the current document keeps one place for it, at the place where the user left it.
#[test]
fn a_move_adds_the_place_left_and_the_place_reached() {
    let mut h = History::default();
    h.moved(Some(at("notes/a.md", 4)), at("docs/b.md", 0), Some(1));
    assert_eq!(shape(&h), (list(&[("notes/a.md", 4), ("docs/b.md", 0)]), 1));
    h.moved(Some(at("docs/b.md", 9)), at("src/main.rs", 2), Some(3));
    assert_eq!(
        shape(&h),
        (
            list(&[("notes/a.md", 4), ("docs/b.md", 9), ("src/main.rs", 2)]),
            2
        )
    );
    assert_eq!(h.landing("src/main.rs"), Some(3));
    assert_eq!(
        h.landing("docs/b.md"),
        None,
        "only the current place has the button"
    );
}

// HIST-2: a change of tabs is no move: the next move from another document keeps the current
// place and adds the one that the user leaves after it.
#[test]
fn a_move_from_another_tab_keeps_the_current_place() {
    let mut h = History::default();
    h.moved(Some(at("a.md", 1)), at("b.md", 5), Some(6));
    h.moved(Some(at("c.md", 2)), at("d.md", 0), None);
    assert_eq!(
        shape(&h),
        (
            list(&[("a.md", 1), ("b.md", 5), ("c.md", 2), ("d.md", 0)]),
            3
        )
    );
}

// HIST-3: back and forward walk the places; back keeps the place where the user left the current
// one, so that forward comes back to it.
#[test]
fn back_and_forward_walk_the_places() {
    let mut h = History::default();
    h.moved(Some(at("a.md", 1)), at("b.md", 5), Some(6));
    let went = h.step(false, Some(&at("b.md", 8)), none);
    assert_eq!(went.to.map(|v| v.place), Some(at("a.md", 1)));
    assert_eq!(
        h.step(false, Some(&at("a.md", 1)), none),
        Went::default(),
        "nothing before the first place"
    );
    let went = h.step(true, Some(&at("a.md", 2)), none);
    assert_eq!(
        went.to.map(|v| v.place),
        Some(at("b.md", 8)),
        "where the user left it"
    );
    assert_eq!(
        h.step(true, None, none).to,
        None,
        "nothing after the last place"
    );
    assert_eq!(shape(&h).0[0], ("a.md".to_string(), 2));
}

// HIST-4: a move after a step back drops the places after the current one.
#[test]
fn a_move_after_back_drops_the_places_ahead() {
    let mut h = History::default();
    h.moved(Some(at("a.md", 1)), at("b.md", 0), None);
    h.moved(Some(at("b.md", 3)), at("c.md", 0), None);
    h.step(false, Some(&at("c.md", 0)), none);
    h.step(false, Some(&at("b.md", 3)), none);
    h.moved(Some(at("a.md", 1)), at("d.md", 7), Some(8));
    assert_eq!(shape(&h), (list(&[("a.md", 1), ("d.md", 7)]), 1));
    assert_eq!(h.step(true, None, none).to, None);
}

// HIST-6: the history keeps the last 100 places, and the state file keeps them with the current one.
#[test]
fn the_history_keeps_100_places_and_stays() {
    let mut h = History::default();
    for i in 0..80 {
        h.moved(
            Some(at(&format!("{i}.md"), 0)),
            at(&format!("{i}.md"), 9),
            Some(10),
        );
        h.moved(None, at(&format!("x{i}.md"), 0), None);
    }
    let (places, i) = h.places();
    assert_eq!((places.len(), i), (MAX_PLACES, MAX_PLACES - 1));
    assert_eq!(places.last().map(|v| v.place.path.as_str()), Some("x79.md"));
    h.step(false, None, none);
    let kept: History = (&h.saved()).into();
    assert_eq!(kept, h, "the history comes back as it was");
    let text = serde_json::to_string(&saved::Saved {
        history: h.saved(),
        ..Default::default()
    })
    .unwrap();
    let back: saved::Saved = serde_json::from_str(&text).unwrap();
    assert_eq!(History::from(&back.history), h, "through the state file");
    let old: saved::Saved = serde_json::from_str(r#"{"active": 0, "clock": 1}"#).unwrap();
    assert_eq!(
        History::from(&old.history),
        History::default(),
        "a state file of an older zendo has none"
    );
}

// HIST-7: a place whose document is gone is skipped, and its document is named once: its places go.
#[test]
fn a_gone_document_is_skipped_and_named_once() {
    let mut h = History::default();
    h.moved(Some(at("a.md", 1)), at("gone.md", 0), None);
    h.moved(Some(at("gone.md", 4)), at("c.md", 0), None);
    h.moved(Some(at("c.md", 2)), at("gone.md", 6), None);
    h.moved(Some(at("gone.md", 6)), at("d.md", 0), None);
    let gone = |p: &str| p == "gone.md";
    let went = h.step(false, Some(&at("d.md", 0)), gone);
    assert_eq!(
        (went.to.map(|v| v.place.path), went.gone),
        (Some("c.md".to_string()), vec!["gone.md".to_string()])
    );
    let went = h.step(false, None, gone);
    assert_eq!(
        (went.to.map(|v| v.place.path), went.gone),
        (Some("a.md".to_string()), Vec::new()),
        "said once"
    );
    assert_eq!(
        shape(&h)
            .0
            .iter()
            .map(|(p, _)| p.as_str())
            .collect::<Vec<_>>(),
        ["a.md", "c.md", "d.md"]
    );
    let went = h.step(true, None, gone);
    assert_eq!(went.to.map(|v| v.place.path), Some("c.md".to_string()));
}

// HIST-8: a rename or a move of a file, or of its folder, in zendo changes its places.
#[test]
fn a_rename_changes_the_places() {
    let mut h = History::default();
    h.moved(Some(at("docs/f/a.md", 1)), at("docs/fx/a.md", 0), None);
    h.moved(None, at("docs/f/a.md", 9), Some(10));
    h.rename("docs/f", "docs/g");
    assert_eq!(
        shape(&h)
            .0
            .iter()
            .map(|(p, _)| p.as_str())
            .collect::<Vec<_>>(),
        ["docs/g/a.md", "docs/fx/a.md", "docs/g/a.md"]
    );
    assert_eq!(h.landing("docs/g/a.md"), Some(10));
}

// JUMP-1, JUMP-4: after jumps inside a document, back goes one jump at a time, and the button stands
// at the line where the jump that is left landed; at the first place it is gone.
#[test]
fn the_button_follows_the_jumps_that_are_left() {
    let mut h = History::default();
    h.moved(Some(at("a.md", 4)), at("a.md", 45), Some(46));
    h.moved(Some(at("a.md", 47)), at("a.md", 2), Some(3));
    assert_eq!(h.landing("a.md"), Some(3));
    h.step(false, Some(&at("a.md", 2)), none);
    assert_eq!(h.landing("a.md"), Some(46));
    h.step(false, None, none);
    assert_eq!(h.landing("a.md"), None);
}

// HIST-7: the user stands on a place of a document that is gone: back and forward go past all its
// places to the first place whose document is there, in both directions.
#[test]
fn a_step_from_a_gone_document_reaches_the_next_place() {
    let gone = |p: &str| p == "g.md";
    let mut h = History::default();
    h.moved(Some(at("z.md", 1)), at("g.md", 0), None);
    h.moved(Some(at("g.md", 4)), at("g.md", 9), None);
    assert_eq!(
        shape(&h),
        (list(&[("z.md", 1), ("g.md", 4), ("g.md", 9)]), 2)
    );
    let went = h.step(false, None, gone);
    assert_eq!(
        (went.to.map(|v| v.place.path), went.gone),
        (Some("z.md".to_string()), vec!["g.md".to_string()])
    );
    assert_eq!(shape(&h), (list(&[("z.md", 1)]), 0));
    let mut h = History::default();
    h.moved(Some(at("g.md", 1)), at("g.md", 5), None);
    h.moved(Some(at("g.md", 6)), at("z.md", 0), None);
    h.step(false, None, none);
    h.step(false, None, none);
    assert_eq!(
        shape(&h),
        (list(&[("g.md", 1), ("g.md", 6), ("z.md", 0)]), 0)
    );
    let went = h.step(true, None, gone);
    assert_eq!(
        (went.to.map(|v| v.place.path), went.gone),
        (Some("z.md".to_string()), vec!["g.md".to_string()])
    );
    assert_eq!(shape(&h), (list(&[("z.md", 0)]), 0));
}

// HIST-6: a state file with more than 100 places keeps the last 100, and the current place stays
// the same place.
#[test]
fn a_long_saved_history_keeps_its_current_place() {
    let places: Vec<Visit> = (0..120)
        .map(|i| Visit {
            place: at(&format!("{i}.md"), 0),
            landed: None,
        })
        .collect();
    let h = History::from(&Saved { places, at: 110 });
    let (places, i) = h.places();
    assert_eq!(
        (places.len(), places[i].place.path.as_str()),
        (MAX_PLACES, "110.md")
    );
    let h = History::from(&Saved {
        places: (0..120)
            .map(|i| Visit {
                place: at(&format!("{i}.md"), 0),
                landed: None,
            })
            .collect(),
        at: 5,
    });
    assert_eq!(
        h.places().1,
        0,
        "a current place that went is the oldest that stays"
    );
}
