//! The loads as the docs group routes them: a load that the storage group built, with the files of
//! the failed writes, goes to the runtime, a write that the runtime did makes a load that waited for
//! it old (WRITE-31), and a request of the library that is old is cancelled (TICKET-6). The
//! library tells the files that the newest load saw itself (S76-22).
use super::{Docs, storage};
use crate::core::shared::Ticket;
use crate::core::shared::library_io::{Asked, Cmd as LibraryCmd};
use crate::core::shared::writes_io::News;
use crate::core::{app, shared};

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

/// A load of the documents that the storage group built goes on as a command (S76-22). The load
/// that it replaces is cancelled (TICKET-6).
pub(super) fn load(load: LibraryCmd, replaces: Option<Ticket>) -> Vec<super::Out> {
    let replaced = replaces.map(|ticket| cancel_of(Asked::Notes, ticket));
    let load = super::Out::Do(super::Cmd::Library(load));
    replaced.into_iter().chain([load]).collect()
}

/// What the runtime tells the writes, at `at`, goes to the storage group, with the load of the
/// library that waits (COMP-6, WRITE-31).
pub(super) fn writes_news(docs: &mut Docs, news: News, at: shared::At) -> Vec<super::Out> {
    let waiting = docs.navigation.waiting_load();
    docs.storage_update(storage::Msg::News { news, waiting }, at)
}
