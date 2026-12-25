//! The loads that can have read a file before a write of zendo ended (WRITE-31): for each write
//! that the runtime has not answered, the load that waited when the model asked for it. A load
//! asked later reads after the write in the ordered lane (S75-4); each write keeps its own load
//! (S75-9), until no write of its path waits (S75-12).
use super::Docs;
use crate::core::docs::writes::{Msg as WritesMsg, News, Out as WritesOut};
use crate::core::docs::{conflicts, editor, library};
use crate::core::shared::Ticket;
use crate::core::shared::note::Note;
use crate::core::{app, shared};
use crate::text::shared::Shared;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// For each path, its writes that the runtime has not answered, in order: the text of each and
/// the load that waited when the model asked for it. The texts are shared (BUDGET-1).
#[derive(Default)]
pub(super) struct Loads(HashMap<PathBuf, VecDeque<(Shared, Option<Ticket>)>>);

impl Loads {
    /// The model asks for the write of `text` to `path` while the load `waiting` waits.
    pub(super) fn asked(&mut self, path: &Path, text: &Shared, waiting: Option<Ticket>) {
        self.0
            .entry(path.to_path_buf())
            .or_default()
            .push_back((text.clone(), waiting));
    }

    /// The load `waiting` waited when the model asked for the last write of `text` to `path`. The
    /// runtime does only the last of the writes that wait (WRITE-2), and a later write waits for a
    /// load at least as late, so an error asks for one load too many, never one too few (S75-12).
    pub(super) fn before(&self, path: &Path, text: &Shared, waiting: Option<Ticket>) -> bool {
        let last = self
            .0
            .get(path)
            .and_then(|asked| asked.iter().rev().find(|(body, _)| body == text));
        waiting.is_some() && last.is_some_and(|(_, ticket)| *ticket == waiting)
    }

    /// The text `disk` of `path` is written: the writes asked before the first write of that text
    /// end with it, so overlapping writes of a path hold no more than the ones after it (S75-14).
    fn written(&mut self, path: &Path, disk: &Shared) {
        let Some(asked) = self.0.get_mut(path) else {
            return;
        };
        if let Some(first) = asked.iter().position(|(body, _)| body == disk) {
            asked.drain(..first);
        }
    }

    /// `Writes` holds no write of `path` any more: none of its writes waits for an answer (S75-12).
    pub(super) fn forget(&mut self, path: &Path) {
        self.0.remove(path);
    }

    /// A message of the writes: a rename takes the writes of the old path to the new one. The path
    /// whose writes can end with the message.
    pub(super) fn answered<'a>(&mut self, msg: &'a WritesMsg) -> Option<&'a PathBuf> {
        match msg {
            WritesMsg::Renamed { old, new } => {
                self.0
                    .remove(old)
                    .into_iter()
                    .for_each(|asked| drop(self.0.insert(new.clone(), asked)));
                Some(new)
            }
            WritesMsg::News(News::Written {
                path,
                result: Ok(disk),
            }) => {
                self.written(path, disk);
                Some(path)
            }
            WritesMsg::News(
                News::Ended { path, .. } | News::Written { path, .. } | News::Outside { path, .. },
            )
            | WritesMsg::Release { path, .. }
            | WritesMsg::Unknown(path)
            | WritesMsg::Hold { path, .. } => Some(path),
            _ => None,
        }
    }

    /// No write of any path waits for an answer.
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The writes of `path` that wait for an answer.
    #[cfg(test)]
    pub(super) fn len(&self, path: &Path) -> usize {
        self.0.get(path).map_or(0, VecDeque::len)
    }
}

/// The newest load, `ticket`, tells whether the files of failed writes are there: a file that it
/// read or found busy is there, a file that it names as gone is not, and a file that it could not
/// look at keeps its mark (S76-17, S76-22, S76-28).
pub(super) fn seen_failed(
    docs: &mut Docs,
    ticket: Ticket,
    (notes, gone, busy): (&[Note], &[PathBuf], &[PathBuf]),
) {
    if docs.library.waiting_load() != Some(ticket) {
        return;
    }
    let failed: Vec<PathBuf> = docs
        .writes
        .unsaved()
        .map(|(path, ..)| path.clone())
        .collect();
    let there = |path: &PathBuf| notes.iter().any(|note| &note.path == path) || busy.contains(path);
    let seen = failed
        .into_iter()
        .filter_map(|path| match (there(&path), gone.contains(&path)) {
            (true, _) => Some((path, true)),
            (false, true) => Some((path, false)),
            (false, false) => None,
        });
    seen.collect::<Vec<_>>()
        .into_iter()
        .for_each(|(path, there)| drop(docs.writes_update(WritesMsg::Seen { path, there })));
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
            extra.extend(
                docs.writes
                    .unsaved()
                    .map(|(path, ..)| path.clone())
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

/// The runtime ended the requests of `path` up to its request `done`: the text that waits goes on
/// the file that an answer told, when none is out any more (S76-19, S76-21).
pub(super) fn ended(docs: &mut Docs, path: PathBuf, done: u64) -> Vec<super::Out> {
    let outs = docs.writes_update(WritesMsg::News(News::Ended { path, done }));
    let write = |docs: &mut Docs, out| match out {
        WritesOut::Resend { path, body, base } => write(docs, path, body, (base, false, false)),
        out => super::Out::Writes(out),
    };
    outs.into_iter().map(|out| write(docs, out)).collect()
}

/// The save of `body` to `path` starts in the writes and in the library; `new` for the first save
/// of a new note. While a move of `path` that the core asked for waits for its answer, the
/// library has the text under the new name: a save of the moved note takes its base there, and
/// the library keeps the new name (S76-27). A new note that took the old name is not the moved
/// note: it has no base, so it goes to a free name and never over the moved note (NOTE-35).
pub(super) fn save(
    docs: &mut Docs,
    (path, body, new): (PathBuf, Shared, bool),
    at: shared::At,
) -> Vec<super::Out> {
    // The name that the save goes under. While a held move takes the note to its last name, each
    // save of any of its names waits under that name, behind the saves before it (B4B-172). Else,
    // while a move that went to the runtime takes the note to a new name, a save of the new name
    // goes under the name where the writes of the file are: one queue keeps the saves of both
    // names in their order, after the move, and the runtime follows the move to the file, also of
    // a folder (B4B-153, B4B-170, B4B-171).
    let last = docs.moving.last_name(&path);
    let path = match docs.moving.held_over(&last) {
        _ if new => path,
        Some(_) => last,
        None => docs.moving.sent_source(&path).unwrap_or(path),
    };
    let moved = docs.moving.to(&path).filter(|_| !new);
    let named = moved.unwrap_or_else(|| path.clone());
    // The whole texts, with their new lines at the end: the base is the text of the file, whose
    // bytes the runtime compares (WRITE-13).
    // A save under a name that a held move of a folder goes to takes its base from the file where
    // the moves take it from (B4B-92).
    // Through the move of a folder, the library has the note under its new folder; a file that a
    // move leaves itself is not followed: a new note that took its name is another note (NOTE-35).
    let in_folder = (!docs.moving.from(&path)).then(|| docs.moving.last_name(&path));
    let known = [
        Some(named.clone()),
        Some(docs.moving.source_of(&path)),
        in_folder,
    ]
    .iter()
    .flatten()
    .find_map(|name| docs.library.shared_body_of(name))
    .cloned();
    // A new note whose write failed is still new: its write goes to a free name (S76-18).
    let new = new || docs.writes.new_again(&path);
    let outs = docs.writes.update(WritesMsg::Ask {
        path: path.clone(),
        text: body.clone(),
        known,
    });
    let held = outs.contains(&WritesOut::Held);
    let base = outs
        .into_iter()
        .find_map(|o| {
            if let WritesOut::Base(b) = o {
                Some(b)
            } else {
                None
            }
        })
        .expect("a write gives its base");
    let has = library::Msg::HasText {
        path: named,
        body: body.clone(),
    };
    docs.library.update(has, at);
    // The note pane in read mode that holds the document shows the new text (DOC-1).
    let rebase = editor::Msg::Rebase {
        path: path.clone(),
        text: body.trim_new_lines(),
    };
    editor::update(&mut docs.writer, rebase, at);
    // A backup of the file waits: the write waits for the choice, and the question comes again
    // (WRITE-26).
    if held {
        return super::backups::conflicts_msg(
            docs,
            conflicts::Msg::Again {
                path,
                text: body.to_string(),
            },
            at,
        );
    }
    docs.load_before
        .asked(&path, &body, docs.library.waiting_load());
    // A held move goes to this name: the write waits for it, so that the move finds no file there
    // and the note stays one file (B4B-82).
    if let Some(after) = docs.moving.held_over(&path) {
        docs.moving
            .hold((path, body, (base.text, base.queued, new)), after);
        return Vec::new();
    }
    vec![write(docs, path, body, (base.text, base.queued, new))]
}

/// A write for the runtime, with its base, whether it waits on the write before it, and whether
/// it is of a new note: each one is a request that the writes count, here and nowhere else
/// (S76-25).
pub(super) fn write(
    docs: &mut Docs,
    path: PathBuf,
    body: Shared,
    (base, queued, new): (Option<Shared>, bool, bool),
) -> super::Out {
    let outs = docs.writes_update(WritesMsg::Send {
        path,
        body,
        base,
        queued,
        new,
    });
    let asked = outs.into_iter().find_map(|out| {
        if let WritesOut::Do(write) = out {
            Some(write)
        } else {
            None
        }
    });
    super::Out::Write(super::Cmd::Writes(
        asked.expect("the writes ask for each write that starts"),
    ))
}

/// What the runtime tells the writes, at `at`, goes to them (COMP-6). A write that the runtime
/// did makes a load that waited when the model asked for it old (WRITE-31); a failed write keeps
/// its text in the editor, marked as not saved (WRITE-3); the end of the requests of a path
/// settles it (S76-21); a change from outside merges into the text that waits (WRITE-12).
pub(super) fn writes_news(docs: &mut Docs, news: News, at: shared::At) -> Vec<super::Out> {
    let reload = |docs: &mut Docs| docs.update(super::Msg::Library(library::Msg::Reload), at);
    match news {
        // A load asked later reads after the write in the ordered lane (S75-4).
        News::Written {
            ref path,
            result: Ok(ref disk),
        } => {
            let loads = if docs.load_from_before(path, disk) {
                reload(docs)
            } else {
                Vec::new()
            };
            loads
                .into_iter()
                .chain(docs.update(super::Msg::Writes(WritesMsg::News(news)), at))
                .collect()
        }
        News::Written {
            ref path,
            result: Err(_),
        } => {
            let marked = editor::Msg::NotWritten(path.clone());
            let failed = docs.update(super::Msg::Writes(WritesMsg::News(news)), at);
            failed
                .into_iter()
                .chain(docs.update(super::Msg::Editor(marked), at))
                .collect()
        }
        News::Ended { path, done } => ended(docs, path, done),
        News::Outside { path, disk } => docs.outside(path, disk, at).unwrap_or_default(),
        news @ (News::Placed { .. } | News::Waits { .. }) => {
            super::backups::writes_told(docs, news, at)
        }
    }
}
