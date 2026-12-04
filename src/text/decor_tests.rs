//! The cache of the highlight of code (DOC-3, TICKET-9): its keys, its checkpoints, and the kinds
//! that the view puts on the rows.
use super::*;
use crate::text::markdown::plain;
use std::ops::Range;
use std::sync::Mutex;

/// A rust file of `n` lines, with a comment of many lines.
fn rust(n: usize) -> Vec<(String, Mark)> {
    let text: String = (0..n).map(|i| if i == 3 { "/* a comment\n".to_string() } else if i == 6 { "*/\n".to_string() } else { format!("let x{i} = \"s\"; // n\n") }).collect();
    plain(&text)
}

/// The model of a code file of `src`, with all rows rendered at the width 80.
fn kept(src: &[(String, Mark)]) -> Kept {
    let mut k = Kept::code("rs");
    k.update(src, 80, None);
    k
}

/// The ask for the window of `kept` around the row `row`, with the lines from the chunk `from`.
fn ask_at(kept: &Kept, row: usize, from: Option<usize>) -> Ask {
    let run = kept.code_runs(row..row + 50).pop().expect("the run of the file");
    ask(kept, &run, from)
}

// DOC-3, TICKET-9, BUDGET-1: an ask goes on from the nearest checkpoint: a jump to the end of a file
// that the cache has no chunk of asks for the lines from the top, and parses them once; an edit far
// above the end then parses only the chunk of the edit, whose state at its end is the one of
// before, and the chunks after it come from the cache under the same keys.
#[test]
fn an_ask_goes_on_from_the_nearest_checkpoint() {
    let decor = Mutex::new(Decor::default());
    let mut src = rust(2_000);
    let k = kept(&src);
    let end = ask_at(&k, 1_950, None);
    assert_eq!(fill(&decor, &end), Filled::Lines { prefix: prefix("rs", true, &[]), at: 0 }, "no checkpoint: the lines from the top");
    let parsed = crate::text::highlight::parsed();
    assert_eq!(fill(&decor, &ask_at(&k, 1_950, Some(0))), Filled::New);
    assert_eq!(crate::text::highlight::parsed() - parsed, 2_000, "each line once");
    assert_eq!(fill(&decor, &end), Filled::Nothing, "the cache has the window");
    src[1_000].0.push_str(" let y = 2;");
    let k = kept(&src);
    let end = ask_at(&k, 1_950, None);
    let at = 1_000 / CHUNK;
    assert_eq!(fill(&decor, &end), Filled::Lines { prefix: prefix("rs", true, &end.hashes[..at]), at }, "the checkpoint before the edit");
    let parsed = crate::text::highlight::parsed();
    assert_eq!(fill(&decor, &ask_at(&k, 1_950, Some(at))), Filled::New);
    assert_eq!(crate::text::highlight::parsed() - parsed, CHUNK, "the chunk of the edit only");
}

// DOC-3, DOC-6: the view puts the kinds of the cache on the rows of a code file, as the whole
// render has them; a line that the cache does not have stays plain.
#[test]
fn the_kinds_of_the_cache_are_the_ones_of_the_whole_render() {
    let decor = Mutex::new(Decor::default());
    let src = rust(300);
    let k = kept(&src);
    let lines: Vec<String> = src.iter().map(|(l, _)| l.clone()).collect();
    let whole = crate::text::code::inked(&lines, "rs", 80);
    let lit = |decor: &Decor| {
        let lit = Lit::of(&k, decor, 0..300);
        (0..k.block_count()).flat_map(|i| {
            let v = k.view(i).expect("a line");
            lit.rows((v.text, v.starts, v.code), 0..v.rows, (v.line, v.src))
        }).collect::<Vec<_>>()
    };
    assert_eq!(lit(&decor.lock().unwrap()).iter().map(|r| r.kinds.len()).sum::<usize>(), 0, "plain before the answer");
    assert_eq!(fill(&decor, &ask_at(&k, 0, None)), Filled::New);
    let rows = lit(&decor.lock().unwrap());
    let theme = &crate::core::ui::theme::THEMES[0];
    let styled = |rows: &[crate::text::ink::Row]| rows.iter().map(|r| r.line(theme)).collect::<Vec<_>>();
    assert_eq!(styled(&rows[..60]), styled(&whole.lines[..60]), "the window that the ask had");
}

/// The window of `k` around the row `row` settled as the core and the runtime settle it: the asks
/// of a frame, their parses, and the asks again with the lines that a parse needs.
fn settle(decor: &Mutex<Decor>, k: &Kept, rows: Range<usize>) {
    let mut highlight = Highlight::Frame(asks(k, rows.clone(), None));
    for _ in 0..4 {
        let runs = decor.lock().expect("the cache").begin(&highlight);
        let again = runs.into_iter().filter_map(|(id, a)| if let Filled::Lines { prefix, at } = run(decor, id, a) { Some((prefix, at)) } else { None }).last();
        match again {
            Some(from) => highlight = Highlight::Lines(asks(k, rows.clone(), Some(from))),
            None => return,
        }
    }
    panic!("the window settles in four steps");
}

/// The lines of the window `rows` of `k` with the kinds of `decor`, against the whole render, cell
/// by cell.
fn window_is_whole(decor: &Decor, k: &Kept, rows: Range<usize>) -> Result<(), String> {
    let lines: Vec<String> = k.source().iter().map(|(l, _)| l.clone()).collect();
    let whole = crate::text::code::render(&lines, "rs", 80, &crate::core::ui::theme::THEMES[0]);
    let lit = Lit::of(k, decor, rows.clone());
    for v in k.blocks_in(rows).filter_map(|i| k.view(i)) {
        let painted = lit.rows((v.text, v.starts, v.code), 0..v.rows, (v.line, v.src));
        let got: Vec<_> = painted.iter().map(|r| r.line(&crate::core::ui::theme::THEMES[0])).collect();
        let cells = crate::core::ui::ink::tests::styled_chars;
        if cells(&got) != cells(&whole.lines[v.row..v.row + v.rows]) {
            return Err(format!("the line {}: {:?}", v.line, v.src));
        }
    }
    Ok(())
}

// DOC-26, VIEW-6, BUDGET-1 (D25-1): past its bounds the cache drops the entries used the longest time
// ago, not all of them: a file longer than the bounds colors the window at its end, and an ask of
// the same window again parses nothing.
#[test]
fn a_file_past_the_bounds_colors_its_end() {
    let decor = Mutex::new(Decor::bounded(1 << 20, 4, 40_000));
    let k = kept(&rust(12 * CHUNK));
    let rows = 11 * CHUNK..12 * CHUNK;
    settle(&decor, &k, rows.clone());
    assert_eq!(window_is_whole(&decor.lock().unwrap(), &k, rows.clone()), Ok(()), "the window has its colors");
    let parsed = crate::text::highlight::parsed();
    settle(&decor, &k, rows.clone());
    assert_eq!(crate::text::highlight::parsed(), parsed, "the window again parses nothing");
    assert_eq!(window_is_whole(&decor.lock().unwrap(), &k, rows), Ok(()));
}

// TICKET-10, DOC-3 (D25-2): one parse runs for a run at a time: a second window asked while the
// first jump parses joins that parse, and each line is parsed once.
#[test]
fn a_second_window_joins_the_running_parse() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    let (end, middle) = (ask_at(&k, 39 * CHUNK, Some(0)), ask_at(&k, 20 * CHUNK, Some(0)));
    let runs = decor.lock().unwrap().begin(&Highlight::Frame(vec![end.clone()]));
    assert_eq!(runs.len(), 1, "a parse starts");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![middle.clone(), end])).is_empty(), "the second window joins it");
    let parsed = crate::text::highlight::parsed();
    let (id, ask) = runs.into_iter().next().expect("a parse");
    assert_eq!(run(&decor, id, ask), Filled::New);
    assert_eq!(crate::text::highlight::parsed() - parsed, 40 * CHUNK, "each line once");
    let d = decor.lock().unwrap();
    assert_eq!(d.parses(), 0, "no parse runs");
    drop(d);
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![middle])).is_empty(), "the cache has the second window");
}

// TICKET-10 (D25-2): a parse of a run that no window of the last frame wants stops before its next
// chunk, and a frame that wants it again starts it again.
#[test]
fn a_parse_that_no_window_wants_stops() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let ask = ask_at(&k, 9 * CHUNK, Some(0));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Frame(vec![ask.clone()])).pop().expect("a parse");
    decor.lock().unwrap().begin(&Highlight::Frame(Vec::new()));
    let parsed = crate::text::highlight::parsed();
    assert_eq!(run(&decor, id, first), Filled::Nothing, "the user left the file");
    assert_eq!(crate::text::highlight::parsed(), parsed, "no line parsed");
    assert_eq!(decor.lock().unwrap().parses(), 0);
    assert_eq!(decor.lock().unwrap().begin(&Highlight::Frame(vec![ask])).len(), 1, "back to the file: a parse starts");
}

// DOC-3 (D25-5): the end of a parse by a panic frees its run: the next frame starts it again.
#[test]
fn a_panic_in_a_parse_frees_its_run() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(3 * CHUNK));
    let ask = ask_at(&k, 0, None);
    let (id, _) = decor.lock().unwrap().begin(&Highlight::Frame(vec![ask.clone()])).pop().expect("a parse");
    let panicked = std::panic::catch_unwind(|| {
        let _running = Running::new(&decor, id);
        panic!("a defect in the parse");
    });
    assert!(panicked.is_err());
    assert_eq!(decor.lock().unwrap().parses(), 0, "the run is free");
    assert_eq!(decor.lock().unwrap().begin(&Highlight::Frame(vec![ask])).len(), 1, "the next frame starts it");
}

/// The lines of rust that an edit puts in: comments and strings that open and close.
fn rust_line() -> impl proptest::strategy::Strategy<Value = String> {
    use proptest::prelude::*;
    prop::sample::select(vec!["/*", "*/", "/* x */", "let s = \"a", "b\";", "fn f() {", "}", "    let x = 1; // n", "", "let r = r#\"raw", "\"#;", "\tlet t = 2;"]).prop_map(str::to_string)
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig {
        cases: 64,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..proptest::prelude::ProptestConfig::default()
    })]

    // DOC-3, TICKET-9 (D25-4): one cache across random edits of a rust file, with comments and
    // strings that open above a chunk and close below it, gives each window the colors of a whole
    // render: the key of a chunk holds the state at its start.
    #[test]
    fn one_cache_across_edits_gives_the_colors_of_the_whole(start in proptest::collection::vec(rust_line(), 100..300), edits in proptest::collection::vec((0usize..3, proptest::prelude::any::<proptest::sample::Index>(), rust_line(), proptest::prelude::any::<proptest::sample::Index>()), 1..12)) {
        let decor = Mutex::new(Decor::default());
        let mut lines = start;
        for (kind, at, line, window) in edits {
            let i = at.index(lines.len());
            match kind {
                0 => lines[i] = line,
                1 => lines.insert(i, line),
                _ if lines.len() > 1 => drop(lines.remove(i)),
                _ => {}
            }
            let k = kept(&lines.iter().map(|l| (l.clone(), Mark::None)).collect::<Vec<_>>());
            let row = window.index(k.totals().0);
            settle(&decor, &k, row..row + 40);
            proptest::prop_assert_eq!(window_is_whole(&decor.lock().unwrap(), &k, row..row + 40), Ok(()));
        }
    }
}

// DOC-26, VIEW-6 (D25-1): past its bound a store drops the entries used the longest time ago, down
// to three quarters of the bound, and keeps the ones used since, as the chunks of a window that
// each frame uses.
#[test]
fn a_store_drops_the_entries_used_the_longest_time_ago() {
    let mut lru = super::store::Lru::new(8);
    lru.put(0, "window", 1);
    for k in 1..20 {
        lru.put(k, "other", 1);
        lru.touch(0);
    }
    assert!(lru.get(0).is_some(), "the entry that each frame uses stays");
    assert!(lru.get(19).is_some() && lru.get(1).is_none(), "the newest stay, the oldest go");
    assert!((1..20).filter(|k| lru.get(*k).is_some()).count() < 8, "within the bound");
}
