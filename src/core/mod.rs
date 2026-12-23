//! The core of the TUI (ADR 0028): the model, `update`, the view and the jobs of the agent. It
//! does no IO and reads no clock; the runtime (`crate::runtime`) does.

pub mod agent;
pub mod app;
pub mod codenav;
pub mod codex_trust;
pub mod copies;
pub mod docs;
pub mod ending;
pub mod fonts;
pub mod help;
pub mod key_seq;
pub mod leaving;
pub mod look;
pub mod media;
pub mod picker;
pub mod pointer;
pub mod rekey;
pub mod shared;
pub mod side;
pub mod status;
pub mod syntax_ask;
pub mod tips;
pub mod ui;
pub mod version;
pub mod watch_limit;
