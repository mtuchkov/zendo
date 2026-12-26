//! One parse for each run at a time while the loop of the UI sends frames (TICKET-10, DOC-3,
//! BUDGET-1): the orders of the windows and of the frames in which the asks with the lines of a run
//! once livelocked (D25-8, D26-10, D26-12) each get their colors in one run of each window.
use super::{Ask, Decor, Filled, Highlight, Mutex, fill_while, run_with};
use crate::text::decor::CHUNK;
use crate::text::decor::tests::{ask_at, kept, rust};
use crate::text::decor::text::Text;
use crate::text::highlight;
use crate::text::markdown::Kept;
use std::cell::Cell;
use std::sync::Arc;

/// The frames of the loop of the UI with the asks `frame(i)` of its frame `i`: one that starts the
/// parses, one right after it, one before each check of a parse while fewer than `busy` frames
/// came, and one after the answers, until a frame starts no parse. The answer and the number of
/// fills of each parse.
fn loop_of_ui(
    decor: &Mutex<Decor>,
    frame: &dyn Fn(usize) -> Vec<Ask>,
    busy: usize,
) -> Vec<(Filled, usize)> {
    let n = Cell::new(0);
    let next = || {
        n.set(n.get() + 1);
        Highlight::Frame(frame(n.get() - 1))
    };
    let mut answers = Vec::new();
    for _ in 0..8 {
        let runs = decor.lock().unwrap().begin(&next());
        if runs.is_empty() {
            return answers;
        }
        assert!(
            decor.lock().unwrap().begin(&next()).is_empty(),
            "the frame right after the ask joins the parse"
        );
        for (id, ask) in runs {
            let fills = Cell::new(0);
            let filled = run_with(decor, id, ask, |d, a, wanted| {
                fills.set(fills.get() + 1);
                fill_while(d, a, &mut || {
                    if n.get() < busy {
                        assert!(
                            d.lock().unwrap().begin(&next()).is_empty(),
                            "a frame while the parse runs joins it"
                        );
                    }
                    wanted()
                })
            });
            answers.push((filled, fills.get()));
        }
    }
    panic!("the windows settle in eight frames: {answers:?}");
}

/// The windows of the rows `rows` of a rust file of 40 chunks in the loop of the UI with a frame
/// before each check of a parse: the answers, the lines parsed, and whether the cache has each
/// window after them.
fn windows(rows: &[usize]) -> (Vec<(Filled, usize)>, usize, bool) {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    let asks: Vec<Ask> = rows.iter().map(|row| ask_at(&k, *row)).collect();
    let parsed = highlight::parsed();
    let answers = loop_of_ui(&decor, &|_| asks.clone(), 1_000);
    let covered = asks.iter().all(|a| decor.lock().unwrap().covers(a));
    (answers, highlight::parsed() - parsed, covered)
}

// TICKET-10, DOC-3, BUDGET-1 (D26-10): one window at the end of a file, with a frame of the same
// window right after the ask and before each chunk, gets its colors in one run of one fill: the
// frames do not stop the parse, and each line is parsed once.
#[test]
fn one_window_gets_its_colors_in_one_run_while_frames_come() {
    let (answers, parsed, covered) = windows(&[39 * CHUNK]);
    assert_eq!(answers, vec![(Filled::New, 1)]);
    assert_eq!(
        (parsed, covered),
        (40 * CHUNK, true),
        "each line once, the window in the cache"
    );
}

// TICKET-10, DOC-3, BUDGET-1 (D26-12): two windows of one run, the end first and the middle last,
// as the note pane and the preview of the find panel on one file: each run answers New in one fill,
// at most one run for each window, each line once, and both windows get their colors.
#[test]
fn two_windows_end_then_middle_get_their_colors_while_frames_come() {
    let (answers, parsed, covered) = windows(&[39 * CHUNK, 20 * CHUNK]);
    assert!(
        answers.len() <= 2 && answers.iter().all(|a| *a == (Filled::New, 1)),
        "{answers:?}"
    );
    assert_eq!(
        (parsed, covered),
        (40 * CHUNK, true),
        "each line once, both windows in the cache"
    );
}

// TICKET-10, DOC-3, BUDGET-1 (D26-12): the order of the review that livelocked, the middle first and
// the end last: one run of one fill colors both windows.
#[test]
fn two_windows_middle_then_end_get_their_colors_while_frames_come() {
    let (answers, parsed, covered) = windows(&[20 * CHUNK, 39 * CHUNK]);
    assert_eq!(answers, vec![(Filled::New, 1)]);
    assert_eq!(
        (parsed, covered),
        (40 * CHUNK, true),
        "each line once, both windows in the cache"
    );
}

// TICKET-10, DOC-3, BUDGET-1 (D26-10): a window that scrolls up while the parse of its run runs,
// eight rows a frame for a hundred frames from the end of the file: the parse goes on to each newer
// window once it is in another chunk, answers New, parses no line twice, and the window where the
// scroll stops has its colors.
#[test]
fn a_scroll_while_the_parse_runs_gets_its_colors() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    let at = |i: usize| ask_at(&k, 39 * CHUNK - 8 * i.min(100));
    let parsed = highlight::parsed();
    let answers = loop_of_ui(&decor, &|i| vec![at(i)], 100);
    assert!(
        !answers.is_empty()
            && answers
                .iter()
                .all(|(filled, fills)| *filled == Filled::New && *fills <= 14),
        "{answers:?}"
    );
    assert!(highlight::parsed() - parsed <= 40 * CHUNK, "no line twice");
    assert!(
        decor.lock().unwrap().covers(&at(100)),
        "the window where the scroll stops has its colors"
    );
}

// TICKET-10, BUDGET-1, ASYNC-4 (D26-14): the asks of a frame copy no line: two asks of one model
// share its text, and the parse that `begin` starts and the newer ask that its run takes hold the
// same text.
#[test]
fn begin_copies_no_line_of_the_text() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(40 * CHUNK));
    let (end, middle) = (ask_at(&k, 39 * CHUNK), ask_at(&k, 20 * CHUNK));
    assert!(
        Arc::ptr_eq(&end.text, &middle.text),
        "one text for both asks"
    );
    let (id, ask) = decor
        .lock()
        .unwrap()
        .begin(&Highlight::Frame(vec![end.clone()]))
        .pop()
        .expect("a parse");
    assert!(
        Arc::ptr_eq(&ask.text, &end.text),
        "the parse holds the text of the model"
    );
    assert!(
        decor
            .lock()
            .unwrap()
            .begin(&Highlight::Frame(vec![middle.clone()]))
            .is_empty()
    );
    assert!(
        Arc::ptr_eq(&decor.lock().unwrap().runs[&id].ask.text, &k_text(&k)),
        "the newer ask too"
    );
}

/// The text that the model `k` keeps.
fn k_text(k: &Kept) -> Text {
    let run = k.code_runs(0..1).pop().expect("the run of the file");
    k.run_text(&run, 0)
}

// TICKET-10, DOC-3 (D26-17): a parse that stopped because no window wanted its run goes on when a
// frame wants the run again before the parse ends: the window gets its colors with no other
// message. The first fill here sees a frame with no window before its check, stops, and a frame of
// the window comes before it returns.
#[test]
fn a_parse_that_stopped_goes_on_when_a_frame_wants_it_again() {
    let decor = Mutex::new(Decor::default());
    let k = kept(&rust(3 * CHUNK));
    let window = ask_at(&k, 2 * CHUNK);
    let (id, ask) = decor
        .lock()
        .unwrap()
        .begin(&Highlight::Frame(vec![window.clone()]))
        .pop()
        .expect("a parse");
    let fills = Cell::new(0);
    let filled = run_with(&decor, id, ask, |d, a, wanted| {
        fills.set(fills.get() + 1);
        if fills.get() > 1 {
            return fill_while(d, a, wanted);
        }
        assert!(
            d.lock()
                .unwrap()
                .begin(&Highlight::Frame(Vec::new()))
                .is_empty(),
            "a frame with no window"
        );
        assert!(!wanted(), "no window wants the run: the parse stops");
        assert!(
            d.lock()
                .unwrap()
                .begin(&Highlight::Frame(vec![window.clone()]))
                .is_empty(),
            "the window joins the run"
        );
        Filled::Nothing
    });
    assert_eq!(
        (filled, fills.get()),
        (Filled::New, 2),
        "the parse went on and answers New"
    );
    assert!(
        decor.lock().unwrap().covers(&window),
        "the window has its colors"
    );
}
