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
        // One model across the edits: the hashes of its chunks follow each edit (D25-9).
        let mut k = Kept::code("rs");
        for (kind, at, line, window) in edits {
            let i = at.index(lines.len());
            match kind {
                0 => lines[i] = line,
                1 => lines.insert(i, line),
                _ if lines.len() > 1 => drop(lines.remove(i)),
                _ => {}
            }
            k.update(&lines.iter().map(|l| (l.clone(), Mark::None)).collect::<Vec<_>>(), 80, None);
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

// TICKET-10, DOC-3 (D25-8): a window that joins a running parse gets its answer when its chunks
// are done: the parse goes on to the newest ask at once, and parses no chunk past it that no
// window wants.
#[test]
fn a_joined_window_gets_its_answer_when_its_chunks_are_done() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    let (end, middle) = (ask_at(&k, 39 * CHUNK, Some(0)), ask_at(&k, 20 * CHUNK, Some(0)));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Frame(vec![end])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![middle.clone()])).is_empty(), "the window joins the parse");
    let parsed = crate::text::highlight::parsed();
    assert_eq!(run(&decor, id, first), Filled::New, "the answer of the joined window");
    assert!(crate::text::highlight::parsed() - parsed <= 22 * CHUNK, "no chunk past the window: {}", crate::text::highlight::parsed() - parsed);
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![middle])).is_empty(), "the cache has the joined window");
}

// TICKET-10, DOC-3, BUDGET-1 (D26-10): the frame after an ask again with the lines asks for the
// same window with fewer lines: it does not stop the parse that has the lines, which gives the
// window its colors at once, with no other ask.
#[test]
fn the_frame_of_the_same_window_keeps_the_ask_with_the_lines() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (lines, frame) = (ask_at(&k, 9 * CHUNK, Some(0)), ask_at(&k, 9 * CHUNK, None));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Lines(vec![lines])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![frame.clone()])).is_empty(), "the frame joins the parse");
    assert_eq!(run(&decor, id, first), Filled::New, "the window has its colors");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![frame])).is_empty(), "the cache has the window");
}

// TICKET-10, DOC-3 (D26-10): an ask of the same window with more lines than the parse has goes on
// with them: the parse of the frame's ask takes the lines that came since.
#[test]
fn an_ask_of_the_same_window_with_more_lines_goes_on_with_them() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (frame, lines) = (ask_at(&k, 9 * CHUNK, None), ask_at(&k, 9 * CHUNK, Some(0)));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Frame(vec![frame])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Lines(vec![lines])).is_empty(), "the lines join the parse");
    assert_eq!(run(&decor, id, first), Filled::New, "the window has its colors");
}

// TICKET-10, DOC-3 (D26-10): a fill that stops after it parsed answers New. A window that joined
// the parse while it parsed the window's last chunk is above the point of the parse when the parse
// goes on to it: the fill of that window finds each chunk and answers Nothing, so only this New
// gives the window its colors.
#[test]
fn a_fill_that_stops_after_a_parse_answers_new() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (end, top) = (ask_at(&k, 9 * CHUNK, Some(0)), ask_at(&k, 0, None));
    let mut checks = 0;
    let filled = fill::fill_while(&decor, &end, &mut || {
        checks += 1;
        checks == 1
    });
    assert_eq!((filled, checks), (Filled::New, 2), "the first chunk is new, the parse stops before the second");
    assert_eq!(fill(&decor, &top), Filled::Nothing, "the window of the first chunk is in the cache");
}

// TICKET-10 (D25-8): a window that the cache has does not keep a parse of its run alive: back at
// the top of a file during a jump to its end, the parse to the end stops.
#[test]
fn a_covered_window_stops_the_parse_of_its_run() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    settle(&decor, &k, 0..50);
    let (id, end) = decor.lock().unwrap().begin(&Highlight::Frame(vec![ask_at(&k, 39 * CHUNK, Some(0))])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![ask_at(&k, 0, None)])).is_empty(), "the top is in the cache");
    let parsed = crate::text::highlight::parsed();
    assert_eq!(run(&decor, id, end), Filled::Nothing, "no window wants the end");
    assert_eq!(crate::text::highlight::parsed(), parsed, "no line parsed");
    assert_eq!(decor.lock().unwrap().parses(), 0);
}

// DOC-3, TICKET-9 (D25-9): one model of a code file across edits that insert and delete lines
// above a chunk, with the number of chunks the same, gives the window below them the colors of a
// whole render: the hashes of the chunks that the model keeps follow the shift of the lines.
#[test]
fn the_hashes_of_the_model_follow_a_shift_of_lines() {
    let decor = Mutex::new(Decor::default());
    // Comments and code in turn: a line that took the kinds of its neighbor shows them wrong.
    let mut src = plain(&(0..3 * CHUNK + 10).map(|i| if i % 2 == 0 { format!("// c{i}\n") } else { format!("let x{i} = {i};\n") }).collect::<String>());
    let mut k = kept(&src);
    let rows = 2 * CHUNK..3 * CHUNK;
    settle(&decor, &k, rows.clone());
    for (at, line) in [(10, Some("let inserted = 1; /* a")), (12, None), (40, Some("*/ let z = 2;"))] {
        match line {
            Some(line) => src.insert(at, (line.to_string(), Mark::None)),
            None => drop(src.remove(at)),
        }
        k.update(&src, 80, None);
        settle(&decor, &k, rows.clone());
        assert_eq!(window_is_whole(&decor.lock().unwrap(), &k, rows.clone()), Ok(()), "after the edit at {at}");
    }
}

// DOC-26, VIEW-6 (D25-9): the chunks of a window that each frame asks for stay in a bounded cache
// while the parses of another file fill it: each frame uses them.
#[test]
fn the_window_of_each_frame_stays_in_a_bounded_cache() {
    let decor = Mutex::new(Decor::bounded(1 << 20, 1 << 14, 50_000));
    let (w, x) = (kept(&rust(2 * CHUNK)), kept(&plain(&(0..12 * CHUNK).map(|i| format!("fn f{i}() {{ \"t\" }} // c\n")).collect::<String>())));
    settle(&decor, &w, 0..50);
    for c in 0..12 {
        let rows = c * CHUNK..c * CHUNK + 20;
        let mut highlight = Highlight::Frame([asks(&w, 0..50, None), asks(&x, rows.clone(), None)].concat());
        for _ in 0..4 {
            let runs = decor.lock().unwrap().begin(&highlight);
            let again = runs.into_iter().filter_map(|(id, a)| if let Filled::Lines { prefix, at } = run(&decor, id, a) { Some((prefix, at)) } else { None }).last();
            let Some(from) = again else { break };
            highlight = Highlight::Lines(asks(&x, rows.clone(), Some(from)));
        }
        let ask = asks(&w, 0..50, None).pop().expect("the ask of the window");
        let d = decor.lock().unwrap();
        let chunks = d.chunks(&ask.lang, ask.every, &ask.hashes);
        assert!(chunks.len() == ask.hashes.len() && chunks.iter().all(Option::is_some), "the window keeps its kinds after the chunk {c} of the other file");
    }
}

// TICKET-10, DOC-3, BUDGET-1 (D26-12): two windows of one run in a frame, as the preview of the
// find panel and the note pane on one file, do not take the lines away from the parse: after the
// ask again with the lines of both windows, the frame's asks of the two windows go on with the
// lines that the run has, and the parse gives its window the colors with no other ask.
#[test]
fn two_windows_of_one_run_keep_the_lines_of_the_parse() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(20 * CHUNK));
    let (la, lb) = (ask_at(&k, 19 * CHUNK, Some(0)), ask_at(&k, 10 * CHUNK, Some(0)));
    let (fa, fb) = (ask_at(&k, 19 * CHUNK, None), ask_at(&k, 10 * CHUNK, None));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Lines(vec![la, lb])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![fa, fb.clone()])).is_empty(), "the frame joins the parse");
    assert_eq!(run(&decor, id, first), Filled::New, "the parse goes on with the lines");
    assert!(decor.lock().unwrap().covers(&fb), "the window of the newest ask has its colors");
}

/// The parse of the ask `first` of a run, and after it the ask `then` of the same run, which comes
/// before the parse runs: what the parse answers, and the cache after it.
fn taken(first: &Ask, then: &Ask) -> (Filled, Mutex<Decor>) {
    let decor = Mutex::new(Decor::default());
    let (id, ask) = decor.lock().unwrap().begin(&Highlight::Lines(vec![first.clone()])).pop().expect("a parse");
    assert!(decor.lock().unwrap().begin(&Highlight::Lines(vec![then.clone()])).is_empty(), "the second ask joins the parse");
    (run(&decor, id, ask), decor)
}

// TICKET-10, DOC-3 (D26-13): an ask of the same window, with the same lines, of a text that an edit
// changed replaces the ask of the parse: the parse colors the new text.
#[test]
fn an_edit_that_keeps_the_window_replaces_the_ask() {
    let mut src = rust(10 * CHUNK);
    let before = ask_at(&kept(&src), 9 * CHUNK, Some(0));
    src[3 * CHUNK].0 = "let edited = 1;".into();
    let edited = ask_at(&kept(&src), 9 * CHUNK, Some(0));
    assert_eq!((edited.want, edited.from), (before.want, before.from), "the same window and lines");
    let (filled, decor) = taken(&before, &edited);
    assert_eq!(filled, Filled::New);
    assert!(decor.lock().unwrap().covers(&edited), "the window of the new text has its colors");
}

// TICKET-10, VIEW-7 (D26-13): a window that starts a chunk above the window of the parse, in the
// same chunks, replaces its ask: the lines of that chunk get their last kinds too.
#[test]
fn a_window_that_starts_above_replaces_the_ask() {
    let k = kept(&rust(10 * CHUNK));
    let (low, high) = (ask_at(&k, 9 * CHUNK + 5, Some(0)), ask_at(&k, 9 * CHUNK - 30, Some(0)));
    assert_eq!((low.hashes.len(), low.want, high.want), (high.hashes.len(), 9, 8), "the same chunks, another first chunk");
    let (filled, decor) = taken(&low, &high);
    assert_eq!(filled, Filled::New);
    let line = &k.source()[8 * CHUNK + 1].0;
    assert!(decor.lock().unwrap().last(&high.lang, high.every, high.doc, line).is_some(), "the line {line} has its last kinds");
}

// TICKET-10, VIEW-7 (D26-13): an ask of another document with the same text replaces the ask of
// the parse: the lines of that document get their last kinds, which are of their document.
#[test]
fn an_ask_of_another_document_replaces_the_ask() {
    let src = rust(10 * CHUNK);
    let named = |path: &str| {
        let mut k = Kept::code("rs").named(std::path::Path::new(path));
        k.update(&src, 80, None);
        k
    };
    let (a, b) = (ask_at(&named("/r/a.rs"), 9 * CHUNK, Some(0)), ask_at(&named("/r/b.rs"), 9 * CHUNK, Some(0)));
    assert_ne!(a.doc, b.doc, "two documents");
    let (filled, decor) = taken(&a, &b);
    assert_eq!(filled, Filled::New);
    assert!(decor.lock().unwrap().last(&b.lang, b.every, b.doc, &src[9 * CHUNK + 1].0).is_some(), "the lines of the second document have their last kinds");
}

// TICKET-10, DOC-3 (D26-13): a newer ask that comes after the last check of a fill, here a fill
// that finds each chunk and checks nothing, gets its parse: the parse goes on to it.
#[test]
fn an_ask_after_the_last_check_of_a_fill_gets_its_parse() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (near, far) = (ask_at(&k, 3 * CHUNK, Some(0)), ask_at(&k, 9 * CHUNK, Some(0)));
    let (id, ask) = decor.lock().unwrap().begin(&Highlight::Frame(vec![near.clone()])).pop().expect("a parse");
    assert_eq!(fill(&decor, &near), Filled::New, "the chunks of the first ask are in the cache");
    assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![far.clone()])).is_empty(), "the newer ask joins the parse");
    assert_eq!(run(&decor, id, ask), Filled::New, "the parse goes on to the newer ask");
    assert!(decor.lock().unwrap().covers(&far), "the newer window has its colors");
}

// TICKET-10, DOC-3 (D26-13): a parse that went on to a newer ask whose chunks the cache has since
// still answers New for the chunks that it parsed before: the window of its first ask gets its
// colors. The fill here parses, takes the newer ask after its check, and finds nothing for it.
#[test]
fn a_parse_that_goes_on_to_a_window_in_the_cache_answers_new() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (first, newer) = (ask_at(&k, 9 * CHUNK, Some(0)), ask_at(&k, 0, None));
    let (id, ask) = decor.lock().unwrap().begin(&Highlight::Frame(vec![first.clone()])).pop().expect("a parse");
    let fills = std::cell::Cell::new(0);
    let filled = super::run::run_with(&decor, id, ask, |decor, ask, wanted| {
        fills.set(fills.get() + 1);
        if *ask == first {
            assert!(wanted(), "the first ask is wanted");
            assert!(decor.lock().unwrap().begin(&Highlight::Frame(vec![newer.clone()])).is_empty(), "the newer ask joins the parse");
            Filled::New
        } else {
            Filled::Nothing
        }
    });
    assert_eq!((filled, fills.get()), (Filled::New, 2), "the parse went on to the newer ask and answers New");
}

// TICKET-10, DOC-3 (D26-12): the lines that a run has go to a newer ask only when they are of its
// text: after an edit, the frame of the new text takes no lines of the old one, and the parse asks
// for the lines of the new text.
#[test]
fn a_newer_ask_takes_no_lines_of_another_text() {
    let mut src = rust(10 * CHUNK);
    let old = ask_at(&kept(&src), 9 * CHUNK, Some(0));
    src[3 * CHUNK].0 = "let edited = 1;".into();
    let frame = ask_at(&kept(&src), 9 * CHUNK, None);
    let (filled, _) = taken(&old, &frame);
    assert!(matches!(filled, Filled::Lines { at: 0, .. }), "the parse asks for the lines of the new text: {filled:?}");
}

// TICKET-10, DOC-3 (D26-10, D26-12): the lines of an ask again stay with the run after a frame of
// the same window that came before them: the frame after them leaves the parse with the lines.
#[test]
fn the_frame_after_the_lines_keeps_them_with_the_run() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(10 * CHUNK));
    let (frame, lines) = (ask_at(&k, 9 * CHUNK, None), ask_at(&k, 9 * CHUNK, Some(0)));
    let (id, first) = decor.lock().unwrap().begin(&Highlight::Frame(vec![frame.clone()])).pop().expect("a parse");
    for highlight in [Highlight::Lines(vec![lines]), Highlight::Frame(vec![frame])] {
        assert!(decor.lock().unwrap().begin(&highlight).is_empty(), "the ask joins the parse");
    }
    assert_eq!(run(&decor, id, first), Filled::New, "the window has its colors");
}
