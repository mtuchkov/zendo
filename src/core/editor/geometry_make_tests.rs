//! The geometry of a change is the geometry of the whole document (DOC-2, DOC-7, BUDGET-1).
use super::super::{Change, Document};
use super::*;
use proptest::prelude::*;

/// The lines that a document is made of: each kind that markdown reads in its own way.
fn line() -> impl Strategy<Value = String> {
    let lines = vec![
        "", "", "", "# Title", "## Section", "A paragraph of prose that is long enough to wrap at a narrow width.", "and the next line of it", "- an item",
        "  - a sub item", "> a quote", "```", "```rust", "fn main() {}", "| a | b |", "|---|---|", "| 1 | 2 |", "---", "key: value", "#tag #other",
        "Text with **bold**, `code` and a [link](http://x.y).",
    ];
    prop::sample::select(lines).prop_map(str::to_string)
}

/// A change of the document: a new text, a window of rows of the same text, a width, a head.
#[derive(Clone, Debug)]
enum Step {
    Text(Vec<String>),
    Window(usize),
    Width(usize),
    Head(usize),
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        prop::collection::vec(line(), 0..80).prop_map(Step::Text),
        (0usize..200).prop_map(Step::Window),
        (12usize..60).prop_map(Step::Width),
        (0usize..4).prop_map(Step::Head),
    ]
}

/// The document after the steps `steps` from the text `lines`, at the path `path`, each step
/// checked against the geometry of the whole document.
fn walk(path: &str, lines: Vec<String>, steps: Vec<Step>) -> Result<(), TestCaseError> {
    let (mut src, mut width, mut head, mut key) = (lines, 30, 2, 1u64);
    let change = |src: &[String], width, head: usize, key, limit: Option<std::ops::Range<usize>>| {
        let src = src.iter().map(|l| (l.clone(), crate::text::markdown::Mark::None)).collect();
        Change { key, path: path.into(), src, width, head: (0..head).map(|i| format!("head {i}")).collect(), limit, live: None }
    };
    let mut doc = Document::update(None, change(&src, width, head, key, Some(0..40)));
    for step in steps {
        let limit = match step.clone() {
            Step::Window(row) => Some(row..row + 30),
            Step::Text(lines) => {
                src = lines;
                Some(0..40)
            }
            Step::Width(w) => {
                width = w;
                Some(0..40)
            }
            Step::Head(h) => {
                head = h;
                Some(0..40)
            }
        };
        if !matches!(step, Step::Window(_)) {
            key += 1;
        }
        doc = Document::update(Some(doc), change(&src, width, head, key, limit));
        let g = doc.geometry();
        let heads: Vec<String> = (0..head).map(|i| format!("head {i}")).collect();
        let (text, rows, code) = whole(doc.kept(), &heads);
        prop_assert_eq!(&g.text, &text, "the rows after {:?}", step);
        prop_assert_eq!(&g.rows, &rows, "the row of each line after {:?}", step);
        prop_assert_eq!(&g.code, &code, "the code rows after {:?}", step);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: proptest::test_runner::RngSeed::Fixed(std::env::var("PROPTEST_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x5eed)),
        ..ProptestConfig::default()
    })]

    // DOC-2, DOC-7, BUDGET-1: after each new text, window, width and head, the geometry that a change
    // makes from the one of before is the geometry of the whole document, of a note and of a code
    // file.
    #[test]
    fn the_geometry_of_a_change_is_the_geometry_of_the_whole(lines in prop::collection::vec(line(), 0..120), steps in prop::collection::vec(step(), 1..12), code in any::<bool>()) {
        walk(if code { "/r/src/a.rs" } else { "/r/docs/notes/2026-11-20-a.md" }, lines, steps)?;
    }
}
