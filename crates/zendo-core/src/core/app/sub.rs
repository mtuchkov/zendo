//! The sources of events that the core listens to now (chapter 10 of the zendo book): a pure
//! function of the model. The runtime starts the source of a new subscription, stops the one
//! of a subscription that is gone, and the sources push their events as messages: the core
//! does not poll (SUB-1, SUB-2, SUB-3).
use super::{App, PathBuf};
use crate::core::app::{
    background, board, branch, files, lsp as app_lsp, syntax_question, tree as app_tree,
};
use crate::core::shared::disk::Look;
use crate::core::shared::tree as docs_tree;
use crate::core::{agent, codenav};
use std::iter;

/// One source of events. Its kind is its identity (SUB-4); what it holds tells the source what
/// to watch, and can change while the source runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    /// The facts of the disk beside the documents: the source looks once a second, and tells
    /// when what it sees is different.
    Disk(Look),
    /// The scans of the process tree, once a second, with the groups whose end the model waits
    /// for (ADR 0023).
    Procs(Vec<u32>),
    /// The screen of the terminal in slot `n`, while it shows: a snapshot comes when the
    /// program prints.
    Pty(usize),
    /// A subscription of the agent group: the journal of the message board and the processes of
    /// its posts, whose source also writes the heartbeat of this zendo (ADR 0021).
    Agent(agent::Sub),
    /// The files of the open tree: the source does the scan again from time to time, and tells
    /// when the result is different.
    Tree(docs_tree::Scan),
    /// A subscription of the code group: a language server of a checkout, while the group wants it
    /// to run; a new start is a new subscription (LSP-16). Its events come as messages.
    Code(codenav::Sub),
    /// The plugin folder of the syntaxes: the source tells when a syntax comes or changes there
    /// (SYNTAX-5).
    Syntaxes(PathBuf),
}

/// What the core listens to now.
pub fn subscriptions(app: &App) -> Vec<Sub> {
    // Once the core gave the notice of the quit, it listens to nothing more: the sources and the
    // language servers stop with the notice, not before (WRITE-46, SUB-2).
    if app.quit && app.leaving.noticed() {
        return Vec::new();
    }
    let disk = Sub::Disk(files::look(app, branch::branch_paths(app)));
    let screens = app.agent.shown_slots().into_iter().map(Sub::Pty);
    let tree = app_tree::tree_sub(app);
    let syntaxes = Sub::Syntaxes(syntax_question::plugins(app));
    iter::once(disk)
        .chain(iter::once(syntaxes))
        .chain(background::background_sub(app))
        .chain(board::board_sub(app))
        .chain(tree)
        .chain(screens)
        .chain(app_lsp::subs(app))
        .collect()
}
