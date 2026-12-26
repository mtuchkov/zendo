//! Language servers (docs/zendo/language-servers.md, docs/zendo/language-server-choice.md, ADR
//! 0037): the languages of a checkout, the programs of a server, and the client of the Language
//! Server Protocol: its processes, its pipes and its JSON-RPC. The values that the core uses are in
//! `core::shared::lsp`. A server is
//! optional: zendo works fully without one (LSP-1).

mod answers;
mod conn;
pub mod detect;
mod disk;
mod group;
mod messages;
pub mod programs;
pub mod progress;
mod queue;
pub(crate) mod session;
mod start;
mod symbols;
pub mod tokens;
mod wire;

pub use detect::{Bound, detected, detected_within};
pub use programs::{Programs, Server, System};
pub use start::Start;
