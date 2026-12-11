//! Language servers (docs/zendo/language-servers.md, docs/zendo/language-server-choice.md, ADR
//! 0036): the entries of `[lsp]`, the choice of a repository, the languages of a checkout, and the
//! programs of a server. A server is optional: zendo works fully without one (LSP-1).

pub mod choice;
pub mod detect;
pub mod entry;
pub mod programs;

pub use choice::{Choice, config_lines, expand, set_choice, tilde};
pub use detect::{Bound, detected, detected_within};
pub use entry::{Entry, Language, language_of, languages, problem};
pub use programs::{Programs, Server, System};
