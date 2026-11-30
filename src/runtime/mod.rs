//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns.
pub mod clock;
mod driver;
mod executor;
pub mod perform;
mod perform_files;
pub mod services;
pub mod sources;

pub use driver::Driver;
pub use executor::Executor;

/// The text of a mouse selection in the cells of `frame`, as a message. A frame of another size
/// than the selection knows has no text for it.
pub fn screen_text(frame: Option<&ratatui::buffer::Buffer>, selection: &crate::text::select::Selection) -> crate::app::Msg {
    let shown = frame.filter(|frame| frame.area.union(selection.rect) == frame.area);
    let text = shown.map(|frame| selection.text(frame)).unwrap_or_default();
    crate::app::Msg::ScreenText { text, chat: selection.chat }
}

/// The facts of the machine that the core shows: the runtime reads them once, at the start.
pub fn machine() -> crate::app::Machine {
    crate::app::Machine { version: crate::setup::doctor::help_version(), dates: crate::text::editor::DateFormat::system() }
}
