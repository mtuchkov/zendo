//! The find panel without an app (COMP-4).
use super::*;
use crate::core::app::files_field::FieldMsg;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn opened(seed: &str) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: seed.into(), patterns: default_ids(), roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: None });
    (f, out)
}

/// The query becomes `q`, as the user clears the field and pastes `q` (COMP-5).
fn type_query(f: &mut Find, q: &str) {
    let clear = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    f.update(Msg::Field(FieldMsg::Key { act: Some("clear"), key: clear }));
    f.update(Msg::Field(FieldMsg::Paste(q.into())));
}

/// The list has two rows, and the user selects the second one.
fn select_second(f: &mut Find) {
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
    f.update(Msg::Move { down: true });
    assert_eq!(f.sel, 1);
}

/// The user selects the row that searches more below the two rows of `paged`.
fn select_more(f: &mut Find) {
    f.update(Msg::Move { down: true });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
}

// COMP-4, FIND-1, FIND-12, FIND-37, FIND-46: the panel walks the files and searches the query when
// it opens; a regular expression that does not compile keeps the last results; the close gives
// back the screen under it.
#[test]
fn the_find_panel_runs_by_its_messages() {
    let (mut f, out) = opened("parser");
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Walk { .. }), Out::Cmd(FindCmd::Search { ask: Ask::Text { .. }, .. }), Out::List]), "{out:?}");
    type_query(&mut f, "(");
    assert!(f.update(Msg::Regex).is_empty() && f.bad_regex, "the last results stay");
    f.update(Msg::Regex);
    assert!(!f.bad_regex);
    let out = f.update(Msg::Close);
    assert!(matches!(&out[..], [Out::Back, Out::Cmd(FindCmd::Close { .. })]), "{out:?}");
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
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec!["/r/a.md".into()], last: None });
    assert!(matches!(&out[..], [Out::Titles(paths), Out::Preview { path, .. }] if paths.len() == 1 && path.ends_with("a.md")), "{out:?}");
    assert!(matches!(&f.update(Msg::Move { down: true })[..], [Out::Cancel(_), Out::Preview { path, .. }] if path.ends_with("b.md")));
    assert!(f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item("/r/b.md")], wanted: vec!["/r/a.md".into()], last: None }).is_empty(), "asked once; the same row");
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
    let out = f.update(Msg::Listed { counts: [2, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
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
    let out = f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item("/r/a.md")], wanted: vec![], last: None });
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
    assert!(f.update(Msg::Found { out: grep::Out::Files { open: 1, files: vec![std::path::PathBuf::from("/r/a.md")].into(), lower: vec!["a.md".into()] }, open: false }).is_empty());
    assert!(f.walking(true), "the walk of a closed panel does not count");
    assert!(f.update(Msg::Titles { metas: vec![("/r/a.md".into(), "A".into(), true)], open: false }).is_empty());
    let item = FindItem { path: "/r/a.md".into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    f.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item.clone()], wanted: vec!["/r/a.md".into()], last: None });
    f.update(Msg::Close);
    let (mut f2, _) = (f, ());
    f2.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: (vec![], vec![]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: None });
    let again = f2.update(Msg::Listed { counts: [1, 0, 0, 0], cut: [false; 4], items: vec![item], wanted: vec!["/r/a.md".into()], last: None });
    assert!(again.iter().any(|o| matches!(o, Out::Titles(_))), "asked again after the close: {again:?}");
}

fn symbol(name: &str, line: usize) -> crate::lsp::client::Symbol {
    let place = crate::lsp::client::Place { path: "/r/src/store.rs".into(), line, column: 4, text: format!("struct {name};") };
    crate::lsp::client::Symbol { kind: 'S', name: name.into(), container: "a::store".into(), place, item: None }
}

/// The panel that code opened in its Symbols tab `tab`, with the rows that the parent lists.
fn from_code(tab: Symbols) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: (vec![], vec![]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: Some(Box::new(tab)) });
    f.update(Msg::Listed { counts: [0; 4], cut: [false; 4], items: Vec::new(), wanted: Vec::new(), last: None });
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
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: (vec![], vec![]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: None });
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
    f.update(Msg::Listed { counts: [0; 4], cut: [false; 4], items: Vec::new(), wanted: Vec::new(), last: None });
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
    let items = (0..n).map(|i| FindItem { path: format!("/r/{i}.md").into(), title: String::new(), at: None, snippets: (0..snippets).map(snippet).collect(), path_hits: vec![] }).collect();
    f.update(Msg::Listed { counts: [n, 0, 0, 0], cut: [false; 4], items, wanted: Vec::new(), last: None });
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

// FIND-39, FIND-57: the answers of the walk of an earlier open of the panel do not count.
#[test]
fn an_older_walk_does_not_count() {
    let (mut f, _) = opened("");
    f.update(Msg::Close);
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: None });
    let old = f.update(Msg::Found { out: grep::Out::Files { open: 1, files: vec![std::path::PathBuf::from("/r/old.md")].into(), lower: vec!["old.md".into()] }, open: true });
    assert!(old.is_empty() && f.files().is_none(), "the files of the first open");
    f.update(Msg::Found { out: grep::Out::Files { open: 2, files: vec![std::path::PathBuf::from("/r/new.md")].into(), lower: vec!["new.md".into()] }, open: true });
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
    select_second(&mut f);
    let out = f.update(Msg::Sort);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { .. }), Out::List]), "{out:?}");
    assert_eq!((f.sel, f.order()), (0, Order::Rank));
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: dir() }, open: true });
    assert_eq!(f.order(), Order::Rank, "the switch of the user stays in this open");
    f.update(Msg::Close);
    f.update(Msg::Open { seed: String::new(), patterns: default_ids(), roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]), plugins: "/r/syntaxes".into(), settings: ("/r/zendo-config.toml".into(), Default::default()), symbols: None });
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
    select_second(&mut f);
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: dir() }, open: true });
    assert_eq!((f.order(), f.sel), (Order::Dir, 0), "this open: the first row");
}

// FIND-59, FIND-46: while the expression of `[.*]` does not compile, a switch of the order searches
// the last valid query again in the new order from the first row, so that the list shows its results
// and no match of the older search; the next valid expression searches in the new order.
#[test]
fn a_bad_regex_switches_the_order_with_the_last_valid_query() {
    use crate::docs::find_rules::Order;
    let (mut f, _) = opened("con");
    let old = f.seq;
    type_query(&mut f, "con(");
    assert!(f.update(Msg::Regex).is_empty() && f.bad_regex);
    select_second(&mut f);
    let out = f.update(Msg::Sort);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { ask: Ask::Text { query, regex: false }, dir: Some(_), .. }), Out::List] if query == "con"), "{out:?}");
    assert_eq!((f.order(), f.sel), (Order::Dir, 0));
    assert!(f.update(Msg::Found { out: grep::Out::Hits { seq: old, hits: vec![hit("/r/con.md", 1)] }, open: true }).is_empty(), "no match of the search before the switch");
    type_query(&mut f, "cons");
    let out = f.update(Msg::Run);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { dir: Some(_), .. }), Out::List]) && f.order() == Order::Dir, "{out:?}");
}

/// A match in the text of `path` with `count` hits.
fn hit(path: &str, count: usize) -> grep::Hit {
    grep::Hit { path: path.into(), count, exact: false, snippets: vec![] }
}

// FIND-36, FIND-61, FIND-67: the model matches the paths once for each query and walk, and sorts the
// matches in the text once when they come, each with its modes, so that a list reads no path again.
#[test]
fn the_matches_of_rank_are_made_once_for_the_query() {
    let (mut f, _) = opened("zebra");
    let files: Vec<std::path::PathBuf> = ["/r/a.md", "/r/docs/notes/n.md", "/r/docs/zebra.md", "/r/src/zebra.rs"].map(Into::into).to_vec();
    let lower = files.iter().map(|p| p.strip_prefix("/r").unwrap().display().to_string()).collect();
    f.update(Msg::Found { out: grep::Out::Files { open: f.opened, files: files.into(), lower }, open: true });
    let paths: Vec<(String, [Option<bool>; 3])> = f.path_matches().map(|(p, m)| (p.display().to_string(), m.modes)).collect();
    assert_eq!(paths, [("/r/docs/zebra.md".to_string(), [None, Some(true), None]), ("/r/src/zebra.rs".to_string(), [None, None, Some(false)])]);
    let hits = vec![hit("/r/a.md", 1), hit("/r/docs/zebra.md", 3), hit("/r/docs/notes/n.md", 5)];
    f.update(Msg::Found { out: grep::Out::Hits { seq: f.seq, hits }, open: true });
    let text: Vec<(String, bool, [Option<bool>; 3])> = f.text_matches().map(|(h, t)| (h.path.display().to_string(), t.by_path, t.modes)).collect();
    let want = [("/r/docs/notes/n.md", false, [Some(true), None, None]), ("/r/docs/zebra.md", true, [None, Some(true), None]), ("/r/a.md", false, [None, Some(true), None])];
    assert_eq!(text, want.map(|(p, b, m)| (p.to_string(), b, m)), "the most hits first");
    type_query(&mut f, "notes");
    f.update(Msg::Run);
    assert_eq!(f.path_matches().map(|(p, _)| p.display().to_string()).collect::<Vec<_>>(), ["/r/docs/notes/n.md"]);
    assert_eq!(f.text_matches().count(), 0, "the matches of the old query go");
}

// FIND-63, FIND-70: the row that searches more stays selected when the titles make the list longer,
// so `enter` on it opens no file.
#[test]
fn the_more_row_stays_selected_when_the_list_grows() {
    let (mut f, _) = opened("zebra");
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    let cut = [false, true, false, true];
    f.update(Msg::Listed { counts: [0, 1, 0, 1], cut, items: vec![item("/r/a.md")], wanted: vec![], last: None });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut, items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
    assert!(f.on_more() && f.sel == 2, "the more row, not b.md");
}

// FIND-62, FIND-65, FIND-66, FIND-75: in dir the search asks for a page of the mode in view; a page
// that is not the end gives `+` and the row that searches more, which asks for the next page; a mode
// with less than a page asks for the rest of its page.
#[test]
fn dir_asks_the_worker_for_pages() {
    use crate::docs::find_rules::FindRules;
    let (mut f, _) = opened("");
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: Box::new(FindRules::of(&toml::from_str("sort = \"dir\"\npage = 2").unwrap())) }, open: true });
    type_query(&mut f, "zebra");
    let out = f.update(Msg::Run);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { dir: Some(d), .. }), Out::List] if d.view == 1 && d.want == 2), "{out:?}");
    let page = grep::Out::Page { seq: f.seq, fill: None, from: 0, to: 3, paths: vec![], hits: vec![], end: false };
    assert!(matches!(&f.update(Msg::Found { out: page, open: true })[..], [Out::List]));
    assert_eq!(f.cut(), [true; 4], "+ after every count");
    let item = |p: &str| FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] };
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
    f.update(Msg::Move { down: true });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    let out = f.update(Msg::More);
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::More { view: 1, want: 2, place: 3, .. })]), "from the place of the last page: {out:?}");
    assert!(f.update(Msg::More).is_empty(), "one page at a time");
    let page = grep::Out::Page { seq: f.seq, fill: Some(f.fill), from: 3, to: 5, paths: vec![], hits: vec![], end: false };
    f.update(Msg::Found { out: page, open: true });
    f.update(Msg::Listed { counts: [0, 3, 0, 3], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md"), item("/r/c.md")], wanted: vec![], last: None });
    assert_eq!(f.sel, 2, "the first row of the new page");
    assert!(matches!(&f.update(Msg::Mode { back: false })[..], [Out::List]));
    let out = f.update(Msg::Listed { counts: [0, 3, 0, 3], cut: [false; 4], items: vec![], wanted: vec![], last: None });
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::More { view: 2, want: 2, place: 5, .. })]), "Code has no file: {out:?}");
}

/// A panel in dir with pages of 2 and the query `zebra`, whose first page came and was listed with
/// two rows of Docs, not at the end.
fn paged() -> Find {
    use crate::docs::find_rules::FindRules;
    let (mut f, _) = opened("");
    f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules: Box::new(FindRules::of(&toml::from_str("sort = \"dir\"\npage = 2").unwrap())) }, open: true });
    type_query(&mut f, "zebra");
    f.update(Msg::Run);
    f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: None, from: 0, to: 2, paths: vec![], hits: vec![], end: false }, open: true });
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
    f
}

fn item(p: &str) -> FindItem {
    FindItem { path: p.into(), title: String::new(), at: None, snippets: vec![], path_hits: vec![] }
}

// FIND-75, FIND-66, FIND-74, TICKET-1: a mode change while a page comes stops that page and fills
// the page of the new mode from the place where the last page ended; a page of the stopped one that
// the worker sent before the stop is dropped, so the search of the new mode goes on; the selection of
// the new mode does not take the place of the asked page.
#[test]
fn a_mode_change_while_a_page_comes_fills_the_new_mode() {
    let mut f = paged();
    select_more(&mut f);
    assert!(matches!(&f.update(Msg::More)[..], [Out::Cmd(FindCmd::More { fill: 0, place: 2, .. })]));
    let out = f.update(Msg::Mode { back: false });
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Halt { fill: 1 }), Out::List]), "the page of Docs stops: {out:?}");
    assert!(!f.running(), "no `…` for the stopped page");
    let out = f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false; 4], items: vec![], wanted: vec![], last: None });
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::More { view: 2, want: 2, fill: 1, place: 2, .. })]), "{out:?}");
    let late = f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: Some(0), from: 2, to: 3, paths: vec![], hits: vec![hit("/r/c.md", 1)], end: false }, open: true });
    assert!(late.is_empty() && f.running() && f.text_hits().is_empty(), "the late page of Docs is dropped, and Code still searches");
    f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: Some(1), from: 2, to: 6, paths: vec![], hits: vec![hit("/r/c.md", 1)], end: false }, open: true });
    assert!(!f.running() && f.text_hits().len() == 1, "the page of Code from the place");
    f.update(Msg::Listed { counts: [0, 4, 3, 7], cut: [false; 4], items: vec![item("/r/x.rs"), item("/r/y.rs"), item("/r/z.rs")], wanted: vec![], last: None });
    assert_eq!(f.sel, 0, "the first row of the new mode");
    assert!(f.update(Msg::Mode { back: false }).iter().all(|o| matches!(o, Out::List)), "no page comes: nothing to stop");
}

// FIND-66: the page that the user asked for selects its first row, also when a row of the list
// before it still waited for its title.
#[test]
fn a_page_selects_its_first_row_after_a_row_without_its_title() {
    let mut f = paged();
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false; 4], items: vec![item("/r/a.md")], wanted: vec!["/r/b.txt".into()], last: Some("/r/b.txt".into()) });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    f.update(Msg::More);
    f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: Some(f.fill), from: 2, to: 9, paths: vec![], hits: vec![], end: true }, open: true });
    f.update(Msg::Listed { counts: [0, 3, 0, 3], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.txt"), item("/r/c.md")], wanted: vec![], last: Some("/r/c.md".into()) });
    assert_eq!(f.sel, 2, "c.md, the first row of the new page, not b.txt");
}

// FIND-62: rules of this open with another `page` search again with that page, also in the same
// order.
#[test]
fn a_new_page_size_searches_again() {
    use crate::docs::find_rules::FindRules;
    let mut f = paged();
    let rules = Box::new(FindRules::of(&toml::from_str("sort = \"dir\"\npage = 5").unwrap()));
    let out = f.update(Msg::Found { out: grep::Out::Rules { open: f.opened, rules }, open: true });
    assert!(matches!(&out[..], [Out::Cmd(FindCmd::Search { dir: Some(d), .. }), Out::List] if d.want == 5), "{out:?}");
}

// FIND-65, FIND-46: the close forgets the pages, so the next open shows no `+` before its own
// pages; a switch of the order while the expression does not compile forgets them too.
#[test]
fn the_close_and_a_bad_regex_forget_the_pages() {
    let mut f = paged();
    assert!(f.more());
    f.update(Msg::Close);
    assert!(!f.more() && f.cut() == [false; 4], "no stale +");
    let mut f = paged();
    type_query(&mut f, "zeb(");
    f.update(Msg::Regex);
    assert!(f.bad_regex);
    f.update(Msg::Sort);
    f.update(Msg::Sort);
    assert!(!f.more() && f.dir_paths().is_empty(), "no stale pages");
}

// FIND-74, TICKET-1: the panel keeps the place where the last page of dir ended and asks for the next
// page from there; a page from another place is dropped, and the page from the place moves it.
#[test]
fn a_page_from_an_old_place_is_dropped() {
    let mut f = paged();
    select_more(&mut f);
    assert!(matches!(&f.update(Msg::More)[..], [Out::Cmd(FindCmd::More { place: 2, .. })]));
    let old = f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: Some(f.fill), from: 1, to: 4, paths: vec![], hits: vec![hit("/r/b.md", 1)], end: false }, open: true });
    assert!(old.is_empty() && f.running() && f.text_hits().is_empty(), "a page from an old place");
    let page = f.update(Msg::Found { out: grep::Out::Page { seq: f.seq, fill: Some(f.fill), from: 2, to: 4, paths: vec![], hits: vec![hit("/r/c.md", 1)], end: false }, open: true });
    assert!(matches!(&page[..], [Out::List]) && !f.running() && f.text_hits().len() == 1, "{page:?}");
    f.update(Msg::Listed { counts: [0, 3, 0, 3], cut: [false; 4], items: vec![item("/r/a.md"), item("/r/b.md"), item("/r/c.md")], wanted: vec![], last: Some("/r/c.md".into()) });
    f.update(Msg::Move { down: true });
    assert!(matches!(&f.update(Msg::More)[..], [Out::Cmd(FindCmd::More { place: 4, .. })]), "the next page from the new place");
}

/// The panel in rank with two rows in Docs, where a limit left out matches: the row that searches
/// more stands below them (FIND-63).
fn cut_in_rank() -> Find {
    let (mut f, _) = opened("parser");
    f.update(Msg::Listed { counts: [0, 2, 0, 2], cut: [false, true, false, true], items: vec![item("/r/a.md"), item("/r/b.md")], wanted: vec![], last: Some("/r/b.md".into()) });
    assert!(f.more());
    f
}

// FIND-63, FIND-78: a step of the wheel or a click reaches the row that searches more below the
// last row, and no row below it.
#[test]
fn a_step_reaches_the_row_that_searches_more() {
    let mut f = cut_in_rank();
    f.update(Msg::Step(2));
    assert!(f.on_more());
    f.update(Msg::Step(5));
    assert_eq!(f.sel, 2, "no row below the row that searches more");
}

// FIND-63, FIND-80: `PageDown` from the last row lands on the row that searches more.
#[test]
fn a_page_from_the_last_row_lands_on_the_row_that_searches_more() {
    let mut f = cut_in_rank();
    f.update(Msg::Move { down: true });
    assert_eq!(f.sel, 1);
    f.update(Msg::Page { down: true, rows: 10 });
    assert!(f.on_more());
}

// NAV-30, FIND-59: the key of the order does nothing in the Symbols tab, which has no order; in a
// mode that searches the text it switches the order.
#[test]
fn the_order_key_does_nothing_in_the_symbols_tab() {
    let (mut f, _) = from_code(Symbols::query(("/r/src/main.rs".into(), 0)));
    f.query.set("sto");
    f.update(Msg::Run);
    let order = f.order();
    assert!(f.update(Msg::Sort).is_empty(), "no search again");
    assert_eq!(f.order(), order);
    f.update(Msg::Mode { back: false });
    assert!(!f.update(Msg::Sort).is_empty());
    assert_ne!(f.order(), order);
}
