//! The background processes alone (COMP-4).
use super::*;

fn bg(pgid: u32, at: Instant) -> Bg {
    Bg { pgid, label: format!("job {pgid}"), started: at, key: "s0".into(), stopping: None }
}

// COMP-4, BG-1, BG-3, BG-4, BG-7: the list takes a new group once, says when it ended, signals a
// stop, and asks at the first quit; `esc` after the question leaves the processes running.
#[test]
fn the_background_runs_alone() {
    let (mut b, at) = (Background::default(), Instant::now());
    b.update(Msg::Scanned { found: vec![bg(7, at), bg(8, at)], procs: Vec::new(), exist: vec![7, 8], at });
    b.update(Msg::Scanned { found: vec![bg(7, at)], procs: Vec::new(), exist: vec![7, 8], at });
    assert_eq!(b.list.len(), 2, "a group comes once");
    let out = b.update(Msg::Scanned { found: Vec::new(), procs: Vec::new(), exist: vec![7], at });
    assert_eq!(out, [Out::Info { key: "s0".into(), text: "job 8 ended · 0 s".into() }]);
    assert_eq!(b.update(Msg::Stop { pgid: 7, at }), [Out::Signal { pgid: 7, force: false, label: "job 7".into() }]);
    // KEYMAP-11: the question names the key of `ok` that the parent gives, from the keymap.
    let asked = b.update(Msg::Quit { at, ok: Some("f9".into()) });
    assert_eq!(asked.last(), Some(&Out::MayQuit(false)), "the first quit asks");
    assert!(matches!(asked.first(), Some(Out::Flash(text)) if text.contains("quit again or f9 stops it") && !text.contains("enter")), "{asked:?}");
    assert_eq!(b.update(Msg::Answer { ok: false, esc: true, at }), [Out::Quit]);
    assert!(b.list.is_empty(), "esc leaves them running and out of the list");
}
