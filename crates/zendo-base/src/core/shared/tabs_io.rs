//! The plain data of the question of the tabs of an agent session, whose files they show, of the
//! answer of the runtime (TABS-21, TABS-22, COMP-6), and of what the tabs tell their parent. The runtime reads the disk; the tabs
//! decide. No model lives here.
use crate::core::shared::Ticket;
use crate::core::shared::saved_tabs::Visit;
use crate::core::shared::tab_row::{Facts, Files};
use std::path::PathBuf;

/// What the runtime tells the tabs of the agent sessions.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// The facts of the disk of each of `files`, the answer to the question `ticket` of the tabs
    /// of agent session `session`, and the files of the rules of git that they depend on, there or
    /// not; a session with no tabs takes nothing (TABS-21, TABS-22).
    Whose {
        session: usize,
        ticket: Ticket,
        files: Files,
        facts: Vec<Facts>,
        rules: Vec<PathBuf>,
    },
}

/// A command of the tabs, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Tell whose file each tab of `files` shows: the question `ticket` (TABS-21, TABS-22).
    Whose { ticket: Ticket, files: Files },
}

/// What the tabs tell their parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// No tab opened, closed or became active.
    Same,
    /// A tab opened, closed or became active.
    Changed,
    /// Where back or forward goes, and the documents that are gone (HIST-3, HIST-7).
    Went(Went),
    /// Ask the runtime whose files the tabs show with `ask`, and cancel the older question that
    /// it makes old (TABS-21, TABS-22, TICKET-6).
    Ask { ask: Cmd, replaced: Option<Ticket> },
}

/// A step back or forward: the place where it goes, if any, and the documents that are gone, whose
/// places went out of the history on the way (HIST-3, HIST-7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Went {
    pub to: Option<Visit>,
    pub gone: Vec<String>,
}
