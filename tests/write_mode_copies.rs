//! The bytes that write mode allocates on a long note (BUDGET-1, DOC-1): `i`, also after a save, a
//! draw and a save copy no line of the note, and a save makes the text of the file once. A counting
//! allocator sees each copy, also a clone that no counter of the models names; the counters of the
//! hashes, the diffs and the saves see the work of a save on the loop.

mod common;
use common::{app, draw, key, repo};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::PathBuf;
use std::{array, fs};
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, Msg, fit};
use zendo::core::docs::{EditorPlain, PlainMsg};

use zendo::runtime::platform::Driver as App;
use zendo::text::decor::Decor;
use zendo::text::editor::SPARE_FROM;
use zendo::text::note_hash;
use zendo::text::{editor, ot};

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
fn at_the_end(n: usize, name: &str) -> (App, PathBuf, usize) {
    let paragraphs: Vec<String> = (0..n).map(|i| format!("paragraph {i}")).collect();
    let text = format!("# A\n\n{}", paragraphs.join("\n\n"));
    let root = repo(&format!("write-copies-{name}-{n}"), &[(A, &text)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    (a, root, text.len())
}

/// The bytes that `run` allocates on this thread.
fn bytes_of<R>(run: impl FnOnce() -> R) -> (usize, R) {
    let before = ALLOCATED.with(Cell::get);
    let out = run();
    (ALLOCATED.with(Cell::get) - before, out)
}

/// The bytes of the note of `n` paragraphs, and the bytes that `i` allocates at its end.
fn bytes_of_i(n: usize) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, "i");
    let (bytes, ()) = bytes_of(|| key(&mut a, KeyCode::Char('i')));
    let screen = draw(&mut a, 80, 50);
    assert!(
        screen
            .iter()
            .any(|row| row.contains(&format!("paragraph {}", n - 1))),
        "the end of the note shows: {screen:#?}"
    );
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "`i` starts write mode"
    );
    let _ = fs::remove_dir_all(&root);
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
    assert!(
        at_long < long / 4,
        "`i` allocates {at_long} bytes; the note has {long}"
    );
    assert!(
        at_long.abs_diff(at_short) < (long - short) / 20,
        "`i` allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}"
    );
}

/// The bytes of the note, and the bytes that `i` allocates after a round of write mode with the
/// typed keys `typed` and Esc, whose save is on disk.
fn bytes_of_i_after_a_save(n: usize, typed: &[KeyCode]) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, &format!("i-again-{}", typed.len()));
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::End);
    typed.iter().for_each(|code| key(&mut a, *code));
    key(&mut a, KeyCode::Esc);
    assert!(
        fs::read_to_string(root.join(A))
            .unwrap()
            .ends_with(&format!("paragraph {}x\n", n - 1)),
        "the save is on disk"
    );
    draw(&mut a, 80, 50);
    let (bytes, ()) = bytes_of(|| key(&mut a, KeyCode::Char('i')));
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "`i` starts write mode"
    );
    assert_eq!(
        query::docs(&a)
            .writer()
            .editor()
            .lines
            .last()
            .map(String::as_str),
        Some(format!("paragraph {}x", n - 1).as_str()),
        "write mode goes on from the saved text"
    );
    let _ = fs::remove_dir_all(&root);
    (len, bytes)
}

// BUDGET-1, UNDO-4, UNDO-16 (A6R-21): `i` after a save goes on with the stored loglet of the
// note, whose head is the text that the editor holds: the loglet takes the text with no copy, and
// no join or compare of the text tells that the file did not change. So does `i` after a save that
// trimmed the end of the text.
#[tokio::test]
async fn write_mode_after_a_save_starts_with_no_copy_of_the_note() {
    for typed in [
        &[KeyCode::Char('x')][..],
        &[KeyCode::Char('x'), KeyCode::Enter],
    ] {
        let (short, at_short) = bytes_of_i_after_a_save(20_000, typed);
        let (long, at_long) = bytes_of_i_after_a_save(80_000, typed);
        assert!(
            at_long < long / 4,
            "{typed:?}: `i` allocates {at_long} bytes; the note has {long}"
        );
        assert!(
            at_long.abs_diff(at_short) < (long - short) / 20,
            "{typed:?}: `i` allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}"
        );
    }
}

/// The bytes that the view allocates for a draw of the model as it is, the least of three draws.
/// The view alone counts: a draw of the driver first does the messages that came, and a message
/// that comes at its own time, as the screen of a terminal under load, is no work of the draw
/// (TIS-20).
fn bytes_of_the_view(a: &App, (width, height): (u16, u16)) -> usize {
    let decor = Decor::default();
    let mut terminal = ratatui::Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut view = || {
        terminal
            .draw(|frame| drop(fit::draw(a, frame, a.now(), &decor)))
            .unwrap();
    };
    view();
    (0..3)
        .map(|_| bytes_of(&mut view).0)
        .min()
        .unwrap_or_default()
}

/// The bytes of the note, and the bytes that a draw of write mode allocates at its end.
fn bytes_of_a_draw(n: usize) -> (usize, usize) {
    let (mut a, root, len) = at_the_end(n, "draw");
    key(&mut a, KeyCode::Char('i'));
    let screen = draw(&mut a, 80, 50);
    assert!(
        screen
            .iter()
            .any(|row| row.contains(&format!("paragraph {}", n - 1))),
        "the end of the note shows: {screen:#?}"
    );
    let bytes = bytes_of_the_view(&a, (80, 50));
    let _ = fs::remove_dir_all(&root);
    (len, bytes)
}

// BUDGET-1 (A6R-22, TIS-20): a draw of write mode reads the note that it shows, and copies none of
// it: the bytes that the view allocates do not grow with the note.
#[tokio::test]
async fn a_draw_of_write_mode_copies_no_note() {
    let (short, at_short) = bytes_of_a_draw(20_000);
    let (long, at_long) = bytes_of_a_draw(80_000);
    assert!(
        at_long < long,
        "a draw allocates {at_long} bytes; the note has {long}"
    );
    assert!(
        at_long.abs_diff(at_short) < (long - short) / 20,
        "a draw allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}"
    );
}

/// What a step of the core costs on this thread: the bytes that it allocates, the bytes of notes
/// that it hashes or counts the lines of, the bytes of bases that it hashes, the bytes that its
/// diffs scan, and the lines that its saves take one by one.
#[derive(Clone, Copy, Debug)]
struct Cost {
    allocated: usize,
    read: usize,
    digested: usize,
    scanned: usize,
    joined: usize,
}

fn counters() -> [usize; 5] {
    [
        ALLOCATED.with(Cell::get),
        note_hash::bytes_read(),
        note_hash::bytes_digested(),
        ot::bytes_scanned(),
        editor::lines_joined(),
    ]
}

/// What `run` costs on this thread.
fn cost_of<R>(run: impl FnOnce() -> R) -> (Cost, R) {
    let before = counters();
    let out = run();
    let after = counters();
    let [allocated, read, digested, scanned, joined] = array::from_fn(|i| after[i] - before[i]);
    (
        Cost {
            allocated,
            read,
            digested,
            scanned,
            joined,
        },
        out,
    )
}

/// The bytes of the note, and what the core costs for a save and for Esc after a typed key at its
/// end: the steps of their messages, whose commands wait, with no write of the runtime.
fn cost_of_a_save(n: usize) -> (usize, Cost, Cost) {
    let (mut a, root, len) = at_the_end(n, "save");
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::End);
    key(&mut a, KeyCode::Char('x'));
    let save_msg = Msg::docs(PlainMsg::Editor(EditorPlain::Save));
    let (save, ()) = cost_of(|| a.send_waiting(save_msg));
    a.settle();
    key(&mut a, KeyCode::Char('y'));
    let at = a.now();
    let esc = Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    let (esc, ()) = cost_of(|| a.send_waiting_at(esc, at));
    a.settle();
    assert!(
        fs::read_to_string(root.join(A))
            .unwrap()
            .ends_with(&format!("paragraph {}xy\n", n - 1)),
        "the save is on disk"
    );
    let _ = fs::remove_dir_all(&root);
    (len, save, esc)
}

// BUDGET-1, WRITE-13, UNDO-16 (A6R-23): a save makes the text of the file once, from the lines of
// the editor, and each part that keeps it shares it: the loglet, the library, the write that
// waits, the store of the loglets and the command of the write hold no copy, and the hash of the
// base is made by the runtime. The bytes that the core allocates for a save, an autosave or Esc
// are at most one text of the note.
#[tokio::test]
async fn a_save_sends_no_copy_of_the_note() {
    let (short, save_short, esc_short) = cost_of_a_save(20_000);
    let (long, save_long, esc_long) = cost_of_a_save(80_000);
    for (what, at_short, at_long) in [
        ("a save", save_short.allocated, save_long.allocated),
        ("Esc", esc_short.allocated, esc_long.allocated),
    ] {
        assert!(
            at_long < long + long / 4,
            "{what} allocates {at_long} bytes; the note has {long}"
        );
        assert!(
            at_long.saturating_sub(at_short) < (long - short) + (long - short) / 4,
            "{what} allocates {at_short} bytes for {short} bytes of note, {at_long} for {long}"
        );
    }
}

// BUDGET-1, WRITE-13 (A6R-40): the base of the write of a save is the text that the library
// shares, which the runtime compares with the file: the core makes no hash of it, for a save and
// for Esc.
#[tokio::test]
async fn a_save_in_the_core_makes_no_hash_of_its_base() {
    for n in [20_000, 80_000] {
        let (_, save, esc) = cost_of_a_save(n);
        assert_eq!(
            (save.digested, esc.digested),
            (0, 0),
            "the core hashes the base of a save of {n} paragraphs"
        );
    }
}

// BUDGET-1, UNDO-16 (A6R-42): a save works in the size of its change on the loop. The library takes
// the text with the count of its lines that the save made, and the runtime makes its hash: the core
// hashes and counts no byte of the note. The save takes one by one only the lines that changed
// since the write mode began or the last save, and copies the rest from the text of that save.
// After a save, the next one makes its text in the bytes of an older text, and its diff scans only
// the change; the first save after `i` counts the chars of the note once.
#[tokio::test]
async fn a_save_in_the_core_works_in_the_size_of_its_change() {
    let (short, save_short, esc_short) = cost_of_a_save(20_000);
    let (long, save_long, esc_long) = cost_of_a_save(80_000);
    for (what, cost) in [
        ("a save", save_short),
        ("a save", save_long),
        ("Esc", esc_short),
        ("Esc", esc_long),
    ] {
        assert_eq!(
            cost.read, 0,
            "{what} hashes or counts the lines of the note: {cost:?}"
        );
        assert!(
            cost.joined < 10,
            "{what} takes the lines one by one: {cost:?}"
        );
    }
    assert!(
        esc_long.scanned < 1_000 && esc_long.scanned.abs_diff(esc_short.scanned) < 100,
        "the diff of Esc after a save scans {} bytes of {short}, {} of {long}",
        esc_short.scanned,
        esc_long.scanned
    );
    assert!(
        esc_long.allocated < long / 4
            && esc_long.allocated.abs_diff(esc_short.allocated) < (long - short) / 20,
        "Esc after a save allocates {} bytes of {short}, {} of {long}",
        esc_short.allocated,
        esc_long.allocated
    );
}

// BUDGET-1 (A6R-42): `i` on a document of `SPARE_FROM` bytes or more asks the runtime for room for
// the text of its first save, with its pages: that save allocates no text on the loop.
#[tokio::test]
async fn the_first_save_of_a_large_document_takes_room_made_off_the_loop() {
    let (len, save, _) = cost_of_a_save(SPARE_FROM / 16);
    assert!(len >= SPARE_FROM, "the note has {len} bytes");
    assert!(
        save.allocated < len / 4,
        "the first save allocates {} bytes; the note has {len}",
        save.allocated
    );
}
