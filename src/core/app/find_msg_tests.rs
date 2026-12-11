//! The find panel without an app (COMP-4).
use super::*;

fn opened(seed: &str) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: seed.into(), patterns: default_ids(), roots: vec!["/r".into()], symbols: None });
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
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![] };
    assert!(f.update(Msg::Fit { width: 60, height: 30 }).is_empty(), "no row: no preview to ask for");
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec!["/r/a.md".into()] });
    assert!(matches!(&out[..], [Out::Titles(paths), Out::Preview { path, .. }] if paths.len() == 1 && path.ends_with("a.md")), "{out:?}");
    assert!(matches!(&f.update(Msg::Move { down: true })[..], [Out::Cancel(_), Out::Preview { path, .. }] if path.ends_with("b.md")));
    assert!(f.update(Msg::Listed { counts: [1, 0, 0, 0], items: vec![item("/r/b.md")], wanted: vec!["/r/a.md".into()] }).is_empty(), "asked once; the same row");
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
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![] };
    f.update(Msg::Fit { width: 60, height: 30 });
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![] });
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
    let out = f.update(Msg::Listed { counts: [1, 0, 0, 0], items: vec![item("/r/a.md")], wanted: vec![] });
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
    assert!(f.update(Msg::Found { out: grep::Out::Files(vec!["/r/a.md".into()]), open: false }).is_empty());
    assert!(f.walking(true), "the walk of a closed panel does not count");
    assert!(f.update(Msg::Titles { metas: vec![("/r/a.md".into(), "A".into(), true)], open: false }).is_empty());
    let item = FindItem { path: "/r/a.md".into(), title: String::new(), at: None, snippets: vec![] };
    f.update(Msg::Listed { counts: [1, 0, 0, 0], items: vec![item.clone()], wanted: vec!["/r/a.md".into()] });
    f.update(Msg::Close);
    let (mut f2, _) = (f, ());
    f2.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec![], symbols: None });
    let again = f2.update(Msg::Listed { counts: [1, 0, 0, 0], items: vec![item], wanted: vec!["/r/a.md".into()] });
    assert!(again.iter().any(|o| matches!(o, Out::Titles(_))), "asked again after the close: {again:?}");
}

fn symbol(name: &str, line: usize) -> crate::lsp::client::Symbol {
    let place = crate::lsp::client::Place { path: "/r/src/store.rs".into(), line, column: 4, text: format!("struct {name};") };
    crate::lsp::client::Symbol { kind: 'S', name: name.into(), container: "a::store".into(), place, item: None }
}

/// The panel that code opened in its Symbols tab `tab`, with the rows that the parent lists.
fn from_code(tab: Symbols) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec![], symbols: Some(tab) });
    f.update(Msg::Listed { counts: [0; 4], items: Vec::new(), wanted: Vec::new() });
    (f, out)
}

// NAV-29, NAV-34, NAV-30: code opens the panel in its Symbols tab with its rows; `tab` goes through
// the modes that search the text and back, the tab stays until the panel closes, and the panel
// that opens next has its four modes only.
#[test]
fn the_symbols_tab_stays_until_the_panel_closes() {
    let (mut f, _) = from_code(Symbols::found("uses of Store".into(), vec![symbol("Store", 6), symbol("Store", 9)], ("/r/src/main.rs".into(), 0)));
    assert_eq!(f.mode(), FindMode::Symbols);
    let rows: Vec<(String, usize)> = f.items().iter().map(|i| (i.title.clone(), i.snippets[0].line)).collect();
    assert_eq!(rows, [("Store".to_string(), 6), ("Store".to_string(), 9)], "each row has its place");
    let mut seen = Vec::new();
    for _ in 0..5 {
        f.update(Msg::Mode { back: false });
        seen.push(f.mode());
    }
    assert_eq!(seen, [FindMode::All, FindMode::Notes, FindMode::Docs, FindMode::Code, FindMode::Symbols]);
    f.update(Msg::Mode { back: true });
    assert_eq!(f.mode(), FindMode::Code);
    f.update(Msg::Close);
    assert!(f.symbols().is_none(), "the tab goes when the panel closes");
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: vec![], symbols: None });
    assert_eq!((f.mode(), FindMode::order(f.symbols().is_some())), (FindMode::Docs, &FindMode::ALL[..]));
}

// NAV-29, NAV-37: the query of the symbols of the project asks the parent as it changes, once for
// each query; `[deps]` is off when the panel opens and asks again with the dependencies; a late
// answer of the symbols shows in the tab.
#[test]
fn the_query_of_the_symbols_asks_with_the_dependencies_on_demand() {
    let (mut f, out) = from_code(Symbols::query(("/r/src/main.rs".into(), 0)));
    let asked = |out: &[Out]| out.iter().find_map(|o| if let Out::Symbols(a) = o { Some((a.query.clone(), a.deps)) } else { None });
    assert_eq!(asked(&out), Some((String::new(), false)), "an empty query asks nothing of the server");
    f.query.set("sto");
    assert_eq!(asked(&f.update(Msg::Run)), Some(("sto".into(), false)));
    assert!(f.symbols().is_some_and(|s| s.waits() && !s.deps()));
    assert_eq!(asked(&f.update(Msg::Run)), None, "the same query asks once");
    f.update(Msg::Symbols(vec![symbol("Store", 0)]));
    assert_eq!(f.items().len(), 0, "the list is made by the parent");
    f.update(Msg::Listed { counts: [0; 4], items: Vec::new(), wanted: Vec::new() });
    assert_eq!(f.items().iter().map(|i| i.title.as_str()).collect::<Vec<_>>(), ["Store"]);
    f.update(Msg::Mode { back: false });
    assert_eq!((f.mode(), asked(&f.update(Msg::Deps))), (FindMode::All, None), "`[deps]` stands only in the Symbols tab");
    assert!(f.symbols().is_some_and(|s| !s.deps()));
    f.update(Msg::Mode { back: true });
    assert_eq!(asked(&f.update(Msg::Deps)), Some(("sto".into(), true)));
    f.update(Msg::Close);
    let (f, _) = from_code(Symbols::query(("/r/src/main.rs".into(), 0)));
    assert!(f.symbols().is_some_and(|s| !s.deps()), "off when the panel opens");
}

// NAV-29: the query line of the places that code found is no query: a change of the query asks
// nothing of the server.
#[test]
fn the_places_that_code_found_ask_nothing() {
    let (mut f, _) = from_code(Symbols::found("callers of open".into(), vec![symbol("a", 1)], ("/r/src/main.rs".into(), 0)));
    f.query.set("x");
    assert!(!f.update(Msg::Run).iter().any(|o| matches!(o, Out::Symbols(_))));
    assert!(!f.update(Msg::Deps).iter().any(|o| matches!(o, Out::Symbols(_))));
}

/// The panel with the list `items`, each with `snippets` lines of its snippet.
fn listed_with(n: usize, snippets: usize) -> Find {
    let (mut f, _) = opened("parser");
    let snippet = |line| grep::Snippet { line, text: String::new(), hits: Vec::new() };
    let items = (0..n).map(|i| FindItem { path: format!("/r/{i}.md").into(), title: String::new(), at: None, snippets: (0..snippets).map(snippet).collect() }).collect();
    f.update(Msg::Listed { counts: [n, 0, 0, 0], items, wanted: Vec::new() });
    f
}

// FIND-80, FIND-81: a page step moves by the results whose rows fit in the rows of the list: a
// result with two lines of its snippet takes three rows, so a page of 10 rows moves by three
// results; a result of one row moves by ten; at least one result, and within the list.
#[test]
fn a_page_counts_the_rows_of_each_result() {
    let mut f = listed_with(30, 2);
    f.update(Msg::Page { down: true, rows: 10 });
    assert_eq!(f.sel, 3, "three results of three rows");
    f.update(Msg::Page { down: true, rows: 10 });
    f.update(Msg::Page { down: false, rows: 10 });
    assert_eq!(f.sel, 3, "up as down");
    f.update(Msg::Page { down: true, rows: 2 });
    assert_eq!(f.sel, 4, "a result taller than the page: one step");
    let mut f = listed_with(30, 0);
    f.update(Msg::Page { down: true, rows: 10 });
    assert_eq!(f.sel, 10);
    f.update(Msg::Page { down: true, rows: 100 });
    assert_eq!(f.sel, 29, "within the list");
    f.update(Msg::Page { down: false, rows: 100 });
    assert_eq!(f.sel, 0);
}
