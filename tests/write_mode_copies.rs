//! The bytes that write mode allocates on a long note (BUDGET-1, DOC-1): `i`, also after a save, a
//! draw and a save copy no line of the note, and a save makes the text of the file once. A counting
//! allocator sees each copy, also a clone that no counter of the models names.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use zendo::core::app::{Focus, Msg};
use zendo::runtime::Driver as App;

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

/// The app at the end of a note of `n` paragraphs in read mode, the root, and the bytes of the note.
fn at_the_end(n: usize, name: &str) -> (App, std::path::PathBuf, usize) {
    let paragraphs: Vec<String> = (0..n).map(|i| format!("paragraph {i}")).collect();
    let text = format!("# A\n\n{}", paragraphs.join("\n\n"));
    let root = repo(&format!("write-copies-{name}-{n}"), &[(A, &text)]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 80, height: 50 });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    (a, root, text.len())
}

/// The bytes that `step` allocates on this thread.
fn bytes_of<R>(step: impl FnOnce() -> R) -> (usize, R) {
    let before = ALLOCATED.with(Cell::get);
    let out = step();
    (ALLOCATED.with(Cell::get) - before, out)
}

/// The bytes of the note of `n` paragraphs, and the bytes that `i` allocates at its end.
fn bytes_of_i(n: usize) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, "i");
    let (bytes, ()) = bytes_of(|| key(&mut a, KeyCode::Char('i')));
    let screen = draw(&mut a, 80, 50);
    assert!(screen.iter().any(|row| row.contains(&format!("paragraph {}", n - 1))), "the end of the note shows: {screen:#?}");
    assert_eq!(a.docs.writer().mode(), zendo::core::app::Mode::Write, "`i` starts write mode");
    let _ = std::fs::remove_dir_all(&root);
    (len, bytes)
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

/// The bytes of the note, and the bytes that `i` allocates after a round of write mode with the
/// typed keys `typed` and Esc, whose save is on disk.
fn bytes_of_i_after_a_save(n: usize, typed: &[KeyCode]) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, &format!("i-again-{}", typed.len()));
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::End);
    typed.iter().for_each(|code| key(&mut a, *code));
    key(&mut a, KeyCode::Esc);
    assert!(std::fs::read_to_string(root.join(A)).unwrap().ends_with(&format!("paragraph {}x\n", n - 1)), "the save is on disk");
    draw(&mut a, 80, 50);
    let (bytes, ()) = bytes_of(|| key(&mut a, KeyCode::Char('i')));
    assert_eq!(a.docs.writer().mode(), zendo::core::app::Mode::Write, "`i` starts write mode");
    assert_eq!(a.docs.writer().editor().lines.last().map(String::as_str), Some(format!("paragraph {}x", n - 1).as_str()), "write mode goes on from the saved text");
    let _ = std::fs::remove_dir_all(&root);
    (len, bytes)
}

// BUDGET-1, UNDO-4, UNDO-16 (A6R-21): `i` after a save goes on with the stored loglet of the
// note, whose head is the text that the editor holds: the loglet takes the text with no copy, and
// no join or compare of the text tells that the file did not change. So does `i` after a save that
// trimmed the end of the text.
#[tokio::test]
async fn write_mode_after_a_save_starts_with_no_copy_of_the_note() {
    for typed in [&[KeyCode::Char('x')][..], &[KeyCode::Char('x'), KeyCode::Enter]] {
        let (short, at_short) = bytes_of_i_after_a_save(20_000, typed);
        let (long, at_long) = bytes_of_i_after_a_save(80_000, typed);
        assert!(at_long < long / 4, "{typed:?}: `i` allocates {at_long} bytes; the note has {long}");
        assert!(at_long.abs_diff(at_short) < (long - short) / 20, "{typed:?}: `i` allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}");
    }
}

/// The bytes of the note, and the bytes that a draw of write mode allocates at its end.
fn bytes_of_a_draw(n: usize) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, "draw");
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 80, 50);
    let (bytes, screen) = bytes_of(|| draw(&mut a, 80, 50));
    assert!(screen.iter().any(|row| row.contains(&format!("paragraph {}", n - 1))), "the end of the note shows: {screen:#?}");
    let _ = std::fs::remove_dir_all(&root);
    (len, bytes)
}

// BUDGET-1 (A6R-22): a draw of write mode reads the note that it shows, and copies none of it: the
// bytes that it allocates do not grow with the note.
#[tokio::test]
async fn a_draw_of_write_mode_copies_no_note() {
    let (short, at_short) = bytes_of_a_draw(20_000);
    let (long, at_long) = bytes_of_a_draw(80_000);
    assert!(at_long < long, "a draw allocates {at_long} bytes; the note has {long}");
    assert!(at_long.abs_diff(at_short) < (long - short) / 20, "a draw allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}");
}

/// The bytes of the note, and the bytes that the core allocates for a save and for Esc after a
/// typed key at its end: the steps of the core alone, with no write of the runtime.
fn bytes_of_a_save(n: usize) -> (usize, usize, usize) {
    let (mut a, root, len) = at_the_end(n, "save");
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::End);
    key(&mut a, KeyCode::Char('x'));
    let (save, ()) = bytes_of(|| a.alone(zendo::core::app::files::save));
    a.settle();
    key(&mut a, KeyCode::Char('y'));
    let at = a.now();
    let esc = Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    let (esc, cmds) = bytes_of(|| a.alone(|app, _| zendo::core::app::step::update(app, esc, at)));
    a.perform_now(cmds);
    assert!(std::fs::read_to_string(root.join(A)).unwrap().ends_with(&format!("paragraph {}xy\n", n - 1)), "the save is on disk");
    let _ = std::fs::remove_dir_all(&root);
    (len, save, esc)
}

// BUDGET-1, WRITE-13, UNDO-16 (A6R-23): a save makes the text of the file once, from the lines of
// the editor, and each part that keeps it shares it: the loglet, the library, the write that
// waits, the store of the loglets and the command of the write hold no copy, and the hash of the
// base is made by the runtime. The bytes that the core allocates for a save, an autosave or Esc
// are at most one text of the note.
#[tokio::test]
async fn a_save_sends_no_copy_of_the_note() {
    let (short, save_short, esc_short) = bytes_of_a_save(20_000);
    let (long, save_long, esc_long) = bytes_of_a_save(80_000);
    for (what, at_short, at_long) in [("a save", save_short, save_long), ("Esc", esc_short, esc_long)] {
        assert!(at_long < long + long / 4, "{what} allocates {at_long} bytes; the note has {long}");
        assert!(at_long.saturating_sub(at_short) < (long - short) + (long - short) / 4, "{what} allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}");
    }
}
