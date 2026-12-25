//! The loads and the saves as the docs group routes them: the newest load tells the storage group
//! whether the files of failed writes are there (S76-22), each load names them, a save takes its
//! base from the library (WRITE-13), and a write that the runtime did makes a load that waited for
//! it old (WRITE-31).
use super::{Docs, storage};
use crate::core::docs::library;
use crate::core::shared::Ticket;
use crate::core::shared::note::Note;
use crate::core::shared::writes_io::News;
use crate::core::{app, shared};
use crate::text::shared::Shared;
use std::path::PathBuf;

/// The newest load, `ticket`, tells whether the files of failed writes are there: a file that it
/// read or found busy is there, a file that it names as gone is not, and a file that it could not
/// look at keeps its mark (S76-17, S76-22, S76-28).
pub(super) fn seen_failed(
    docs: &mut Docs,
    ticket: Ticket,
    (notes, gone, busy): (&[Note], &[PathBuf], &[PathBuf]),
    at: shared::At,
) {
    if docs.library.waiting_load() != Some(ticket) {
        return;
    }
    let there = notes.iter().map(|note| note.path.clone());
    let there = there.chain(busy.iter().cloned()).collect();
    let saw = storage::Msg::Saw {
        there,
        gone: gone.to_vec(),
    };
    drop(docs.storage_update(saw, at));
}

/// The task of the root that a request `asked` of the library is: a cancel and the task of a
/// command name it the same way (TICKET-6, TICKET-7).
pub(super) fn task_of(asked: library::Asked) -> app::Task {
    use crate::core::app::Task;
    use crate::core::docs::library::Asked;
    match asked {
        Asked::Notes => Task::Notes,
        Asked::Marks => Task::Marks,
        Asked::Peek => Task::Peek,
    }
}

/// What the library said goes on; a load goes on as a command, built here for each load of the
/// docs group: it also looks whether the files of failed writes are there, so that its answer
/// names the ones that are gone (S76-22). The load that a new one replaces is cancelled, and so
/// is each request that the library ends (TICKET-6, TICKET-7). A command of the library goes up as
/// a command of the group, and what a key did in its field as the words of a field.
pub(super) fn said(docs: &Docs, out: library::Out) -> Vec<super::Out> {
    use crate::core::{app::Task, docs::library::Cmd as LibraryCmd, docs::library::Out};
    let cancel =
        |task, ticket: Option<Ticket>| ticket.map(|ticket| super::Out::Cancel { task, ticket });
    match out {
        Out::Load {
            ticket,
            replaces,
            dir,
            mut extra,
        } => {
            let failed = docs.storage.unsaved_paths().into_iter();
            extra.extend(
                failed
                    .filter(|path| !extra.contains(path))
                    .collect::<Vec<_>>(),
            );
            // The open note keeps its mode while it is open: the load reads it whatever its size,
            // so that it does not leave the library when it grows past the budget (A6W-91).
            let open = docs.library.open_note();
            let load = LibraryCmd::LoadNotes {
                ticket,
                dir,
                extra,
                open,
            };
            let replaced = cancel(Task::Notes, replaces);
            let load = super::Out::Do(super::Cmd::Library(load));
            replaced.into_iter().chain([load]).collect()
        }
        Out::Cancel(asked, ticket) => cancel(task_of(asked), Some(ticket)).into_iter().collect(),
        Out::Do(cmd) => vec![super::Out::Do(super::Cmd::Library(cmd))],
        Out::Typed(typed) => vec![super::Out::Typed(typed)],
        // The docs group gives them to the backups, and a large document that shows to its view,
        // before it asks this (`library_update`).
        Out::Backups(_) | Out::Large { .. } => Vec::new(),
        out @ (Out::Flash(_)
        | Out::Deleted(_)
        | Out::Moved { .. }
        | Out::MadeFile(_)
        | Out::Request(_)
        | Out::Open { .. }
        | Out::Shown { .. }
        | Out::Unreadable { .. }
        | Out::Stepped
        | Out::Again
        | Out::WriteNow
        | Out::Unwritable(_)
        | Out::MadeFolder(_)
        | Out::File(_)
        | Out::Followed { .. }
        | Out::MovedOutside { .. }
        | Out::Refused { .. }
        | Out::Loaded
        | Out::Watched
        | Out::Seen(_)
        | Out::Unknown(_)
        | Out::Peek { .. }
        | Out::PeekEnded
        | Out::Place(_)
        | Out::WorktreeDiff { .. }) => vec![super::Out::Library(out)],
    }
}

/// The save of `body` to `path` starts in the storage group; `new` for the first save of a new
/// note (WRITE-13, S76-27, NOTE-35).
pub(super) fn save(
    docs: &mut Docs,
    (path, body, new): (PathBuf, Shared, bool),
    at: shared::At,
) -> Vec<super::Out> {
    docs.storage_update(storage::Msg::Save { path, body, new }, at)
}

/// The save of `body` to `path` takes its base from the text that the library has under the first
/// of `names` that it knows, while the load of the library waits (WRITE-13, WRITE-31, S76-27).
pub(super) fn save_on(
    docs: &mut Docs,
    (path, body, new): (PathBuf, Shared, bool),
    names: &[PathBuf],
    at: shared::At,
) -> Vec<super::Out> {
    let known = names
        .iter()
        .find_map(|name| docs.library.shared_body_of(name))
        .cloned();
    let waiting = docs.library.waiting_load();
    let save = storage::Msg::SaveOn {
        path,
        body,
        new,
        known,
        waiting,
    };
    docs.storage_update(save, at)
}

/// What the runtime tells the writes, at `at`, goes to the storage group, with the load of the
/// library that waits (COMP-6, WRITE-31).
pub(super) fn writes_news(docs: &mut Docs, news: News, at: shared::At) -> Vec<super::Out> {
    let waiting = docs.library.waiting_load();
    docs.storage_update(storage::Msg::News { news, waiting }, at)
}
