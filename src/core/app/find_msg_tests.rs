//! The find panel without an app (COMP-4).
use super::*;

fn opened(seed: &str) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: seed.into(), back: (Focus::Note, Some(7)), patterns: default_ids(), roots: vec!["/r".into()] });
    (f, out)
}

// COMP-4, FIND-1, FIND-12, FIND-37, FIND-46: the panel walks the files and searches the query when
// it opens; a regular expression that does not compile keeps the last results; the close gives
// back the screen under it.
#[test]
fn the_find_panel_runs_by_its_messages() {
    let (mut f, out) = opened("parser");
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Walk(_)), Out::Cmd(FindCmd::Search { ask: Ask::Text { .. }, .. }), Out::List]), "{out:?}");
    f.query.set("(");
    assert!(f.update(Msg::Regex).is_empty() && f.bad_regex, "the last results stay");
    f.update(Msg::Regex);
    assert!(!f.bad_regex);
    let out = f.update(Msg::Close);
    assert!(matches!(&out[..], [Out::Back { focus: Some(Focus::Note), view: Some(7) }, Out::Cmd(FindCmd::Stop { .. }), Out::Preview]), "{out:?}");
}

// COMP-4, FIND-4, FIND-6, FIND-21, FIND-41: a mode step makes the list again; a file seen once is
// the most recent file once; `?` asks the worker nothing.
#[test]
fn the_find_panel_steps_and_tracks_the_recent_file() {
    let (mut f, _) = opened("? all notes");
    assert!(!f.running && f.update(Msg::Run).iter().any(|o| matches!(o, Out::Cmd(FindCmd::Stop { .. }))));
    assert!(matches!(&f.update(Msg::Mode { back: false })[..], [Out::List]) && f.mode != FindMode::Docs);
    assert!(matches!(&f.update(Msg::Seen("/r/a.md".into()))[..], [Out::Recent(_)]));
    assert!(f.update(Msg::Seen("/r/a.md".into())).is_empty(), "once");
}
