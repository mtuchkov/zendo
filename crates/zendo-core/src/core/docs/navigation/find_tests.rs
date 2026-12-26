//! The find panel without an app (COMP-4).
use super::{Cmd, Find, FindItem, FindMode, Msg, News, Out, PathBuf, WorkerCmd, default_ids};
use super::{mode, symbols};
use crate::core::shared::find_grep;
use crate::core::shared::find_grep::Ask;
use crate::core::shared::lsp::client;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::note::Note;
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::markdown;
use std::path;
use std::path::Path;
use zendo_test_support::testing;

fn opened(seed: &str) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let out = f.update(Msg::Open {
        seed: seed.into(),
        patterns: default_ids(),
        roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    (f, out)
}

/// The query becomes `q`, as the user clears the field and pastes `q` (COMP-5).
fn type_query(f: &mut Find, q: &str) {
    let clear = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    f.update(Msg::Key {
        act: Some("clear"),
        key: clear,
    });
    f.update(Msg::Paste(q.into()));
}

/// The list has two rows, and the user selects the second one.
fn select_second(f: &mut Find) {
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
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
    assert!(
        matches!(
            &out[..],
            [
                Out::Do(Cmd::Worker(WorkerCmd::Walk { .. })),
                Out::Do(Cmd::Worker(WorkerCmd::Search {
                    ask: Ask::Text { .. },
                    ..
                })),
                Out::List
            ]
        ),
        "{out:?}"
    );
    type_query(&mut f, "(");
    assert!(
        f.update(Msg::Regex).is_empty() && f.bad_regex,
        "the last results stay"
    );
    f.update(Msg::Regex);
    assert!(!f.bad_regex);
    let out = f.update(Msg::Close);
    assert!(
        matches!(
            &out[..],
            [Out::Back, Out::Do(Cmd::Worker(WorkerCmd::Close { .. }))]
        ),
        "{out:?}"
    );
}

// COMP-4, FIND-6, FIND-21, FIND-41: a mode step makes the list again; a file seen once is
// the most recent file once; `?` asks the worker nothing.
#[test]
fn the_find_panel_steps_and_tracks_the_recent_file() {
    let (mut f, _) = opened("? all notes");
    assert!(
        !f.running
            && f.update(Msg::Run)
                .iter()
                .any(|o| matches!(o, Out::Do(Cmd::Worker(WorkerCmd::Stop { .. }))))
    );
    assert!(
        matches!(&f.update(Msg::Mode { back: false })[..], [Out::List]) && f.mode != FindMode::Docs
    );
    assert!(matches!(
        &f.update(Msg::Seen("/r/a.md".into()))[..],
        [Out::Recent(_)]
    ));
    assert!(f.update(Msg::Seen("/r/a.md".into())).is_empty(), "once");
}

// COMP-4, FIND-36, FIND-3: the matches of an older query go; the list keeps the row in range,
// asks once for the titles that it lacks, and the preview follows the row.
#[test]
fn the_find_panel_takes_the_answers_and_the_list() {
    let (mut f, _) = opened("parser");
    let old = Msg::News(News::Found(find_grep::Out::Hits {
        seq: 0,
        hits: vec![],
    }));
    assert!(f.update(old).is_empty(), "an older query");
    assert!(
        f.update(Msg::Fit {
            width: 60,
            height: 30
        })
        .is_empty(),
        "no row: no preview to ask for"
    );
    let out = f.update(Msg::Listed {
        counts: [2, 0, 0, 0],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec!["/r/a.md".into()],
        last: None,
    });
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Titles { paths }), Out::Do(Cmd::Preview { path, .. })] if paths.len() == 1 && path.ends_with("a.md")),
        "{out:?}"
    );
    assert!(
        matches!(&f.update(Msg::Move { down: true })[..], [Out::Cancel(_), Out::Do(Cmd::Preview { path, .. })] if path.ends_with("b.md"))
    );
    assert!(
        f.update(Msg::Listed {
            counts: [1, 0, 0, 0],
            cut: [false; 4],
            items: vec![item("/r/b.md")],
            wanted: vec!["/r/a.md".into()],
            last: None
        })
        .is_empty(),
        "asked once; the same row"
    );
    // BUDGET-1: the preview is rendered for its size on the screen: a wider or a higher preview
    // is asked for again, a lower one has its rows already.
    assert!(
        f.update(Msg::Fit {
            width: 60,
            height: 20
        })
        .is_empty(),
        "a lower preview"
    );
    assert!(
        matches!(&f.update(Msg::Fit { width: 80, height: 20 })[..], [Out::Cancel(_), Out::Do(Cmd::Preview { path, width: 80, height: 20, .. })] if path.ends_with("b.md")),
        "another width"
    );
    assert!(
        matches!(
            &f.update(Msg::Fit {
                width: 80,
                height: 40
            })[..],
            [
                Out::Cancel(_),
                Out::Do(Cmd::Preview {
                    width: 80,
                    height: 40,
                    ..
                })
            ]
        ),
        "a higher preview"
    );
}

// TICKET-6, TICKET-7 (B4A-2): a new preview gives the cancel of the read of the one that waits,
// and the close of the panel gives the cancel of the read that still waits; a read that came
// needs none.
#[test]
fn a_new_preview_and_the_close_cancel_the_read_that_waits() {
    let (mut f, _) = opened("parser");
    let item = |p: &str| FindItem {
        path: p.into(),
        title: String::new(),
        at: None,
        snippets: vec![],
        path_hits: vec![],
    };
    f.update(Msg::Fit {
        width: 60,
        height: 30,
    });
    let out = f.update(Msg::Listed {
        counts: [2, 0, 0, 0],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
    let Some(Out::Do(Cmd::Preview { ticket: first, .. })) = out.last() else {
        panic!("{out:?}")
    };
    let first = *first;
    let out = f.update(Msg::Move { down: true });
    let [
        Out::Cancel(cancelled),
        Out::Do(Cmd::Preview { ticket: second, .. }),
    ] = &out[..]
    else {
        panic!("{out:?}")
    };
    assert_eq!(
        *cancelled, first,
        "the read of the replaced preview is cancelled"
    );
    let second = *second;
    let out = f.update(Msg::Close);
    assert!(
        out.iter()
            .any(|o| matches!(o, Out::Cancel(t) if *t == second)),
        "the close cancels the read that waits: {out:?}"
    );
    let (mut f, _) = opened("parser");
    f.update(Msg::Fit {
        width: 60,
        height: 30,
    });
    let out = f.update(Msg::Listed {
        counts: [1, 0, 0, 0],
        cut: [false; 4],
        items: vec![item("/r/a.md")],
        wanted: vec![],
        last: None,
    });
    let Some(Out::Do(Cmd::Preview { ticket, .. })) = out.last() else {
        panic!("{out:?}")
    };
    f.update(Msg::News(News::Preview {
        ticket: *ticket,
        note: None,
        kept: None,
    }));
    assert!(
        !f.update(Msg::Close)
            .iter()
            .any(|o| matches!(o, Out::Cancel(_))),
        "a read that came needs no cancel"
    );
}

// COMP-4, FIND-36, FIND-39: the files of a walk count only while the panel is open, and titles
// that come while it is closed make no list; the close forgets the titles, so the next open asks
// again.
#[test]
fn the_find_panel_takes_answers_only_while_open() {
    let (mut f, _) = opened("parser");
    let item = FindItem {
        path: "/r/a.md".into(),
        title: String::new(),
        at: None,
        snippets: vec![],
        path_hits: vec![],
    };
    f.update(Msg::Listed {
        counts: [1, 0, 0, 0],
        cut: [false; 4],
        items: vec![item.clone()],
        wanted: vec!["/r/a.md".into()],
        last: None,
    });
    f.update(Msg::Close);
    assert!(
        f.update(Msg::News(News::Found(find_grep::Out::Files {
            open: 1,
            files: vec![path::PathBuf::from("/r/a.md")],
            lower: vec!["a.md".into()]
        })))
        .is_empty()
    );
    assert!(
        f.files().is_none(),
        "the walk of a closed panel does not count"
    );
    assert!(
        f.update(Msg::News(News::Titles(vec![(
            "/r/a.md".into(),
            "A".into(),
            true
        )])))
        .is_empty()
    );
    let (mut f2, _) = (f, ());
    f2.update(Msg::Open {
        seed: String::new(),
        patterns: default_ids(),
        roots: (vec![], vec![]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    let again = f2.update(Msg::Listed {
        counts: [1, 0, 0, 0],
        cut: [false; 4],
        items: vec![item],
        wanted: vec!["/r/a.md".into()],
        last: None,
    });
    assert!(
        again
            .iter()
            .any(|o| matches!(o, Out::Do(Cmd::Titles { .. }))),
        "asked again after the close: {again:?}"
    );
}

fn symbol(name: &str, line: usize) -> Symbol {
    let place = client::Place {
        path: "/r/src/store.rs".into(),
        line,
        column: 4,
        text: format!("struct {name};"),
    };
    Symbol {
        kind: 'S',
        name: name.into(),
        container: "a::store".into(),
        place,
        item: None,
    }
}

/// The panel that code opened from `/r/src/main.rs` in its Symbols tab: the places `rows` under
/// `title`, or with no title the symbols of the project; with the rows of the list.
fn from_code(title: Option<&str>, rows: Vec<Symbol>) -> (Find, Vec<Out>) {
    let mut f = Find::default();
    let code = Some(Box::new((
        title.map(str::to_string),
        rows,
        "/r/src/main.rs".into(),
        0,
    )));
    let out = f.update(Msg::Open {
        seed: String::new(),
        patterns: default_ids(),
        roots: (vec![], vec![]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code,
    });
    f.update(Msg::Listed {
        counts: [0; 4],
        cut: [false; 4],
        items: Vec::new(),
        wanted: Vec::new(),
        last: None,
    });
    (f, out)
}

// NAV-29, NAV-34, NAV-30: code opens the panel in its Symbols tab with its rows; `tab` goes through
// the modes that search the text and back, the tab stays until the panel closes, and the panel
// that opens next has its four modes only.
#[test]
fn the_symbols_tab_stays_until_the_panel_closes() {
    let (mut f, _) = from_code(
        Some("uses of Store"),
        vec![symbol("Store", 6), symbol("Store", 9)],
    );
    assert_eq!(f.mode(), FindMode::Symbols);
    let rows: Vec<(String, usize)> = f
        .items()
        .iter()
        .map(|i| (i.title.clone(), i.snippets[0].line))
        .collect();
    assert_eq!(
        rows,
        [("Store".to_string(), 6), ("Store".to_string(), 9)],
        "each row has its place"
    );
    let mut seen = Vec::new();
    for _ in 0..5 {
        f.update(Msg::Mode { back: false });
        seen.push(f.mode());
    }
    assert_eq!(
        seen,
        [
            FindMode::All,
            FindMode::Notes,
            FindMode::Docs,
            FindMode::Code,
            FindMode::Symbols
        ]
    );
    f.update(Msg::Mode { back: true });
    assert_eq!(f.mode(), FindMode::Code);
    f.update(Msg::Close);
    assert!(f.symbols().is_none(), "the tab goes when the panel closes");
    f.update(Msg::Open {
        seed: String::new(),
        patterns: default_ids(),
        roots: (vec![], vec![]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    assert_eq!(
        (f.mode(), symbols::mode_order(f.symbols().is_some())),
        (FindMode::Docs, &mode::TEXT[..])
    );
}

// NAV-29, NAV-37: the query of the symbols of the project asks the parent as it changes, once for
// each query; `[deps]` is off when the panel opens and asks again with the dependencies; a late
// answer of the symbols shows in the tab.
#[test]
fn the_query_of_the_symbols_asks_with_the_dependencies_on_demand() {
    let (mut f, out) = from_code(None, Vec::new());
    let asked = |out: &[Out]| {
        out.iter().find_map(|o| {
            if let Out::Symbols { query, deps, .. } = o {
                Some((query.clone(), *deps))
            } else {
                None
            }
        })
    };
    assert_eq!(
        asked(&out),
        Some((String::new(), false)),
        "an empty query asks nothing of the server"
    );
    f.query.set("sto");
    assert_eq!(asked(&f.update(Msg::Run)), Some(("sto".into(), false)));
    assert!(f.symbols().is_some_and(|s| s.waits() && !s.deps()));
    assert_eq!(asked(&f.update(Msg::Run)), None, "the same query asks once");
    f.update(Msg::Symbols(vec![symbol("Store", 0)]));
    assert_eq!(f.items().len(), 0, "the list is made by the parent");
    f.update(Msg::Listed {
        counts: [0; 4],
        cut: [false; 4],
        items: Vec::new(),
        wanted: Vec::new(),
        last: None,
    });
    assert_eq!(
        f.items()
            .iter()
            .map(|i| i.title.as_str())
            .collect::<Vec<_>>(),
        ["Store"]
    );
    f.update(Msg::Mode { back: false });
    assert_eq!(
        (f.mode(), asked(&f.update(Msg::Deps))),
        (FindMode::All, None),
        "`[deps]` stands only in the Symbols tab"
    );
    assert!(f.symbols().is_some_and(|s| !s.deps()));
    f.update(Msg::Mode { back: true });
    assert_eq!(asked(&f.update(Msg::Deps)), Some(("sto".into(), true)));
    f.update(Msg::Close);
    let (f, _) = from_code(None, Vec::new());
    assert!(
        f.symbols().is_some_and(|s| !s.deps()),
        "off when the panel opens"
    );
}

// NAV-29: the query line of the places that code found is no query: a change of the query asks
// nothing of the server.
#[test]
fn the_places_that_code_found_ask_nothing() {
    let (mut f, _) = from_code(Some("callers of open"), vec![symbol("a", 1)]);
    f.query.set("x");
    assert!(
        !f.update(Msg::Run)
            .iter()
            .any(|o| matches!(o, Out::Symbols { .. }))
    );
    assert!(
        !f.update(Msg::Deps)
            .iter()
            .any(|o| matches!(o, Out::Symbols { .. }))
    );
}

/// The panel with the list `items`, each with `snippets` lines of its snippet.
fn listed_with(n: usize, snippets: usize) -> Find {
    let (mut f, _) = opened("parser");
    let snippet = |line| find_grep::Snippet {
        line,
        text: String::new(),
        hits: Vec::new(),
    };
    let items = (0..n)
        .map(|i| FindItem {
            path: format!("/r/{i}.md").into(),
            title: String::new(),
            at: None,
            snippets: (0..snippets).map(snippet).collect(),
            path_hits: vec![],
        })
        .collect();
    f.update(Msg::Listed {
        counts: [n, 0, 0, 0],
        cut: [false; 4],
        items,
        wanted: Vec::new(),
        last: None,
    });
    f
}

// FIND-80, FIND-81: a page step moves by the results whose rows fit in the rows of the list: a
// result with two lines of its snippet takes three rows, so a page of 10 rows moves by three
// results; a result of one row moves by ten; at least one result, and within the list.
#[test]
fn a_page_counts_the_rows_of_each_result() {
    let mut f = listed_with(30, 2);
    f.update(Msg::Page {
        down: true,
        rows: 10,
    });
    assert_eq!(f.sel, 3, "three results of three rows");
    f.update(Msg::Page {
        down: true,
        rows: 10,
    });
    f.update(Msg::Page {
        down: false,
        rows: 10,
    });
    assert_eq!(f.sel, 3, "up as down");
    f.update(Msg::Page {
        down: true,
        rows: 2,
    });
    assert_eq!(f.sel, 4, "a result taller than the page: one step");
    let mut f = listed_with(30, 0);
    f.update(Msg::Page {
        down: true,
        rows: 10,
    });
    assert_eq!(f.sel, 10);
    f.update(Msg::Page {
        down: true,
        rows: 100,
    });
    assert_eq!(f.sel, 29, "within the list");
    f.update(Msg::Page {
        down: false,
        rows: 100,
    });
    assert_eq!(f.sel, 0);
}

// FIND-39, FIND-57: the answers of the walk of an earlier open of the panel do not count.
#[test]
fn an_older_walk_does_not_count() {
    let (mut f, _) = opened("");
    f.update(Msg::Close);
    f.update(Msg::Open {
        seed: String::new(),
        patterns: default_ids(),
        roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    let old = f.update(Msg::News(News::Found(find_grep::Out::Files {
        open: 1,
        files: vec![path::PathBuf::from("/r/old.md")],
        lower: vec!["old.md".into()],
    })));
    assert!(
        old.is_empty() && f.files().is_none(),
        "the files of the first open"
    );
    f.update(Msg::News(News::Found(find_grep::Out::Files {
        open: 2,
        files: vec![path::PathBuf::from("/r/new.md")],
        lower: vec!["new.md".into()],
    })));
    assert_eq!(f.files(), Some(&[path::PathBuf::from("/r/new.md")][..]));
}

// FIND-59, FIND-60: an open takes the order of the rules that it knows, then of the rules of its
// walk, unless the user switched it in this open; a switch runs the search again from the first
// row; the next open takes the order of the rules again.
#[test]
fn the_order_comes_with_the_rules_of_the_open() {
    use crate::core::shared::find_rules::{FindRules, Order};
    let dir = || Box::new(FindRules::of(&toml::from_str("sort = \"dir\"").unwrap()));
    let (mut f, _) = opened("zebra");
    assert_eq!(f.order(), Order::Rank);
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules: dir(),
    })));
    assert_eq!(f.order(), Order::Dir, "the rules of this open");
    select_second(&mut f);
    let out = f.update(Msg::Sort);
    assert!(
        matches!(
            &out[..],
            [Out::Do(Cmd::Worker(WorkerCmd::Search { .. })), Out::List]
        ),
        "{out:?}"
    );
    assert_eq!((f.sel, f.order()), (0, Order::Rank));
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules: dir(),
    })));
    assert_eq!(
        f.order(),
        Order::Rank,
        "the switch of the user stays in this open"
    );
    f.update(Msg::Close);
    f.update(Msg::Open {
        seed: String::new(),
        patterns: default_ids(),
        roots: (vec!["/r".into()], vec!["/r/docs/notes".into()]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    assert_eq!(f.order(), Order::Dir, "the next open");
}

// FIND-60: the rules of this open that change the order select the first row; the rules of an older
// open leave the order alone.
#[test]
fn only_the_rules_of_this_open_change_the_order() {
    use crate::core::shared::find_rules::{FindRules, Order};
    let dir = || Box::new(FindRules::of(&toml::from_str("sort = \"dir\"").unwrap()));
    let (mut f, _) = opened("zebra");
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened - 1,
        rules: dir(),
    })));
    assert_eq!(f.order(), Order::Rank, "an older open");
    select_second(&mut f);
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules: dir(),
    })));
    assert_eq!(
        (f.order(), f.sel),
        (Order::Dir, 0),
        "this open: the first row"
    );
}

// FIND-59, FIND-46: while the expression of `[.*]` does not compile, a switch of the order searches
// the last valid query again in the new order from the first row, so that the list shows its results
// and no match of the older search; the next valid expression searches in the new order.
#[test]
fn a_bad_regex_switches_the_order_with_the_last_valid_query() {
    use crate::core::shared::find_rules::Order;
    let (mut f, _) = opened("con");
    let old = f.seq;
    type_query(&mut f, "con(");
    assert!(f.update(Msg::Regex).is_empty() && f.bad_regex);
    select_second(&mut f);
    let out = f.update(Msg::Sort);
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Worker(WorkerCmd::Search { ask: Ask::Text { query, regex: false }, dir: Some(_), .. })), Out::List] if query == "con"),
        "{out:?}"
    );
    assert_eq!((f.order(), f.sel), (Order::Dir, 0));
    assert!(
        f.update(Msg::News(News::Found(find_grep::Out::Hits {
            seq: old,
            hits: vec![hit("/r/con.md", 1)]
        })))
        .is_empty(),
        "no match of the search before the switch"
    );
    type_query(&mut f, "cons");
    let out = f.update(Msg::Run);
    assert!(
        matches!(
            &out[..],
            [
                Out::Do(Cmd::Worker(WorkerCmd::Search { dir: Some(_), .. })),
                Out::List
            ]
        ) && f.order() == Order::Dir,
        "{out:?}"
    );
}

/// A match in the text of `path` with `count` hits.
fn hit(path: &str, count: usize) -> find_grep::Hit {
    find_grep::Hit {
        path: path.into(),
        count,
        exact: false,
        snippets: vec![],
    }
}

// FIND-36, FIND-61, FIND-67: the model matches the paths once for each query and walk, and sorts the
// matches in the text once when they come, each with its modes, so that a list reads no path again.
#[test]
fn the_matches_of_rank_are_made_once_for_the_query() {
    let (mut f, _) = opened("zebra");
    let files: Vec<path::PathBuf> = [
        "/r/a.md",
        "/r/docs/notes/n.md",
        "/r/docs/zebra.md",
        "/r/src/zebra.rs",
    ]
    .map(Into::into)
    .to_vec();
    let lower = files
        .iter()
        .map(|p| p.strip_prefix("/r").unwrap().display().to_string())
        .collect();
    f.update(Msg::News(News::Found(find_grep::Out::Files {
        open: f.opened,
        files,
        lower,
    })));
    let paths: Vec<(String, [Option<bool>; 3])> = f
        .path_matches()
        .map(|(p, m)| (p.display().to_string(), m.modes))
        .collect();
    assert_eq!(
        paths,
        [
            ("/r/docs/zebra.md".to_string(), [None, Some(true), None]),
            ("/r/src/zebra.rs".to_string(), [None, None, Some(false)])
        ]
    );
    let hits = vec![
        hit("/r/a.md", 1),
        hit("/r/docs/zebra.md", 3),
        hit("/r/docs/notes/n.md", 5),
    ];
    f.update(Msg::News(News::Found(find_grep::Out::Hits {
        seq: f.seq,
        hits,
    })));
    let text: Vec<(String, bool, [Option<bool>; 3])> = f
        .text_matches()
        .map(|(h, t)| (h.path.display().to_string(), t.by_path, t.modes))
        .collect();
    let want = [
        ("/r/docs/notes/n.md", false, [Some(true), None, None]),
        ("/r/docs/zebra.md", true, [None, Some(true), None]),
        ("/r/a.md", false, [None, Some(true), None]),
    ];
    assert_eq!(
        text,
        want.map(|(p, b, m)| (p.to_string(), b, m)),
        "the most hits first"
    );
    type_query(&mut f, "notes");
    f.update(Msg::Run);
    assert_eq!(
        f.path_matches()
            .map(|(p, _)| p.display().to_string())
            .collect::<Vec<_>>(),
        ["/r/docs/notes/n.md"]
    );
    assert_eq!(
        f.text_matches().count(),
        0,
        "the matches of the old query go"
    );
}

// FIND-63, FIND-70: the row that searches more stays selected when the titles make the list longer,
// so `enter` on it opens no file.
#[test]
fn the_more_row_stays_selected_when_the_list_grows() {
    let (mut f, _) = opened("zebra");
    let item = |p: &str| FindItem {
        path: p.into(),
        title: String::new(),
        at: None,
        snippets: vec![],
        path_hits: vec![],
    };
    let cut = [false, true, false, true];
    f.update(Msg::Listed {
        counts: [0, 1, 0, 1],
        cut,
        items: vec![item("/r/a.md")],
        wanted: vec![],
        last: None,
    });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut,
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
    assert!(f.on_more() && f.sel == 2, "the more row, not b.md");
}

// FIND-62, FIND-65, FIND-66, FIND-75: in dir the search asks for a page of the mode in view; a page
// that is not the end gives `+` and the row that searches more, which asks for the next page; a mode
// with less than a page asks for the rest of its page.
#[test]
fn dir_asks_the_worker_for_pages() {
    use crate::core::shared::find_rules::FindRules;
    let (mut f, _) = opened("");
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules: Box::new(FindRules::of(
            &toml::from_str("sort = \"dir\"\npage = 2").unwrap(),
        )),
    })));
    type_query(&mut f, "zebra");
    let out = f.update(Msg::Run);
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Worker(WorkerCmd::Search { dir: Some(d), .. })), Out::List] if d.view == 1 && d.want == 2),
        "{out:?}"
    );
    assert!(matches!(
        &f.update(page(&f, None, (0, 3), vec![], false))[..],
        [Out::List]
    ));
    assert_eq!(f.cut(), [true; 4], "+ after every count");
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
    f.update(Msg::Move { down: true });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    let out = f.update(Msg::Enter);
    assert!(
        matches!(more_of(&out), Some((1, 2, _, 3))),
        "from the place of the last page: {out:?}"
    );
    assert!(f.update(Msg::Enter).is_empty(), "one page at a time");
    f.update(page(&f, Some(f.fill), (3, 5), vec![], false));
    f.update(listed([0, 3, 0, 3], &["/r/a.md", "/r/b.md", "/r/c.md"]));
    assert_eq!(f.sel, 2, "the first row of the new page");
    assert!(matches!(
        &f.update(Msg::Mode { back: false })[..],
        [Out::List]
    ));
    let out = f.update(listed([0, 3, 0, 3], &[]));
    assert!(
        matches!(more_of(&out), Some((2, 2, _, 5))),
        "Code has no file: {out:?}"
    );
}

/// A page of dir of the query of `f` that the worker sent for the `more` with the number `fill`:
/// from the place `from` to the place `to`, with the matches in the text `hits`; `end`: the search
/// reached the end of the files.
fn page(
    f: &Find,
    fill: Option<u64>,
    (from, to): (usize, usize),
    hits: Vec<find_grep::Hit>,
    end: bool,
) -> Msg {
    let seq = f.seq;
    Msg::News(News::Found(find_grep::Out::Page {
        seq,
        fill,
        from,
        to,
        paths: vec![],
        hits,
        end,
    }))
}

/// The lists of the query with the counts `counts` and the rows of `paths` in the mode in view.
fn listed(counts: [usize; 4], paths: &[&str]) -> Msg {
    let items = paths.iter().map(|p| item(p)).collect();
    Msg::Listed {
        counts,
        cut: [false; 4],
        items,
        wanted: vec![],
        last: None,
    }
}

/// The page of dir that the panel asks the worker for: the mode in view, how many files, the number
/// of the `more` and the place where it starts.
fn more_of(out: &[Out]) -> Option<(usize, usize, u64, usize)> {
    match out {
        [
            Out::Do(Cmd::Worker(WorkerCmd::More {
                view,
                want,
                fill,
                place,
                ..
            })),
        ] => Some((*view, *want, *fill, *place)),
        _ => None,
    }
}

/// A panel in dir with pages of 2 and the query `zebra`, whose first page came and was listed with
/// two rows of Docs, not at the end.
fn paged() -> Find {
    use crate::core::shared::find_rules::FindRules;
    let (mut f, _) = opened("");
    f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules: Box::new(FindRules::of(
            &toml::from_str("sort = \"dir\"\npage = 2").unwrap(),
        )),
    })));
    type_query(&mut f, "zebra");
    f.update(Msg::Run);
    f.update(Msg::News(News::Found(find_grep::Out::Page {
        seq: f.seq,
        fill: None,
        from: 0,
        to: 2,
        paths: vec![],
        hits: vec![],
        end: false,
    })));
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
    f
}

fn item(p: &str) -> FindItem {
    FindItem {
        path: p.into(),
        title: String::new(),
        at: None,
        snippets: vec![],
        path_hits: vec![],
    }
}

// FIND-75, FIND-66, FIND-74, TICKET-1: a mode change while a page comes stops that page and fills
// the page of the new mode from the place where the last page ended; a page of the stopped one that
// the worker sent before the stop is dropped, so the search of the new mode goes on; the selection of
// the new mode does not take the place of the asked page.
#[test]
fn a_mode_change_while_a_page_comes_fills_the_new_mode() {
    let mut f = paged();
    select_more(&mut f);
    assert!(matches!(more_of(&f.update(Msg::Enter)), Some((_, _, 0, 2))));
    let out = f.update(Msg::Mode { back: false });
    assert!(
        matches!(
            &out[..],
            [Out::Do(Cmd::Worker(WorkerCmd::Halt { fill: 1 })), Out::List]
        ),
        "the page of Docs stops: {out:?}"
    );
    assert!(!f.running(), "no `…` for the stopped page");
    let out = f.update(listed([0, 2, 0, 2], &[]));
    assert_eq!(more_of(&out), Some((2, 2, 1, 2)), "{out:?}");
    let late = f.update(page(&f, Some(0), (2, 3), vec![hit("/r/c.md", 1)], false));
    assert!(
        late.is_empty() && f.running() && f.text_hits().is_empty(),
        "the late page of Docs is dropped, and Code still searches"
    );
    f.update(page(&f, Some(1), (2, 6), vec![hit("/r/c.md", 1)], false));
    assert!(
        !f.running() && f.text_hits().len() == 1,
        "the page of Code from the place"
    );
    f.update(listed([0, 4, 3, 7], &["/r/x.rs", "/r/y.rs", "/r/z.rs"]));
    assert_eq!(f.sel, 0, "the first row of the new mode");
    assert!(
        f.update(Msg::Mode { back: false })
            .iter()
            .all(|o| matches!(o, Out::List)),
        "no page comes: nothing to stop"
    );
}

// FIND-66: the page that the user asked for selects its first row, also when a row of the list
// before it still waited for its title.
#[test]
fn a_page_selects_its_first_row_after_a_row_without_its_title() {
    let mut f = paged();
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false; 4],
        items: vec![item("/r/a.md")],
        wanted: vec!["/r/b.txt".into()],
        last: Some("/r/b.txt".into()),
    });
    f.update(Msg::Move { down: true });
    assert!(f.on_more());
    f.update(Msg::Enter);
    f.update(Msg::News(News::Found(find_grep::Out::Page {
        seq: f.seq,
        fill: Some(f.fill),
        from: 2,
        to: 9,
        paths: vec![],
        hits: vec![],
        end: true,
    })));
    f.update(Msg::Listed {
        counts: [0, 3, 0, 3],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.txt"), item("/r/c.md")],
        wanted: vec![],
        last: Some("/r/c.md".into()),
    });
    assert_eq!(f.sel, 2, "c.md, the first row of the new page, not b.txt");
}

// FIND-62: rules of this open with another `page` search again with that page, also in the same
// order.
#[test]
fn a_new_page_size_searches_again() {
    use crate::core::shared::find_rules::FindRules;
    let mut f = paged();
    let rules = Box::new(FindRules::of(
        &toml::from_str("sort = \"dir\"\npage = 5").unwrap(),
    ));
    let out = f.update(Msg::News(News::Found(find_grep::Out::Rules {
        open: f.opened,
        rules,
    })));
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Worker(WorkerCmd::Search { dir: Some(d), .. })), Out::List] if d.want == 5),
        "{out:?}"
    );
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
    assert!(matches!(
        &f.update(Msg::Enter)[..],
        [Out::Do(Cmd::Worker(WorkerCmd::More { place: 2, .. }))]
    ));
    let old = f.update(Msg::News(News::Found(find_grep::Out::Page {
        seq: f.seq,
        fill: Some(f.fill),
        from: 1,
        to: 4,
        paths: vec![],
        hits: vec![hit("/r/b.md", 1)],
        end: false,
    })));
    assert!(
        old.is_empty() && f.running() && f.text_hits().is_empty(),
        "a page from an old place"
    );
    let page = f.update(Msg::News(News::Found(find_grep::Out::Page {
        seq: f.seq,
        fill: Some(f.fill),
        from: 2,
        to: 4,
        paths: vec![],
        hits: vec![hit("/r/c.md", 1)],
        end: false,
    })));
    assert!(
        matches!(&page[..], [Out::List]) && !f.running() && f.text_hits().len() == 1,
        "{page:?}"
    );
    f.update(Msg::Listed {
        counts: [0, 3, 0, 3],
        cut: [false; 4],
        items: vec![item("/r/a.md"), item("/r/b.md"), item("/r/c.md")],
        wanted: vec![],
        last: Some("/r/c.md".into()),
    });
    f.update(Msg::Move { down: true });
    assert!(
        matches!(
            &f.update(Msg::Enter)[..],
            [Out::Do(Cmd::Worker(WorkerCmd::More { place: 4, .. }))]
        ),
        "the next page from the new place"
    );
}

/// The panel in rank with two rows in Docs, where a limit left out matches: the row that searches
/// more stands below them (FIND-63).
fn cut_in_rank() -> Find {
    let (mut f, _) = opened("parser");
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false, true, false, true],
        items: vec![item("/r/a.md"), item("/r/b.md")],
        wanted: vec![],
        last: Some("/r/b.md".into()),
    });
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
    f.update(Msg::Page {
        down: true,
        rows: 10,
    });
    assert!(f.on_more());
}

// NAV-30, FIND-59: the key of the order does nothing in the Symbols tab, which has no order; in a
// mode that searches the text it switches the order.
#[test]
fn the_order_key_does_nothing_in_the_symbols_tab() {
    let (mut f, _) = from_code(None, Vec::new());
    f.query.set("sto");
    f.update(Msg::Run);
    let order = f.order();
    assert!(f.update(Msg::Sort).is_empty(), "no search again");
    assert_eq!(f.order(), order);
    f.update(Msg::Mode { back: false });
    assert!(!f.update(Msg::Sort).is_empty());
    assert_ne!(f.order(), order);
}

// FIND-2, FIND-7, FIND-4: the panel makes its lists from the library that its parent gives: with an
// empty query the recent files, the most recent first, without the open file and without a file
// that is not on disk; a note shows in Notes.
#[test]
fn the_panel_lists_the_library_that_it_is_given() {
    let (mut f, _) = opened("");
    f.update(Msg::Fit {
        width: 80,
        height: 20,
    });
    let at = testing::clock().1;
    let recent = vec![
        ("/r/b.md".into(), at, true),
        ("/r/gone.md".into(), at, false),
        ("/r/open.md".into(), at, true),
        ("/r/a.md".into(), at, true),
    ];
    let notes = vec![
        ("/r/docs/notes/n.md".into(), "N".to_string()),
        ("/r/b.md".into(), "B".to_string()),
        ("/r/a.md".into(), "A".to_string()),
    ];
    let open = Some(PathBuf::from("/r/open.md"));
    let library = |f: &mut Find| {
        f.update(Msg::List {
            recent: recent.clone(),
            notes: notes.clone(),
            open: open.clone(),
            places: 50,
        })
    };
    let out = library(&mut f);
    let titles = |f: &Find| {
        f.view()
            .rows
            .iter()
            .map(|row| row.title.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        titles(&f),
        ["B", "A"],
        "Docs: the recent files that are there, but the open one"
    );
    assert!(
        matches!(&out[..], [Out::Do(Cmd::Preview { path, .. })] if path.ends_with("b.md")),
        "{out:?}"
    );
    assert!(matches!(
        &f.update(Msg::Mode { back: true })[..],
        [Out::List]
    ));
    library(&mut f);
    assert_eq!(titles(&f), ["N"], "Notes: the notes of the notes folder");
}

// FIND-35: with no tag pattern left the panel takes the default form of a requirement ID.
#[test]
fn an_open_with_no_tag_pattern_takes_the_default_form() {
    let mut f = Find::default();
    f.update(Msg::Open {
        seed: "#FIND-12".into(),
        patterns: Vec::new(),
        roots: (vec!["/r".into()], vec![]),
        plugins: "/r/syntaxes".into(),
        settings: ("/r/zendo-config.toml".into(), Default::default()),
        code: None,
    });
    assert!(
        matches!(f.ask(), Some(Ask::Id { word, .. }) if word == "FIND-12"),
        "{:?}",
        f.ask()
    );
}

// VIEW-1, FIND-21, FIND-63, NAV-30: the view of the panel gives the tabs of its modes with their
// counts, `+` where a limit cut matches, and which mode is in view; the panel that `global.find`
// opened has no Symbols tab, and the one that code opened has it before All.
#[test]
fn the_view_gives_the_tabs_of_the_modes() {
    let (mut f, _) = opened("parser");
    assert_eq!(
        f.view().modes[1],
        ("Docs", " …".to_string(), true),
        "the search runs"
    );
    f.update(Msg::News(News::Found(find_grep::Out::Hits {
        seq: f.seq,
        hits: vec![],
    })));
    f.update(Msg::Listed {
        counts: [1, 2, 0, 3],
        cut: [false, true, false, true],
        items: vec![item("/r/a.md")],
        wanted: vec![],
        last: None,
    });
    let view = f.view();
    let names: Vec<&str> = view.modes.iter().map(|(name, ..)| *name).collect();
    assert_eq!(names, ["Notes", "Docs", "Code", "All"]);
    assert_eq!(view.modes[1], ("Docs", " 2+".to_string(), true));
    assert_eq!(
        (view.modes[0].1.as_str(), view.symbols, view.notes),
        (" 1", false, false)
    );
    f.update(Msg::Mode { back: true });
    assert!(f.view().notes, "Notes is in view");
    let (code, _) = from_code(Some("uses of Store"), vec![symbol("Store", 6)]);
    let view = code.view();
    assert_eq!(
        view.modes
            .iter()
            .map(|(name, ..)| *name)
            .collect::<Vec<_>>(),
        ["Notes", "Docs", "Code", "Symbols", "All"]
    );
    assert!(
        view.symbols && view.modes[3] == ("Symbols", " 1".to_string(), true),
        "{view:?}"
    );
}

/// The panel open with the query `parser` and the rows `a.md`, with a match on its line 3, and
/// `b.md`.
fn two_rows() -> Find {
    let (mut f, _) = opened("parser");
    let mut a = item("/r/a.md");
    a.snippets = vec![find_grep::Snippet {
        line: 3,
        text: "a parser".into(),
        hits: vec![],
    }];
    f.update(Msg::Listed {
        counts: [0, 2, 0, 2],
        cut: [false; 4],
        items: vec![a, item("/r/b.md")],
        wanted: vec![],
        last: None,
    });
    f
}

// FIND-11: `list.open` opens the selected file at the line of its match; a file with no match in
// its text opens with no line.
#[test]
fn enter_opens_the_selected_row_at_its_match() {
    let mut f = two_rows();
    assert!(
        matches!(&f.update(Msg::Enter)[..], [Out::Open { path, line: Some(3) }] if path.ends_with("a.md"))
    );
    f.update(Msg::Move { down: true });
    assert!(
        matches!(&f.update(Msg::Enter)[..], [Out::Open { path, line: None }] if path.ends_with("b.md"))
    );
}

// FIND-41: after `?` the panel asks the agent only in Notes mode; in another mode `list.open` does
// nothing.
#[test]
fn enter_after_a_question_asks_only_in_notes() {
    let (mut f, _) = opened("? what changed");
    assert!(f.update(Msg::Enter).is_empty(), "Docs mode asks nothing");
    f.update(Msg::Mode { back: true });
    assert!(matches!(&f.update(Msg::Enter)[..], [Out::Ask(q)] if q == "what changed"));
}

// FIND-11, FIND-66: `list.open` on the row that searches more asks for the next page, and opens no
// file.
#[test]
fn enter_on_the_row_that_searches_more_searches_more() {
    let mut f = paged();
    select_more(&mut f);
    let out = f.update(Msg::Enter);
    assert!(matches!(more_of(&out), Some((_, _, _, 2))), "{out:?}");
}

// NAV-29, NAV-36: in the Symbols tab `list.open` opens the place of the selected symbol.
#[test]
fn enter_in_the_symbols_tab_opens_the_place() {
    let (mut f, _) = from_code(
        Some("uses of Store"),
        vec![symbol("Store", 6), symbol("Store", 9)],
    );
    f.update(Msg::Move { down: true });
    assert!(matches!(&f.update(Msg::Enter)[..], [Out::OpenSymbol(row)] if row.place.line == 9));
}

// FIND-78: a click on a row selects it and opens it, as `list.open` does.
#[test]
fn a_click_on_a_row_opens_it() {
    let mut f = two_rows();
    let out = f.update(Msg::Pick(1));
    assert!(
        matches!(out.last(), Some(Out::Open { path, .. }) if path.ends_with("b.md")),
        "{out:?}"
    );
    assert_eq!(f.view().sel, 1);
}

// NAV-29: the query line of the places that code found takes no text: its line keys go to the first
// and the last row; the query line of the symbols of the project and of the other modes takes the
// key.
#[test]
fn the_line_of_the_places_that_code_found_takes_no_text() {
    let (mut f, _) = from_code(
        Some("uses of Store"),
        vec![symbol("Store", 6), symbol("Store", 9)],
    );
    assert!(
        f.update(Msg::LineKey { edge: Some(true) })
            .iter()
            .any(|o| matches!(o, Out::Took))
    );
    assert_eq!(f.view().sel, 1, "the last row");
    assert!(
        matches!(&f.update(Msg::LineKey { edge: None })[..], [Out::Took]),
        "no text"
    );
    let (mut q, _) = from_code(None, Vec::new());
    assert!(
        q.update(Msg::LineKey { edge: Some(false) }).is_empty(),
        "the query of the symbols takes it"
    );
    assert!(
        two_rows()
            .update(Msg::LineKey { edge: Some(true) })
            .is_empty(),
        "the field takes it"
    );
}

// NAV-7: the panel that code opened in agent session 0 leaves when another session is active; a
// panel without the Symbols tab stays.
#[test]
fn a_symbols_tab_of_another_session_leaves() {
    let (mut f, _) = from_code(Some("uses of Store"), vec![symbol("Store", 6)]);
    assert!(f.update(Msg::Session(0)).is_empty());
    assert!(matches!(&f.update(Msg::Session(1))[..], [Out::Left]));
    assert!(two_rows().update(Msg::Session(1)).is_empty());
}

// VIEW-1, FIND-3, FIND-63: the view gives what the screen draws as plain data: the query, the rows
// with their matches, the selection, the row that searches more, the preview of the selected row
// with the line of its match, and what the panel waits for.
#[test]
fn the_view_gives_what_the_screen_draws() {
    let mut f = two_rows();
    let view = f.view();
    assert_eq!(
        (view.query.text(), view.sel, view.more),
        ("parser", 0, None)
    );
    assert_eq!(
        view.rows
            .iter()
            .map(|row| row.path.to_string_lossy().into_owned())
            .collect::<Vec<_>>(),
        ["/r/a.md", "/r/b.md"]
    );
    assert_eq!(
        (view.rows[0].snippets.len(), view.searching, view.walking),
        (1, Some(f.seq), true)
    );
    let out = f.update(Msg::Fit {
        width: 80,
        height: 20,
    });
    let Some(Out::Do(Cmd::Preview { ticket, .. })) = out.last() else {
        panic!("{out:?}")
    };
    let note = Note::of(
        Path::new("/r/a.md"),
        "# A\n".to_string(),
        testing::clock().1,
    );
    let kept = Box::new(markdown::Kept::new(true));
    f.update(Msg::News(News::Preview {
        ticket: *ticket,
        note: Some(Box::new(note)),
        kept: Some(kept),
    }));
    let preview = f.view().preview.expect("the preview of a.md");
    assert_eq!(
        (
            preview.note.title.as_str(),
            preview.line,
            preview.rows.map(|(_, around)| around)
        ),
        ("A", Some(3), Some(3))
    );
    assert!(
        paged().view().more == Some(false),
        "the row that searches more shows"
    );
}

// CORE-3, COMP-3 (decision D3 of #188): the runtime opens the panel as `alt-/` opens it; the
// panel tells its parent, which gives it the query and its folders, and asks for no walk itself.
#[test]
fn the_open_of_the_panel_goes_to_the_parent() {
    let mut f = Find::default();
    assert!(matches!(&f.update(Msg::Show)[..], [Out::Show]));
}
