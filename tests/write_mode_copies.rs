//! The bytes that the start of write mode allocates (BUDGET-1, DOC-1): `i` on the text that the
//! note pane holds copies no line of the note. A counting allocator sees each copy, also a clone
//! that no counter of the models names.

mod common;
use common::*;
use ratatui::crossterm::event::KeyCode;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use zendo::core::app::{Focus, Msg};

/// The system allocator, which counts the bytes that each thread allocates.
struct Counting;

thread_local! {
    static ALLOCATED: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: each call goes to the system allocator with the same arguments; the count is a cell of
// the thread, which allocates nothing.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATED.with(|n| n.set(n.get() + layout.size()));
        // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` comes from `alloc` of this allocator with `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATED.with(|n| n.set(n.get() + new_size.saturating_sub(layout.size())));
        // SAFETY: the caller keeps the contract of `GlobalAlloc::realloc`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

const A: &str = "docs/notes/2026-11-20-a.md";

/// The bytes of the note of `n` paragraphs, and the bytes that `i` allocates at its end.
fn bytes_of_i(n: usize) -> (usize, usize) {
    let paragraphs: Vec<String> = (0..n).map(|i| format!("paragraph {i}")).collect();
    let text = format!("# A\n\n{}", paragraphs.join("\n\n"));
    let root = repo(&format!("write-copies-{n}"), &[(A, &text)]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 50 });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    let before = ALLOCATED.with(Cell::get);
    key(&mut a, KeyCode::Char('i'));
    let bytes = ALLOCATED.with(Cell::get) - before;
    let screen = draw(&mut a, 80, 50);
    assert!(screen.iter().any(|row| row.contains(&format!("paragraph {}", n - 1))), "the end of the note shows: {screen:#?}");
    assert_eq!(a.docs.writer().mode(), zendo::core::app::Mode::Write, "`i` starts write mode");
    let _ = std::fs::remove_dir_all(&root);
    (text.len(), bytes)
}

// BUDGET-1, DOC-1 (A6R-11, A6R-12): `i` at the end of a long note starts write mode on the editor
// that holds the text: no join and no split of the text, no clone of its lines for the cursor map,
// and no copy for the loglet. The bytes that it allocates do not grow with the note, and are far
// below the bytes of the note.
#[tokio::test]
async fn write_mode_starts_with_no_copy_of_the_note() {
    let (short, at_short) = bytes_of_i(20_000);
    let (long, at_long) = bytes_of_i(80_000);
    assert!(at_long < long / 4, "`i` allocates {at_long} bytes; the note has {long}");
    assert!(at_long.abs_diff(at_short) < (long - short) / 20, "`i` allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}");
}
