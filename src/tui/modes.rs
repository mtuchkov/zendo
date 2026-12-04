//! The modes of the terminal of zendo: paste, mouse, focus, the kitty keyboard protocol, and the
//! shape of the cursor.
use super::caret;
use crate::core::app::App;
use ratatui::crossterm::event::{DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste, EnableFocusChange, EnableMouseCapture};
use ratatui::crossterm::execute;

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

pub fn terminal_off() {
    use ratatui::crossterm::cursor::SetCursorStyle;
    use ratatui::crossterm::event::PopKeyboardEnhancementFlags;
    if KITTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let _ = execute!(std::io::stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = execute!(std::io::stdout(), DisableBracketedPaste, DisableMouseCapture, DisableFocusChange, SetCursorStyle::DefaultUserShape, ratatui::crossterm::style::Print(caret::RESET_COLOR));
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
static SHAPE: std::sync::Mutex<Option<caret::Caret>> = std::sync::Mutex::new(None);

/// The cursor: its shape and color for the pane with the keys and the float (FLOAT-16); written
/// only when it changes.
pub(super) fn cursor_shape(app: &App) {
    use crate::keys::Pane;
    use std::io::Write;
    let read = crate::core::app::input::key_pane(app) == Pane::Read && crate::core::app::info::reads(app, crate::core::app::Pass::Front);
    let want = caret::look(read, app.docs.writer().float().is_some());
    let mut last = SHAPE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if last.replace(want) != Some(want) {
        let mut out = std::io::stdout();
        let _ = out.write_all(caret::seq(want).as_bytes()).and_then(|()| out.flush());
    }
}
