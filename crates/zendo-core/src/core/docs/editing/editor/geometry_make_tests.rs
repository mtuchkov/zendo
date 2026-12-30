//! The geometry of a change is the geometry of the whole document (DOC-2, DOC-7, BUDGET-1).
use super::super::{Change, Document};
use super::{Kept, Rc, geometry, whole};
use crate::core::shared::editor_io;
use crate::text::editor::Editor;
use crate::text::ink::Ink;
use crate::text::markdown::Annotation;
use crate::text::memo;
use crate::text::{ink, markdown};
use proptest::prelude::{
    BoxedStrategy, Just, ProptestConfig, Strategy, TestCaseError, any, prop, prop_assert_eq,
    prop_oneof, proptest,
};
use proptest::test_runner::RngSeed;
use std::ops::Range;
use std::{cell, iter, mem};
use zendo_test_support::testing;

/// The lines that a document is made of: each kind that markdown reads in its own way.
fn line() -> BoxedStrategy<String> {
    let lines = vec![
        "",
        "",
        "",
        "# Title",
        "## Section",
        "A paragraph of prose that is long enough to wrap at a narrow width.",
        "and the next line of it",
        "- an item",
        "  - a sub item",
        "> a quote",
        "```",
        "```rust",
        "fn main() {}",
        "| a | b |",
        "|---|---|",
        "| 1 | 2 |",
        "---",
        "key: value",
        "#tag #other",
        "Text with **bold**, `code` and a [link](http://x.y).",
    ];
    prop::sample::select(lines).prop_map(str::to_string).boxed()
}

/// The lines of a text of fences: a line moves the boundary of each fence after it (D27-2).
fn fence_line() -> BoxedStrategy<String> {
    prop::sample::select(vec!["", "", "```", "```", "fn main() {}", "text"])
        .prop_map(str::to_string)
        .boxed()
}

/// A change of the document: a new text, an edit, an insert or a delete of one line, a window of
/// rows of the same text, a width, a head, annotations of lines with their rows: an ask with
/// reserved places, and an answer for other lines too (DOC-19, DOC-20); edits of lines in write
/// mode, at another width, and the way back to read mode.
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
    Write(Vec<(usize, String)>),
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
        prop::collection::vec((any::<usize>(), line()), 0..4).prop_map(Step::Write),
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
/// its limit and checked against the geometry of the whole document. A change of the text of before
/// comes with the stamp of the text and no lines, as read mode sends it.
fn walk(
    path: &str,
    lines: Vec<String>,
    steps: Vec<(Step, Option<usize>)>,
) -> Result<(), TestCaseError> {
    let (mut src, mut width, mut head, mut key) = (lines, 30, 2, 1u64);
    let sent = cell::Cell::new(None);
    let change = |src: &[String], width, head: usize, key, limit: Option<Range<usize>>| {
        let body = Some(editor_io::Body {
            stamp: memo::stamp(src),
            held: false,
            plain: false,
        });
        let lines = if sent.replace(body) == body {
            Vec::new()
        } else {
            src.iter()
                .map(|l| (l.clone(), markdown::Mark::None))
                .collect()
        };
        Change {
            key,
            path: path.into(),
            src: lines,
            body,
            width,
            head: (0..head).map(|i| format!("head {i}")).collect(),
            limit,
            live: None,
        }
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
            is_fresh(&doc, &src, width, &step)?;
        }
        if let Step::Write(edits) = &step {
            (doc, src) = written(doc, (path, &src, width + 3), edits, &mut key);
            // Read mode has a key of its own.
            key += 1;
            sent.set(None);
        }
        doc = Document::update(Some(doc), change(&src, width, head, key, limit.clone()));
        is_whole(&doc, head, &step, &limit)?;
        is_fresh(&doc, &src, width, &step)?;
    }
    Ok(())
}

/// The document `doc` of the text `src` in write mode at the path `path` and at `width`, after each
/// edit `edits` of a line of the editor, and the lines of the editor (DOC-7).
fn written(
    mut doc: Document,
    (path, src, width): (&str, &[String], usize),
    edits: &[(usize, String)],
    key: &mut u64,
) -> (Document, Vec<String>) {
    let mut e = Editor::new(&src.join("\n"));
    let write = |doc, e: &Editor, key: u64| {
        let change = Change {
            key,
            path: path.into(),
            src: Vec::new(),
            body: None,
            width,
            head: vec![],
            limit: Some(0..40),
            live: None,
        };
        Document::written(Some(doc), change, e)
    };
    *key += 1;
    doc = write(doc, &e, *key);
    for (i, line) in edits {
        let row = i % e.lines.len();
        e.set_line(row, line.clone());
        *key += 1;
        doc = write(doc, &e, *key);
    }
    (doc, e.lines.clone())
}

/// The core asks for annotations with the places `places` reserved, and the answer fills them and
/// adds one more row above the line after each (DOC-19, DOC-20).
fn annotate(doc: &mut Document, places: &[(usize, usize)]) {
    doc.reserve(places);
    let row = |line: usize| {
        Annotation::new(
            line,
            vec![ink::Row::whole(&format!("note {line}"), Ink::default())],
            line as u64,
        )
    };
    doc.annotate(
        places
            .iter()
            .flat_map(|(line, _)| [row(*line), row(line + 1)])
            .collect(),
    );
}

/// The geometry of `doc` is the geometry of its whole document under `head` rows of the head.
fn is_whole(
    doc: &Document,
    head: usize,
    step: &Step,
    limit: &Option<Range<usize>>,
) -> Result<(), TestCaseError> {
    let g = doc.geometry();
    let heads: Vec<String> = (0..head).map(|i| format!("head {i}")).collect();
    let (text, rows, code, note, cont) = whole(doc.kept(), &heads);
    prop_assert_eq!(
        &g.text,
        &text,
        "the rows after {:?} up to {:?}",
        step,
        limit
    );
    prop_assert_eq!(
        &g.rows,
        &rows,
        "the row of each line after {:?} up to {:?}",
        step,
        limit
    );
    prop_assert_eq!(
        &g.code,
        &code,
        "the code rows after {:?} up to {:?}",
        step,
        limit
    );
    prop_assert_eq!(
        &g.note,
        &note,
        "the rows of annotations after {:?} up to {:?}",
        step,
        limit
    );
    prop_assert_eq!(
        &g.cont,
        &cont,
        "the continued rows (PANES-70) after {:?} up to {:?}",
        step,
        limit
    );
    Ok(())
}

/// The rows of the blocks of `doc`, the text `src` at `width`, are the rows of a new document of
/// that text with the annotations of `doc` put in at once, when each block of `doc` is current;
/// else the sums of the rows of its blocks are the rows that its blocks have (D28-1, D28-2).
fn is_fresh(
    doc: &Document,
    src: &[String],
    width: usize,
    step: &Step,
) -> Result<(), TestCaseError> {
    let kept = doc.kept();
    let sums: Vec<usize> = (0..=kept.block_count())
        .map(|i| kept.start_of(i).1)
        .collect();
    let rows = (0..kept.block_count()).map(|i| kept.text_rows_in(i..i + 1).count());
    let made: Vec<usize> = iter::once(0)
        .chain(rows.scan(0, |sum, n| Some(mem::replace(sum, *sum + n) + n)))
        .collect();
    prop_assert_eq!(
        &sums,
        &made,
        "the sums of the rows of the blocks after {:?}",
        step
    );
    if !kept.current_in(0..kept.totals().0) {
        return Ok(());
    }
    let mut fresh = if kept.is_code() {
        Kept::code("rs")
    } else {
        Kept::new(true)
    };
    fresh.update(
        &src.iter()
            .map(|l| (l.clone(), markdown::Mark::None))
            .collect::<Vec<_>>(),
        width,
        None,
    );
    fresh.annotate(kept.annotations().to_vec());
    prop_assert_eq!(
        whole(kept, &[]),
        whole(&fresh, &[]),
        "the rows of a new document after {:?}",
        step
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 300,
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(testing::proptest_seed()),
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
    let inserts = vec![
        (Step::Insert(0, String::new()), None),
        (Step::Insert(0, String::new()), None),
        (Step::Edit(17, "```".into()), None),
    ];
    walked(&lines, inserts);
}

// DOC-2, DOC-7 (D27-2): the rows of before are of an earlier update than the last one when one
// change renders the blocks twice; the rows are then made again, and the edit of the first render
// is in them.
#[test]
fn the_rows_of_an_older_update_are_made_again() {
    let text: String = (0..300)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect();
    let (head, mut k) = (vec!["head".to_string()], Kept::new(true));
    k.update(&markdown::plain(&text), 30, None);
    let before = Rc::new(geometry(None, &k, &head, 1, None));
    let edited = text.replacen("paragraph 290 has", "paragraph 290 now has", 1);
    k.update(&markdown::plain(&edited), 30, None);
    k.extend(0..10);
    let g = geometry(Some(before), &k, &head, 2, None);
    assert_eq!(
        (g.text, g.rows, g.code, g.note, g.cont),
        whole(&k, &head),
        "the rows of the whole document"
    );
}

// DOC-2, DOC-7 (D27-7): a delete among blocks of equal lines takes an old block away under the
// limit; the old blocks before it are then not at their distance of before from the end, and the
// geometry takes no rows of before for them: it is the geometry of the whole document.
#[test]
fn a_block_taken_away_ends_the_blocks_of_before_at_the_end() {
    let lines: Vec<String> = [
        vec![""; 26],
        vec!["b", "", "", "a", "", "", "a"],
        vec![""; 18],
    ]
    .concat()
    .into_iter()
    .map(str::to_string)
    .collect();
    let change = |src: &[String], key, limit| {
        let src = src
            .iter()
            .map(|l| (l.clone(), markdown::Mark::None))
            .collect();
        Change {
            key,
            path: "/r/src/a.rs".into(),
            src,
            body: None,
            width: 20,
            head: vec![],
            limit: Some(limit),
            live: None,
        }
    };
    let doc = Document::update(None, change(&lines, 1, 0..10));
    let mut after = lines.clone();
    after.drain(27..30);
    let doc = Document::update(Some(doc), change(&after, 2, 0..11));
    is_whole(&doc, 0, &Step::Delete(27), &Some(0..11)).unwrap_or_else(|e| panic!("{e}"));
}

// DOC-19, BUDGET-1 (D28-7): an answer of many annotations, which moves the rows of before once
// into new rows, gives the geometry of the whole document and of a new document: new places,
// reserved places, a change of size and annotations that go.
#[test]
fn a_large_answer_gives_the_rows_of_the_whole() {
    let src: Vec<String> = (0..300)
        .map(|i| {
            if i % 7 == 0 {
                String::new()
            } else {
                format!("line {i} of a paragraph that wraps at a narrow width")
            }
        })
        .collect();
    for path in ["/r/src/a.rs", "/r/docs/notes/2026-11-20-a.md"] {
        let lines = src
            .iter()
            .map(|l| (l.clone(), markdown::Mark::None))
            .collect();
        let mut doc = Document::update(
            None,
            Change {
                key: 1,
                path: path.into(),
                src: lines,
                body: None,
                width: 24,
                head: vec!["head 0".into()],
                limit: None,
                live: None,
            },
        );
        let note = |line: usize, n: usize| {
            Annotation::new(
                line,
                vec![ink::Row::whole(&format!("note {line}"), Ink::default()); n],
                1,
            )
        };
        doc.annotate(
            (0..300)
                .step_by(3)
                .map(|line| note(line, 1 + line % 3))
                .collect(),
        );
        doc.reserve(
            &(1..300)
                .step_by(5)
                .map(|line| (line, 2))
                .collect::<Vec<_>>(),
        );
        doc.annotate(
            (0..300)
                .step_by(6)
                .map(|line| note(line, line % 4))
                .collect(),
        );
        is_whole(&doc, 1, &Step::Annotate(vec![]), &None).unwrap_or_else(|e| panic!("{e}"));
        is_fresh(&doc, &src, 24, &Step::Annotate(vec![])).unwrap_or_else(|e| panic!("{e}"));
    }
}

// DOC-2, BUDGET-1 (A6R-1): a new head of the same text, as the recap shown or hidden at the end of
// a long note, puts the rows of the new head in place of the rows of the old one: the rows of the
// text stay where they are, and the work does not grow with the length of the note.
#[test]
fn a_new_head_moves_no_row_of_the_text() {
    let moved = |n: usize| {
        let lines: Vec<(String, markdown::Mark)> = markdown::plain(
            &(0..n)
                .map(|i| format!("paragraph {i} has five words\n\n"))
                .collect::<String>(),
        );
        let change = |key: u64, head: usize, end: usize| Change {
            key,
            path: "/r/docs/notes/2026-11-20-a.md".into(),
            src: lines.clone(),
            body: None,
            width: 30,
            head: (0..head).map(|i| format!("head {i}")).collect(),
            limit: Some(end - 60..end),
            live: None,
        };
        let doc = Document::update(None, change(1, 1, 60));
        let end = doc.geometry().text.len();
        let doc = Document::update(Some(doc), change(2, 1, end));
        let before = super::super::column::rows_moved();
        let doc = Document::update(Some(doc), change(3, 3, end));
        let work = super::super::column::rows_moved() - before;
        is_whole(&doc, 3, &Step::Head(3), &None).unwrap_or_else(|e| panic!("{e}"));
        work
    };
    let (short, long) = (moved(2_000), moved(20_000));
    assert!(
        short <= 4 * 1024,
        "the rows of the chunks of the head: {short}"
    );
    assert_eq!(short, long, "the same work in a note ten times as long");
}

// DOC-2, BUDGET-1 (A6R-1): read mode sends a new head or a new width of the text of before, as the
// recap shown or hidden or a resize at the end of a long note, with the stamp of the text and no
// lines: the change compares and copies no line, and makes the rows of the whole document.
#[test]
fn a_new_key_of_the_same_text_reads_no_line() {
    let read = |n: usize| {
        let lines = markdown::plain(
            &(0..n)
                .map(|i| format!("paragraph {i} has five words\n\n"))
                .collect::<String>(),
        );
        let change = |key: u64,
                      (head, width): (usize, usize),
                      src: Vec<(String, markdown::Mark)>,
                      end: usize| {
            Change {
                key,
                path: "/r/docs/notes/2026-11-20-a.md".into(),
                src,
                body: Some(editor_io::Body {
                    stamp: 7,
                    held: false,
                    plain: false,
                }),
                width,
                head: (0..head).map(|i| format!("head {i}")).collect(),
                limit: Some(end.saturating_sub(60)..end),
                live: None,
            }
        };
        let doc = Document::update(None, change(1, (1, 30), lines.clone(), 60));
        let end = doc.geometry().text.len();
        let doc = Document::update(Some(doc), change(2, (1, 30), Vec::new(), end));
        let before = markdown::lines_read();
        let doc = Document::update(Some(doc), change(3, (3, 30), Vec::new(), end));
        is_whole(&doc, 3, &Step::Head(3), &None).unwrap_or_else(|e| panic!("{e}"));
        let doc = Document::update(Some(doc), change(4, (3, 24), Vec::new(), end));
        let read = markdown::lines_read() - before;
        is_whole(&doc, 3, &Step::Width(24), &None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(doc.kept().line_count(), lines.len(), "the text of before");
        read
    };
    assert_eq!(
        (read(2_000), read(20_000)),
        (0, 0),
        "no line compared or copied"
    );
}

/// The work of a change: the lines compared or copied, the rows moved in the chunks of the rows,
/// the blocks rendered.
fn work_of(doc: &Document, before: (usize, usize, usize)) -> (usize, usize, usize) {
    let now = (
        markdown::lines_read(),
        super::super::column::rows_moved(),
        doc.renders(),
    );
    (now.0 - before.0, now.1 - before.1, now.2 - before.2)
}

/// The work of a typed key and of the way back to read mode at the end of a note of `n`
/// paragraphs that the editor of the note pane holds, after End and write mode.
fn back_from_write_mode(n: usize) -> ((usize, usize, usize), (usize, usize, usize)) {
    let text: String = (0..n)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect();
    let path = "/r/docs/notes/2026-11-20-a.md";
    let change = |key: u64, stamp: Option<u64>, end: usize| {
        let body = stamp.map(|stamp| editor_io::Body {
            stamp,
            held: true,
            plain: false,
        });
        Change {
            key,
            path: path.into(),
            src: Vec::new(),
            body,
            width: 30,
            head: vec!["head 0".into()],
            limit: Some(end.saturating_sub(60)..end),
            live: None,
        }
    };
    let mut e = Editor::new(&text);
    let doc = Document::held(None, change(1, Some(1), 60), &e);
    let end = doc.geometry().text.len();
    let doc = Document::held(Some(doc), change(1, Some(1), end), &e);
    let mut e2 = Editor::new(&text).after(e.version());
    mem::swap(&mut e, &mut e2);
    let doc = Document::written(Some(doc), change(2, None, end), &e);
    let last = e.lines.len() - 3;
    let before = (
        markdown::lines_read(),
        super::super::column::rows_moved(),
        doc.renders(),
    );
    e.set_line(last, format!("{} and more", e.lines[last]));
    let doc = Document::written(Some(doc), change(3, None, end), &e);
    let typed = work_of(&doc, before);
    let before = (
        markdown::lines_read(),
        super::super::column::rows_moved(),
        doc.renders(),
    );
    let doc = Document::held(Some(doc), change(4, Some(2), end), &e);
    let back = work_of(&doc, before);
    is_whole(&doc, 1, &Step::Write(vec![]), &None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        doc.kept().line_count(),
        e.lines.len(),
        "the lines of the editor"
    );
    (typed, back)
}

// DOC-1, DOC-7, BUDGET-1 (A6R-6): at the end of a long note, a typed key in write mode and Esc back
// to read mode compare and copy only the lines that changed, render only the blocks of the window,
// and keep the rows of read mode of before write mode where the blocks stay: the work does not
// grow with the length of the note, and the rows are the rows of the whole document.
#[test]
fn the_way_back_from_write_mode_at_the_end_works_in_its_window() {
    let (short, long) = (back_from_write_mode(2_000), back_from_write_mode(20_000));
    assert_eq!(
        (short.0.0, short.0.2, short.1.0, short.1.2),
        (long.0.0, long.0.2, long.1.0, long.1.2),
        "the lines and the blocks: {short:?} and {long:?}"
    );
    assert!(
        long.1.1 <= 4 * 1024,
        "the rows of the chunks of the window: {long:?}"
    );
    assert!(
        short.1.0 <= 10 && short.1.2 <= 60,
        "the lines that changed, the blocks of the window: {short:?}"
    );
}
