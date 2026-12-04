use super::*;

// ASIDE-7: `/side` and `/btw` are commands of zendo with an optional question.
#[test]
fn side_and_btw_are_commands_of_zendo() {
    assert_eq!(strip_side("/side what does it do?"), Some("what does it do?"));
    assert_eq!(strip_side("/btw why"), Some("why"));
    assert_eq!(strip_side("/side"), Some(""));
    assert_eq!(strip_side("/sidebar"), None);
    assert_eq!(strip_side("a /side b"), None);
}

// ASIDE-8, ASIDE-22: an agent session has at most 5 side chats; a new one shows.
#[test]
fn a_session_has_at_most_five_side_chats() {
    let mut s = Sides::default();
    let keys: Vec<String> = (0..MOST).map(|_| s.open(2).unwrap()).collect();
    assert_eq!(s.shown(2), keys.last().map(String::as_str));
    assert_eq!(s.open(2), None);
    assert!(s.of(1).is_empty(), "the side chats belong to their session");
    assert!(keys.iter().all(|k| is_side(k)) && !is_side("(chat 2)"));
    assert_eq!(s.session_of(&keys[0]), Some(2));
}

// ASIDE-9: a side chat is named by its number, then by the first words of its first question.
#[test]
fn a_side_chat_is_named_by_its_first_question() {
    let mut s = Sides::default();
    let key = s.open(0).unwrap();
    let side = s.get_mut(&key).unwrap();
    assert_eq!(side.label(), "side 1");
    side.name_by("what does the parser do with tabs");
    side.name_by("another question");
    assert_eq!(side.label(), "side 1 what does the parser");
}

// ASIDE-11, ASIDE-19: the tabs go round with the thread first; a closed side chat shows the thread.
#[test]
fn the_tabs_go_round_and_a_close_shows_the_thread() {
    let mut s = Sides::default();
    let (a, b) = (s.open(1).unwrap(), s.open(1).unwrap());
    s.step(1, false);
    assert_eq!(s.shown(1), None, "after the last tab comes the thread");
    s.step(1, false);
    assert_eq!(s.shown(1), Some(a.as_str()));
    s.step(1, true);
    s.step(1, true);
    assert_eq!(s.shown(1), Some(b.as_str()));
    assert!(s.close(&b).is_some());
    assert_eq!(s.shown(1), None);
    assert_eq!(s.of(1).len(), 1);
    let c = s.open(1).unwrap();
    assert_ne!(c, b, "a key is not used twice");
}

// ASIDE-9: the number of a side chat is not used twice in its session.
#[test]
fn a_number_is_not_used_twice() {
    let mut s = Sides::default();
    let (a, _) = (s.open(0).unwrap(), s.open(0).unwrap());
    s.close(&a);
    let c = s.open(0).unwrap();
    let labels: Vec<String> = s.of(0).iter().map(Side::label).collect();
    assert_eq!(labels, ["side 2", "side 3"], "{c}");
}

// FORK-1, ASIDE-9, ASIDE-22: a fork is a tab by its id; a session has at most 5 forks beside its
// side chats; the forks stay when the side chats close.
#[test]
fn forks_are_tabs_by_their_ids_and_stay() {
    let mut s = Sides::default();
    let side = s.open(0).unwrap();
    let keys: Vec<String> = (0..MOST).map(|n| s.open_fork(0, crate::board::ids::fork(0, n), n == 0).unwrap()).collect();
    assert_eq!(keys[0], "(fork 0-0)");
    assert_eq!(fork_id(&keys[1]), Some(crate::board::ids::fork(0, 1)));
    assert_eq!(s.open_fork(0, crate::board::ids::fork(0, 9), false), None);
    assert!(s.open(0).is_some(), "side chats count apart");
    let fork = s.get_mut(&keys[0]).unwrap();
    fork.name_by("try the other parser");
    assert_eq!(fork.label(), "0-0 try the other parser");
    assert!(s.clear().contains(&side));
    assert_eq!(s.forks().count(), MOST);
    assert!(is_tab(&keys[0]) && is_tab(&side) && !is_tab("(chat)"));
}

// FORK-6: `/fork` is a command of zendo with an optional question.
#[test]
fn fork_is_a_command_of_zendo() {
    assert_eq!(strip_fork("/fork try it"), Some("try it"));
    assert_eq!(strip_fork("/fork"), Some(""));
    assert_eq!(strip_fork("/forked"), None);
}
