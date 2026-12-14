//! The sources of events that the core listens to now (chapter 10 of the zendo book): a pure
//! function of the model. The runtime starts the source of a new subscription, stops the one
//! of a subscription that is gone, and the sources push their events as messages: the core
//! does not poll (SUB-1, SUB-2, SUB-3).
use super::{App, BoardWatch, PathBuf};

/// One source of events. Its kind is its identity (SUB-4); what it holds tells the source what
/// to watch, and can change while the source runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Sub {
    /// The facts of the disk beside the documents: the source looks once a second, and tells
    /// when what it sees is different.
    Disk(crate::docs::disk::Look),
    /// The scans of the process tree, once a second, with the groups whose end the model waits
    /// for (ADR 0023).
    Procs(Vec<u32>),
    /// The screen of the terminal in slot `n`, while it shows: a snapshot comes when the
    /// program prints.
    Pty(usize),
    /// The journal of the message board and the processes of its posts; the source also writes
    /// the heartbeat of this zendo.
    Board(BoardWatch),
    /// The files of the open tree: the source does the scan again from time to time, and tells
    /// when the result is different.
    Tree(crate::docs::tree::Scan),
    /// A language server of a checkout, while the core wants it to run: a new start is a new
    /// subscription (LSP-16). Its events come as messages.
    Lsp(crate::core::lsp::Wanted),
    /// The plugin folder of the syntaxes: the source tells when a syntax comes or changes there
    /// (SYNTAX-5).
    Syntaxes(PathBuf),
}

/// What the core listens to now.
pub fn subscriptions(app: &App) -> Vec<Sub> {
    let disk = Sub::Disk(crate::core::app::files::look(
        app,
        crate::core::app::branch::branch_paths(app),
    ));
    let screens = app.agent.cli().shown().map(Sub::Pty);
    let tree = crate::core::app::tree::tree_sub(app);
    let syntaxes = Sub::Syntaxes(crate::core::app::syntax_question::plugins(app));
    std::iter::once(disk)
        .chain(std::iter::once(syntaxes))
        .chain(crate::core::app::background::background_sub(app))
        .chain(crate::core::app::board::board_sub(app))
        .chain(tree)
        .chain(screens)
        .chain(crate::core::app::lsp::subs(app))
        .collect()
}
