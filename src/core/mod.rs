//! The core of the TUI (ADR 0028): the model, `update`, the view and the jobs of the agent. It
//! does no IO and reads no clock; the runtime (`crate::runtime`, `crate::tui`) does.

pub mod agent;
pub mod shared;
pub mod app;
pub mod attention;
pub mod help;
pub mod hold;
pub mod images;
pub mod jobs;
pub mod background;
pub mod board_link;
pub mod docs;
pub mod editor;
pub mod chat_input;
pub use chat_input::window as chip_window;
pub mod meta;
pub mod music;
pub mod names;
pub mod picker;
pub use editor::read as reader;
pub mod recaps;
pub mod reviews;
pub mod side;
pub mod status;
pub use terms_io::choice as terms;
pub mod terms_io;
pub mod tips;
pub mod transcript;
pub mod titles;
pub mod version;
pub mod ui;
pub mod work;
