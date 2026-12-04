//! The geometry of a change is the geometry of the whole document (DOC-2, DOC-7, BUDGET-1).
use super::super::{Change, Document};
use super::*;
use proptest::prelude::*;

/// The lines that a document is made of: each kind that markdown reads in its own way.
fn line() -> BoxedStrategy<String> {
    let lines = vec![
        "", "", "", "# Title", "## Section", "A paragraph of prose that is long enough to wrap at a narrow width.", "and the next line of it", "- an item",
        "  - a sub item", "> a quote", "```", "```rust", "fn main() {}", "| a | b |", "|---|---|", "| 1 | 2 |", "---", "key: value", "#tag #other",
        "Text with **bold**, `code` and a [link](http://x.y).",
    ];
    prop::sample::select(lines).prop_map(str::to_string).boxed()
}

/// The lines of a text of fences: a line moves the boundary of each fence after it (D27-2).
fn fence_line() -> BoxedStrategy<String> {
    prop::sample::select(vec!["", "", "```", "```", "fn main() {}", "text"]).prop_map(str::to_string).boxed()
}

/// A change of the document: a new text, an edit, an insert or a delete of one line, a window of
/// rows of the same text, a width, a head, annotations of lines with their rows: an ask with
/// reserved places, and an answer for other lines too (DOC-19, DOC-20).
#[derive(Clone, Debug)]
enum Step {
    Text(Vec<String>),
    Edit(usize, String),
    Insert(usize, String),
    Delete(usize),
    Window(usize),
    Width(usize),
    Head(usize),
    Annotate(Vec<(usize, usize)>),
}

/// A step with lines of `line`.
fn step(line: fn() -> BoxedStrategy<String>) -> impl Strategy<Value = Step> {
    prop_oneof![
        prop::collection::vec(line(), 0..80).prop_map(Step::Text),
        (any::<usize>(), line()).prop_map(|(i, l)| Step::Edit(i, l)),
        (any::<usize>(), line()).prop_map(|(i, l)| Step::Insert(i, l)),
        any::<usize>().prop_map(Step::Delete),
        (0usize..400).prop_map(Step::Window),
        (12usize..60).prop_map(Step::Width),
        (0usize..4).prop_map(Step::Head),
        prop::collection::vec((0usize..120, 0usize..3), 0..6).prop_map(Step::Annotate),
    ]
}

/// The rows that a change must make current: none for all of them, the top, or a screen far down,
/// whose blocks above are skimmed (DOC-10, D16-8).
fn limit() -> impl Strategy<Value = Option<usize>> {
    prop_oneof![Just(None), Just(Some(0)), (0usize..400).prop_map(Some)]
}

/// The text `src` after the step `step`; the other steps keep it.
fn edited(src: &mut Vec<String>, step: &Step) {
    let at = |i: usize, n: usize| i % n.max(1);
    match step.clone() {
        Step::Text(lines) => *src = lines,
        Step::Edit(i, l) if !src.is_empty() => {
            let i = at(i, src.len());
            src[i] = l;
        }
        Step::Insert(i, l) => src.insert(at(i, src.len() + 1), l),
        Step::Delete(i) if !src.is_empty() => {
            src.remove(at(i, src.len()));
        }
        _ => {}
    }
}

/// The document after the steps `steps` from the text `lines`, at the path `path`, each step with
/// its limit and checked against the geometry of the whole document.
fn walk(path: &str, lines: Vec<String>, steps: Vec<(Step, Option<usize>)>) -> Result<(), TestCaseError> {
    let (mut src, mut width, mut head, mut key) = (lines, 30, 2, 1u64);
    let change = |src: &[String], width, head: usize, key, limit: Option<std::ops::Range<usize>>| {
        let src = src.iter().map(|l| (l.clone(), crate::text::markdown::Mark::None)).collect();
        Change { key, path: path.into(), src, width, head: (0..head).map(|i| format!("head {i}")).collect(), limit, live: None }
    };
    let mut doc = Document::update(None, change(&src, width, head, key, Some(0..40)));
    for (step, limit) in steps {
        edited(&mut src, &step);
        match step {
            Step::Width(w) => width = w,
            Step::Head(h) => head = h,
            _ => {}
        }
        let limit = match step {
            Step::Window(row) => Some(row..row + 30),
            _ => {
                key += 1;
                limit.map(|row| row..row + 40)
            }
        };
        if let Step::Annotate(places) = &step {
            annotate(&mut doc, places);
            is_whole(&doc, head, &step, &None)?;
        }
        doc = Document::update(Some(doc), change(&src, width, head, key, limit.clone()));
        is_whole(&doc, head, &step, &limit)?;
    }
    Ok(())
}

/// The core asks for annotations with the places `places` reserved, and the answer fills them and
/// adds one more row above the line after each (DOC-19, DOC-20).
fn annotate(doc: &mut Document, places: &[(usize, usize)]) {
    doc.ask_annotations(places);
    let (ticket, version) = doc.annotations_asked().expect("an ask");
    let row = |line: usize| crate::text::markdown::Annotation { line, rows: vec![crate::text::ink::Row::whole(&format!("note {line}"), crate::text::ink::Ink::default())], click: line as u64 };
    let annotations = places.iter().flat_map(|(line, _)| [row(*line), row(line + 1)]).collect();
    doc.annotated(super::super::Annotated { path: doc.path().to_path_buf(), ticket, version, annotations });
}

/// The geometry of `doc` is the geometry of its whole document under `head` rows of the head.
fn is_whole(doc: &Document, head: usize, step: &Step, limit: &Option<std::ops::Range<usize>>) -> Result<(), TestCaseError> {
    let g = doc.geometry();
    let heads: Vec<String> = (0..head).map(|i| format!("head {i}")).collect();
    let (text, rows, code, note) = whole(doc.kept(), &heads);
    prop_assert_eq!(&g.text, &text, "the rows after {:?} up to {:?}", step, limit);
    prop_assert_eq!(&g.rows, &rows, "the row of each line after {:?} up to {:?}", step, limit);
    prop_assert_eq!(&g.code, &code, "the code rows after {:?} up to {:?}", step, limit);
    prop_assert_eq!(&g.note, &note, "the rows of annotations after {:?} up to {:?}", step, limit);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-2, DOC-7, DOC-19, BUDGET-1: after each new text, edit, insert and delete of one line,
    // window, width, head and annotations, with no limit, at the top and far down, the geometry that a change makes from the
    // one of before is the geometry of the whole document, of a note and of a code file.
    #[test]
    fn the_geometry_of_a_change_is_the_geometry_of_the_whole(lines in prop::collection::vec(line(), 0..120), steps in prop::collection::vec((step(line), limit()), 1..12), code in any::<bool>()) {
        walk(if code { "/r/src/a.rs" } else { "/r/docs/notes/2026-11-20-a.md" }, lines, steps)?;
    }

    // DOC-2, DOC-7 (D27-2): the same in a note of fences, whose edits move the boundary of each
    // fence after them: the rows keep their text and turn from code to prose.
    #[test]
    fn the_geometry_of_a_change_of_fences_is_the_geometry_of_the_whole(lines in prop::collection::vec(fence_line(), 0..40), steps in prop::collection::vec((step(fence_line), limit()), 1..8)) {
        walk("/r/docs/notes/2026-11-20-a.md", lines, steps)?;
    }
}

/// The steps `steps` from the text `lines` of a note, each checked against the whole document.
fn walked(lines: &[&str], steps: Vec<(Step, Option<usize>)>) {
    let lines = lines.iter().map(|l| l.to_string()).collect();
    walk("/r/docs/notes/2026-11-20-a.md", lines, steps).unwrap_or_else(|e| panic!("{e}"));
}

// DOC-2, DOC-7 (D27-2): an edit of the last line of a note closes the fence above it: the row of
// that line keeps its text, an empty row, and is no more code, and the geometry has the code rows of
// the whole document; also after lines put in above, when the rows of before are moved.
#[test]
fn an_edit_that_closes_a_fence_makes_the_code_rows_again() {
    let lines: Vec<&str> = [vec![""; 8], vec!["```"], vec![""; 7]].concat();
    walked(&lines, vec![(Step::Edit(15, "```".into()), None)]);
    let inserts = vec![(Step::Insert(0, String::new()), None), (Step::Insert(0, String::new()), None), (Step::Edit(17, "```".into()), None)];
    walked(&lines, inserts);
}

// DOC-2, DOC-7 (D27-2): the rows of before are of an earlier update than the last one when one
// change renders the blocks twice; the rows are then made again, and the edit of the first render
// is in them.
#[test]
fn the_rows_of_an_older_update_are_made_again() {
    let text: String = (0..300).map(|i| format!("paragraph {i} has five words\n\n")).collect();
    let (head, mut k) = (vec!["head".to_string()], Kept::new(true));
    k.update(&crate::text::markdown::plain(&text), 30, None);
    let before = Rc::new(geometry(None, &k, &head, 1, None));
    let edited = text.replacen("paragraph 290 has", "paragraph 290 now has", 1);
    k.update(&crate::text::markdown::plain(&edited), 30, None);
    k.extend(0..10);
    let g = geometry(Some(before), &k, &head, 2, None);
    assert_eq!((g.text, g.rows, g.code, g.note), whole(&k, &head), "the rows of the whole document");
}
