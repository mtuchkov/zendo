//! Language servers (docs/zendo/language-servers.md, docs/zendo/language-server-choice.md, ADR
//! 0037): the entries of `[lsp]`, the choice of a repository, the languages of a checkout, and the
//! programs of a server, and the client of the Language Server Protocol. A server is
//! optional: zendo works fully without one (LSP-1).

mod answers;
pub mod choice;
pub mod client;
mod conn;
mod disk;
pub mod detect;
pub mod entry;
mod messages;
pub mod position;
pub mod programs;
pub mod progress;
mod queue;
mod session;
mod symbols;
pub mod tokens;
mod wire;

pub use choice::{Choice, config_lines, expand, set_choice, tilde};
pub use detect::{Bound, detected, detected_within};
pub use entry::{Entry, Language, Options, language_of, languages, problem};
pub use programs::{Programs, Server, System};
