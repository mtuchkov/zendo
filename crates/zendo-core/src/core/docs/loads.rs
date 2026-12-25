//! The loads as the docs group routes them: the newest load tells the storage group whether the
//! files of failed writes are there (S76-22), and a write that the runtime did makes a load that
//! waited for it old (WRITE-31).
use super::{Docs, storage};
use crate::core::shared::Ticket;
use crate::core::shared::library_io::Asked;
use crate::core::shared::note::Note;
use crate::core::shared::writes_io::News;
use crate::core::{app, shared};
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
    if docs.navigation.waiting_load() != Some(ticket) {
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
pub(super) fn task_of(asked: Asked) -> app::Task {
    use crate::core::app::Task;
    match asked {
        Asked::Notes => Task::Notes,
        Asked::Marks => Task::Marks,
        Asked::Peek => Task::Peek,
    }
}

/// The cancel of the request `ticket` of the library that `asked` names (TICKET-6, TICKET-7).
pub(super) fn cancel_of(asked: Asked, ticket: Ticket) -> super::Out {
    super::Out::Cancel {
        task: task_of(asked),
        ticket,
    }
}

/// What the runtime tells the writes, at `at`, goes to the storage group, with the load of the
/// library that waits (COMP-6, WRITE-31).
pub(super) fn writes_news(docs: &mut Docs, news: News, at: shared::At) -> Vec<super::Out> {
    let waiting = docs.navigation.waiting_load();
    docs.storage_update(storage::Msg::News { news, waiting }, at)
}
