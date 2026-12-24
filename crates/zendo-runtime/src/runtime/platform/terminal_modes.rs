//! The modes of the terminal of zendo: paste, mouse, focus, the kitty keyboard protocol, and the
//! shape of the cursor.
use super::caret;
use crate::core::app::App;
use crate::core::ui::caret as ui_caret;
use crate::core::ui::caret::Caret;
use ratatui::crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture,
};
use ratatui::crossterm::style::Print;
use ratatui::crossterm::{execute, queue, terminal};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, TryLockError};

/// CAN: the terminal drops an escape sequence that it has not ended.
const CANCEL: u8 = 0x18;

/// Paste, mouse, and the kitty keyboard protocol where the terminal has it: then ctrl-i is not tab,
/// and shift-enter is not enter.
pub fn terminal_on() {
    use ratatui::crossterm::event::{KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
    let _ = execute!(
        io::stdout(),
        EnableBracketedPaste,
        EnableMouseCapture,
        EnableFocusChange
    );
    if terminal::supports_keyboard_enhancement().unwrap_or(false) {
        let _ = execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            )
        );
        KITTY.store(true, Ordering::Relaxed);
    }
}

/// The modes of zendo go off, and the cursor shows (S81-9), in one write: first a cancel of a
/// sequence that a frame left open (FAIL-8).
pub fn terminal_off() {
    use ratatui::crossterm::cursor::{SetCursorStyle, Show};
    use ratatui::crossterm::event::PopKeyboardEnhancementFlags;
    use std::io::Write;
    let mut off = vec![CANCEL];
    if KITTY.swap(false, Ordering::Relaxed) {
        let _ = queue!(off, PopKeyboardEnhancementFlags);
    }
    let _ = queue!(
        off,
        DisableBracketedPaste,
        DisableMouseCapture,
        DisableFocusChange,
        SetCursorStyle::DefaultUserShape,
        Print(caret::RESET_COLOR),
        Show
    );
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(&off).and_then(|()| stdout.flush());
    drop(stdout);
    // A panic of the loop inside `cursor_shape` holds the lock: the hook of the panic does not wait,
    // and it must not panic, so a poisoned lock, which only a test makes, is left as it is.
    match SHAPE.try_lock() {
        Ok(mut shape) => *shape = None,
        Err(TryLockError::Poisoned(_) | TryLockError::WouldBlock) => {}
    }
}

/// The terminal has the kitty keyboard protocol: ctrl-shift-s is not ctrl-s.
pub fn kitty() -> bool {
    KITTY.load(Ordering::Relaxed)
}

static KITTY: AtomicBool = AtomicBool::new(false);
static SHAPE: Mutex<Option<Caret>> = Mutex::new(None);

/// The cursor: its shape and color for the pane with the keys and the float (FLOAT-16); written
/// to `out`, the bytes of the loop for the terminal, only when it changes.
pub(super) fn cursor_shape(app: &App, out: &mut impl io::Write) {
    let want = ui_caret::caret(app);
    let mut last = SHAPE.lock().unwrap();
    if last.replace(want) != Some(want) {
        let _ = out
            .write_all(caret::seq(want).as_bytes())
            .and_then(|()| out.flush());
    }
}
