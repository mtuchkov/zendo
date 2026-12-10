//! The modes of the terminal of zendo: paste, mouse, focus, the kitty keyboard protocol, and the
//! shape of the cursor.
use super::caret;
use crate::core::app::App;
use ratatui::crossterm::event::{DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste, EnableFocusChange, EnableMouseCapture};
use ratatui::crossterm::{execute, queue};

/// CAN: the terminal drops an escape sequence that it has not ended.
const CANCEL: u8 = 0x18;

/// Paste, mouse, and the kitty keyboard protocol where the terminal has it: then ctrl-i is not tab,
/// and shift-enter is not enter.
pub fn terminal_on() {
    use ratatui::crossterm::event::{KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
    let _ = execute!(std::io::stdout(), EnableBracketedPaste, EnableMouseCapture, EnableFocusChange);
    if ratatui::crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false) {
        let _ = execute!(std::io::stdout(), PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES | KeyboardEnhancementFlags::REPORT_EVENT_TYPES));
        KITTY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The modes of zendo go off, and the cursor shows (S81-9), in one write: first a cancel of a
/// sequence that a frame left open (FAIL-8).
pub fn terminal_off() {
    use ratatui::crossterm::cursor::{SetCursorStyle, Show};
    use ratatui::crossterm::event::PopKeyboardEnhancementFlags;
    use std::io::Write;
    let mut off = vec![CANCEL];
    if KITTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let _ = queue!(off, PopKeyboardEnhancementFlags);
    }
    let _ = queue!(off, DisableBracketedPaste, DisableMouseCapture, DisableFocusChange, SetCursorStyle::DefaultUserShape, ratatui::crossterm::style::Print(caret::RESET_COLOR), Show);
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(&off).and_then(|()| stdout.flush());
    drop(stdout);
    // A panic of the loop inside `cursor_shape` holds the lock: the hook of the panic does not wait.
    match SHAPE.try_lock() {
        Ok(mut shape) => *shape = None,
        Err(std::sync::TryLockError::Poisoned(shape)) => *shape.into_inner() = None,
        Err(std::sync::TryLockError::WouldBlock) => {}
    }
}

/// The terminal has the kitty keyboard protocol: ctrl-shift-s is not ctrl-s.
pub fn kitty() -> bool {
    KITTY.load(std::sync::atomic::Ordering::Relaxed)
}

static KITTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SHAPE: std::sync::Mutex<Option<crate::core::ui::caret::Caret>> = std::sync::Mutex::new(None);

/// The cursor: its shape and color for the pane with the keys and the float (FLOAT-16); written
/// to `out`, the bytes of the loop for the terminal, only when it changes.
pub(super) fn cursor_shape(app: &App, out: &mut impl std::io::Write) {
    let want = crate::core::ui::caret::caret(app);
    let mut last = SHAPE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if last.replace(want) != Some(want) {
        let _ = out.write_all(caret::seq(want).as_bytes()).and_then(|()| out.flush());
    }
}
