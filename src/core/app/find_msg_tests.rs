//! The find panel without an app (COMP-4).
use super::*;

fn opened(seed: &str) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: seed.into(), patterns: default_ids(), roots: vec!["/r".into()], plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), None) });
    (f, out)
}

// COMP-4, FIND-1, FIND-12, FIND-37, FIND-46: the panel walks the files and searches the query when
// it opens; a regular expression that does not compile keeps the last results; the close gives
// back the screen under it.
#[test]
fn the_find_panel_runs_by_its_messages() {
    let (mut f, out) = opened("parser");
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Walk { .. }), Out::Cmd(FindCmd::Search { ask: Ask::Text { .. }, .. }), Out::List]), "{out:?}");
    f.query.set("(");
    assert!(f.update(Msg::Regex).is_empty() && f.bad_regex, "the last results stay");
    f.update(Msg::Regex);
    assert!(!f.bad_regex);
    let out = f.update(Msg::Close);
    assert!(matches!(&out[..], [Out::Back, Out::Cmd(FindCmd::Stop { .. })]), "{out:?}");
}

// COMP-4, FIND-6, FIND-21, FIND-41: a mode step makes the list again; a file seen once is
// the most recent file once; `?` asks the worker nothing.
#[test]
fn the_find_panel_steps_and_tracks_the_recent_file() {
    let (mut f, _) = opened("? all notes");
    assert!(!f.running && f.update(Msg::Run).iter().any(|o| matches!(o, Out::Cmd(FindCmd::Stop { .. }))));
    assert!(matches!(&f.update(Msg::Mode { back: false })[..], [Out::List]) && f.mode != FindMode::Docs);
    assert!(matches!(&f.update(Msg::Seen("/r/a.md".into()))[..], [Out::Recent(_)]));
    assert!(f.update(Msg::Seen("/r/a.md".into())).is_empty(), "once");
}

// COMP-4, FIND-36, FIND-3: the matches of an older query go; the list keeps the row in range,
// asks once for the titles that it lacks, and the preview follows the row.
#[test]
fn the_find_panel_takes_the_answers_and_the_list() {
    let (mut f, _) = opened("parser");
    let old = Msg::Found { out: grep::Out::Hits { seq: 0, hits: vec![] }, open: true };
    assert!(f.update(old).is_empty(), "an older query");
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    assert!(f.update(Msg::Fit { width: 60, height: 30 }).is_empty(), "no row: no preview to ask for");
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec!["/r/a.md".into()] });
    assert!(matches!(&out[..], [Out::Titles(paths), Out::Preview { path, .. }] if paths.len() == 1 && path.ends_with("a.md")), "{out:?}");
    assert!(matches!(&f.update(Msg::Move { down: true })[..], [Out::Cancel(_), Out::Preview { path, .. }] if path.ends_with("b.md")));
    assert!(f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item("/r/b.md")], wanted: vec!["/r/a.md".into()] }).is_empty(), "asked once; the same row");
    // BUDGET-1: the preview is rendered for its size on the screen: a wider or a higher preview
    // is asked for again, a lower one has its rows already.
    assert!(f.update(Msg::Fit { width: 60, height: 20 }).is_empty(), "a lower preview");
    assert!(matches!(&f.update(Msg::Fit { width: 80, height: 20 })[..], [Out::Cancel(_), Out::Preview { path, size: (80, 20), .. }] if path.ends_with("b.md")), "another width");
    assert!(matches!(&f.update(Msg::Fit { width: 80, height: 40 })[..], [Out::Cancel(_), Out::Preview { size: (80, 40), .. }]), "a higher preview");
}

// TICKET-6, TICKET-7 (B4A-2): a new preview gives the cancel of the read of the one that waits,
// and the close of the panel gives the cancel of the read that still waits; a read that came
// needs none.
#[test]
fn a_new_preview_and_the_close_cancel_the_read_that_waits() {
    let (mut f, _) = opened("parser");
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    f.update(Msg::Fit { width: 60, height: 30 });
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![] });
    let Some(Out::Preview { ticket: first, .. }) = out.last() else { panic!("{out:?}") };
    let first = *first;
    let out = f.update(Msg::Move { down: true });
    let [Out::Cancel(cancelled), Out::Preview { ticket: second, .. }] = &out[..] else { panic!("{out:?}") };
    assert_eq!(*cancelled, first, "the read of the replaced preview is cancelled");
    let second = *second;
    let out = f.update(Msg::Close);
    assert!(out.iter().any(|o| matches!(o, Out::Cancel(t) if *t == second)), "the close cancels the read that waits: {out:?}");
    let (mut f, _) = opened("parser");
    f.update(Msg::Fit { width: 60, height: 30 });
    let out = f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md")], wanted: vec![] });
    let Some(Out::Preview { ticket, .. }) = out.last() else { panic!("{out:?}") };
    f.update(Msg::PreviewRead { ticket: *ticket, note: None, kept: None });
    assert!(!f.update(Msg::Close).iter().any(|o| matches!(o, Out::Cancel(_))), "a read that came needs no cancel");
}

// COMP-4, FIND-36, FIND-39: the files of a walk count only while the panel is open, and titles
// that come while it is closed make no list; the close forgets the titles, so the next open asks
// again.
#[test]
fn the_find_panel_takes_answers_only_while_open() {
    let (mut f, _) = opened("parser");
    assert!(f.update(Msg::Found { out: grep::Out::Files { open: 1, files: vec!["/r/a.md".into()] }, open: false }).is_empty());
    assert!(f.walking(true), "the walk of a closed panel does not count");
    assert!(f.update(Msg::Titles { metas: vec![("/r/a.md".into(), "A".into(), true)], open: false }).is_empty());
    let item = FindItem { path: "/r/a.md".into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item.clone()], wanted: vec!["/r/a.md".into()] });
    f.update(Msg::Close);
    let (mut f2, _) = (f, ());
    f2.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec![], plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), None) });
    let again = f2.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item], wanted: vec!["/r/a.md".into()] });
    assert!(again.iter().any(|o| matches!(o, Out::Titles(_))), "asked again after the close: {again:?}");
}

// FIND-39, FIND-57: the answers of the walk of an earlier open of the panel do not count.
#[test]
fn an_older_walk_does_not_count() {
    let (mut f, _) = opened("");
    f.update(Msg::Close);
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec!["/r".into()], plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), None) });
    let old = f.update(Msg::Found { out: grep::Out::Files { open: 1, files: vec!["/r/old.md".into()] }, open: true });
    assert!(old.is_empty() && f.files().is_none(), "the files of the first open");
    f.update(Msg::Found { out: grep::Out::Files { open: 2, files: vec!["/r/new.md".into()] }, open: true });
    assert_eq!(f.files(), Some(&[std::path::PathBuf::from("/r/new.md")][..]));
}


// FIND-59, FIND-60: an open takes the order of the rules that it knows, then of the rules of its
// walk, unless the user switched it in this open; a switch runs the search again from the first
// row; the next open takes the order of the rules again.
#[test]
fn the_order_comes_with_the_rules_of_the_open() {
    use crate::docs::find_rules::{FindRules, Order};
    let dir = || Box::new(FindRules::of(&toml::from_str("sort = \"dir\"").unwrap()));
    let (mut f, _) = opened("zebra");
    assert_eq!(f.order(), Order::Rank);
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: dir() }, open: true });
    assert_eq!(f.order(), Order::Dir, "the rules of this open");
    f.sel = 1;
    let out = f.update(Msg::Sort);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { .. }), Out::List]), "{out:?}");
    assert_eq!((f.sel, f.order()), (0, Order::Rank));
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: dir() }, open: true });
    assert_eq!(f.order(), Order::Rank, "the switch of the user stays in this open");
    f.update(Msg::Close);
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec!["/r".into()], plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), None) });
    assert_eq!(f.order(), Order::Dir, "the next open");
}

// FIND-60: the rules of this open that change the order select the first row; the rules of an older
// open leave the order alone.
#[test]
fn only_the_rules_of_this_open_change_the_order() {
    use crate::docs::find_rules::{FindRules, Order};
    let dir = || Box::new(FindRules::of(&toml::from_str("sort = \"dir\"").unwrap()));
    let (mut f, _) = opened("zebra");
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened - 1, rules: dir() }, open: true });
    assert_eq!(f.order(), Order::Rank, "an older open");
    f.sel = 1;
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: dir() }, open: true });
    assert_eq!((f.order(), f.sel), (Order::Dir, 0), "this open: the first row");
}

// FIND-59, FIND-46: while the expression of `[.*]` does not compile, the order switches and the
// first row is selected, but the list is not made again, so the results of the last valid query
// stay; the next valid expression searches in the new order.
#[test]
fn a_bad_regex_still_switches_the_order() {
    use crate::docs::find_rules::Order;
    let (mut f, _) = opened("con(");
    f.update(Msg::Regex);
    assert!(f.bad_regex);
    f.sel = 1;
    assert!(f.update(Msg::Sort).is_empty(), "no list, no search");
    assert_eq!((f.order(), f.sel), (Order::Dir, 0));
    f.query.set("con");
    let out = f.update(Msg::Run);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { .. }), Out::List]) && f.order() == Order::Dir, "{out:?}");
}

// FIND-63, FIND-70: the row that searches more stays selected when the titles make the list longer,
// so `enter` on it opens no file.
#[test]
fn the_more_row_stays_selected_when_the_list_grows() {
    let (mut f, _) = opened("zebra");
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    let cut = [false, true, false, true];
    f.update(Msg::Listed { counts: [0, 1, 0, 1], cut, items: vec![item("/r/a.md")], wanted: vec![] });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut, items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![] });
    assert!(f.on_more() && f.sel == 2, "the more row, not b.md");
}
