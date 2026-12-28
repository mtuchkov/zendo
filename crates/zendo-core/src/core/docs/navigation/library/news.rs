//! The news of the runtime for the library (COMP-6; ADR 0048, decisions with their data): the
//! library takes each news as the message of its update, and the docs group only routes it and
//! what the library tells, and does what a load and an open ask of the group (the backups of the
//! writes, the blocks of the editor).
use super::{Answer, Msg, News};
use crate::core::shared::Ticket;
use crate::core::shared::note::Note;
use std::path::PathBuf;

/// The message that the news `news` of the runtime is; `waiting`: the paths whose write waits,
/// which a load leaves out of its documents with the reads that a second zendo held; only a load
/// copies them (BUDGET-1). The blocks of an open are for the editor: the group takes them first
/// (`News::take_blocks`). `held`: the document of the note pane that write mode holds, for a load
/// (TOOLS-16).
pub(super) fn message(news: News, waiting: &[PathBuf], held: Option<PathBuf>) -> Msg {
    match news {
        News::Loaded {
            ticket,
            notes,
            gone,
            busy,
        } => loaded(ticket, notes, gone, busy, (waiting, held)),
        News::Opened {
            ticket,
            path,
            read,
            refused,
            ..
        } => Msg::Opened {
            ticket,
            path,
            read,
            answer: refused.map_or(Answer::Read, Answer::Refused),
        },
        News::LargeOpened {
            ticket,
            path,
            budget,
            height,
        } => Msg::Opened {
            ticket,
            path,
            read: None,
            answer: Answer::Large { budget, height },
        },
        News::LoadFailed { ticket, error } => Msg::LoadFailed { ticket, error },
        News::Hashed { body, hash } => Msg::Hashed { body, hash },
        News::Folders { parent, names } => Msg::Folders { parent, names },
        News::FolderCounted {
            ticket,
            path,
            count,
            keep,
        } => Msg::FolderCounted {
            ticket,
            path,
            count,
            keep,
        },
        News::KeepChecked { path, keep } => Msg::KeepChecked { path, keep },
        News::TrashCleaned(result) => Msg::TrashCleaned(result),
        News::Left(left) => Msg::Left(left),
        News::Identified { undo, id, ws } => Msg::Identified { undo, id, ws },
        News::UndoChecked { entry, fact } => Msg::UndoChecked { entry, fact },
        News::Seen(seen) => Msg::Seen(seen),
        News::Marked { ticket, marks } => Msg::Marked { ticket, marks },
        News::Sync(label) => Msg::Sync(label),
        News::WorktreeDiff {
            wt,
            diff,
            name,
            base,
        } => Msg::WorktreeDiff {
            wt,
            diff,
            name,
            base,
        },
    }
}

/// The message of the documents of the load `ticket`, with the paths that wait.
fn loaded(
    ticket: Ticket,
    notes: Vec<Note>,
    gone: Vec<PathBuf>,
    busy: Vec<PathBuf>,
    (waiting, held): (&[PathBuf], Option<PathBuf>),
) -> Msg {
    let waiting = waiting.iter().chain(&busy).cloned().collect();
    Msg::Loaded {
        ticket,
        notes,
        gone,
        waiting,
        busy,
        held,
    }
}

#[cfg(test)]
#[path = "news_tests.rs"]
mod tests;
