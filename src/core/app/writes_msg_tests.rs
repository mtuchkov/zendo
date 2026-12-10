//! The writes and the undo history without an app (COMP-4).
use super::*;

// COMP-4: a write starts with the text that the model knew; a step waits for
// it and goes on when the write is done; a change outside merges with the text that waits.
#[test]
fn the_writes_change_by_their_messages() {
    let (mut w, path) = (Writes::default(), PathBuf::from("/r/a.md"));
    let ask = Msg::Ask { path: path.clone(), text: "mine".into(), known: Some("old".into()) };
    assert!(matches!(&w.update(ask)[..], [Out::Base(super::super::Base { text: Some(b), queued: false })] if b == "old"));
    assert!(matches!(&w.update(Msg::Then { path: path.clone(), step: AfterWrite::Undo })[..], [Out::Waits]));
    assert!(matches!(&w.update(Msg::Written { path: path.clone(), disk: "mine".into() })[..], [Out::Go(steps)] if steps == &[AfterWrite::Undo]));
    assert!(!w.waits(&path));
    // The texts of files end with a new line (S74-29).
    w.update(Msg::Ask { path: path.clone(), text: "mine\nmore\n".into(), known: Some("mine\n".into()) });
    assert!(matches!(&w.update(Msg::Outside { path: path.clone(), disk: "theirs\nmine\n".into() })[..], [Out::Merged(_)]));
}
