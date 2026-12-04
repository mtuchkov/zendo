//! One frame of the loop, and the cells and elements of the last frame.
use super::modes::cursor_shape;
use super::send;
use crate::core::app::{App, Msg};
use crate::runtime::{Executor, clock};
use anyhow::Result;

/// Why the loop draws: messages changed the model, or an animation needs one more frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Redraw {
    Messages,
    Frame,
}

impl Redraw {
    /// The message that the end of the draw gives the core. The end of a draw after messages
    /// ends the measurements of the actions (RESP-1); a frame of an animation calls no `update`
    /// (VIEW-10).
    pub(super) fn told(self) -> Option<Msg> {
        (self == Redraw::Messages).then_some(Msg::Drawn)
    }
}

/// One frame. The loop keeps its cells: the text of a mouse selection is read from them.
pub(super) fn draw(term: &mut ratatui::DefaultTerminal, app: &mut App, executor: &Executor, why: Redraw) -> Result<()> {
    // The frame has the size of the terminal as it is now: the model hears of a new size
    // before the draw, so that the layout of the model is the layout of the frame (LAYOUT-4).
    if let Some(size) = term.size().ok().filter(|size| *size != app.screen) {
        send(app, executor, Msg::Resize { width: size.width, height: size.height });
    }
    // After messages, the thread that the chat shows lays its window for this frame; a frame of
    // an animation sends no message (VIEW-10).
    if why == Redraw::Messages {
        send(app, executor, Msg::Frame);
    }
    let mut hits = Vec::new();
    let frame = term.draw(|f| hits = crate::core::app::fit::draw(app, f, clock::now()))?.buffer.clone();
    let mut shown = shown();
    shown.frame = Some(frame);
    shown.mouse.show(hits);
    drop(shown);
    if let Some(msg) = why.told() {
        send(app, executor, msg);
    }
    cursor_shape(app);
    Ok(())
}

/// What the terminal shows: the cells of the last frame, and its elements for the mouse.
#[derive(Default)]
pub(super) struct Shown {
    pub(super) frame: Option<ratatui::buffer::Buffer>,
    pub(super) mouse: crate::runtime::pointer::Mouse,
}

/// The last frame that the loop drew.
pub(super) fn shown() -> std::sync::MutexGuard<'static, Shown> {
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<Shown>> = std::sync::LazyLock::new(Default::default);
    SHOWN.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
