//! The values of the language servers that the core and the client share (ADR 0037, ADR 0028): the
//! entries of `[lsp]`, the choice of a repository, the commands and the events of a client, the
//! places and the symbols of its answers, and the columns. They are data and pure functions; the
//! processes of the servers, their pipes and the JSON-RPC are in `lsp` and in
//! `runtime::codenav::lsp_client` (CORE-1).

pub mod choice;
pub mod client;
pub mod entry;
pub mod position;
pub mod shows;
pub mod values;

pub use choice::{Choice, Listed, expand};
pub use entry::{Entry, Language, Options, language_of, languages, problem};
