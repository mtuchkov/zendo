//! What a server needs to start: the runtime makes it from what the core wants
//! (`runtime::codenav::lsp_servers`) and gives it to `session::run`. The core does not name it.

use crate::core::shared::lsp::Options;
use crate::core::shared::lsp::client::Limits;
use std::path::PathBuf;

/// What a server needs to start.
#[derive(Clone, Debug)]
pub struct Start {
    /// The name of the entry of `[lsp]`, as `rust`: the language id of the files.
    pub language: String,
    /// The program of the server and its arguments.
    pub command: Vec<String>,
    /// The checkout: the folder of the program, and the root of the code.
    pub root: PathBuf,
    pub limits: Limits,
    /// The `initializationOptions` of `initialize` (LSP-23).
    pub options: Option<Options>,
    /// The version of zendo that `initialize` names, which the root reads (ADR 0049).
    pub version: &'static str,
}
