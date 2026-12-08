//! A note whose many lines are one paragraph (C31b): the model renders it in blocks of a bounded
//! size, so a key in it stays within the budget.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

const NOTE: &str = "docs/notes/2026-11-20-a.md";

// BUDGET-1, DOC-7 (C31b): in a note of one paragraph of 10,000 lines, the keys that move a page,
// start write mode and type each take the time of a small block, not of the paragraph. A debug
// build took 15 to 30 ms for each, and 310 to 800 ms when the paragraph was one block: the bound
// leaves a wide margin for a loaded machine. The way back to read mode saves the whole text, a
// cost of the size of the note (C31), not of the paragraph: it is not timed here.
#[tokio::test]
async fn keys_in_a_long_paragraph_stay_small() {
    let lines: String = (0..10_000).map(|i| format!("line {i} of the note with some words in it\n")).collect();
    let root = repo("long-paragraph", &[(NOTE, &format!("# A\n\n{lines}"))]);
    let mut a = app(&root);
    a.open_file(root.join(NOTE));
    draw(&mut a, 120, 40);
    for code in [KeyCode::PageDown, KeyCode::Char('i'), KeyCode::Char('x'), KeyCode::Esc, KeyCode::PageDown] {
        let timed = code != KeyCode::Esc;
        let start = Instant::now();
        let commands = a.commands_of(zendo::core::app::Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), zendo::runtime::clock::now());
        draw(&mut a, 120, 40);
        let took = start.elapsed();
        a.perform_now(commands);
        assert!(!timed || took < Duration::from_millis(300), "{code:?} took {took:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}
