//! The core of the TUI (ADR 0028): the model, `update`, the view and the jobs of the agent. It
//! does no IO and reads no clock; the runtime (`crate::runtime`) does.

pub mod agent;
pub mod shared;
pub mod app;
pub mod attention;
pub mod watch_limit;
pub mod codex_trust;
pub mod syntax_ask;
pub mod help;
pub mod hold;
pub mod images;
pub mod jobs;
pub mod background;
pub mod base_pick;
pub mod board_link;
pub mod docs;
pub mod editor;
pub mod chat_input;
pub mod meta;
pub mod music;
pub mod names;
pub mod picker;
pub mod recaps;
pub mod reviews;
pub mod side;
pub mod side_chats;
pub mod status;
pub mod tabs;
pub mod terms_io;
pub mod tips;
pub mod transcript;
pub mod titles;
pub mod version;
pub mod ui;
pub mod work;
pub mod lsp;
