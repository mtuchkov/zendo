//! Setup and state: the config, the fonts, the notes repo sync, the repo state. `zendo setup` and
//! `zendo doctor` are in the root, which names this module with doctor in it (ADR 0049).
pub mod answers;
pub mod codex_trust;
pub mod config;
pub mod exe;
pub mod fonts;
pub mod logs;
pub mod state;
pub mod sync;
