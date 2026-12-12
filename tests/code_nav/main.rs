//! The test binary `code_nav`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod code_comments;
mod code_hover;
mod code_keys;
mod code_navigation;
mod code_search;
mod history;
mod language_servers;
mod lsp_client;
