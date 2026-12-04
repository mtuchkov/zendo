//! The cache of the highlight of code (DOC-3, TICKET-9): its keys, its checkpoints, and the kinds
//! that the view puts on the rows.
use super::*;
use crate::text::markdown::plain;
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
