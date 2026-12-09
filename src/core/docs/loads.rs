//! The loads that can have read a file before a write of zendo ended (WRITE-31): for each write
//! that the runtime has not answered, the load that waited when the model asked for it. A load
//! asked later reads after the write in the ordered lane (S75-4); each write keeps its own load
//! (S75-9), until no write of its path waits (S75-12).
use super::Docs;
use crate::core::app::{Ticket, WritesMsg};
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
        self.0.entry(path.to_path_buf()).or_default().push_back((text.clone(), waiting));
    }

    /// The load `waiting` waited when the model asked for the last write of `text` to `path`. The
    /// runtime does only the last of the writes that wait (WRITE-2), and a later write waits for a
    /// load at least as late, so an error asks for one load too many, never one too few (S75-12).
    pub(super) fn before(&self, path: &Path, text: &Shared, waiting: Option<Ticket>) -> bool {
        let last = self.0.get(path).and_then(|asked| asked.iter().rev().find(|(body, _)| body == text));
        waiting.is_some() && last.is_some_and(|(_, ticket)| *ticket == waiting)
    }

    /// The text `disk` of `path` is written: the writes asked before the first write of that text
    /// end with it, so overlapping writes of a path hold no more than the ones after it (S75-14).
    fn written(&mut self, path: &Path, disk: &Shared) {
        let Some(asked) = self.0.get_mut(path) else { return };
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
                self.0.remove(old).into_iter().for_each(|asked| drop(self.0.insert(new.clone(), asked)));
                Some(new)
            }
            WritesMsg::Written { path, disk } => {
                self.written(path, disk);
                Some(path)
            }
            WritesMsg::Ended { path, .. } | WritesMsg::Failed(path) | WritesMsg::Release { path, .. } | WritesMsg::Unknown(path) | WritesMsg::Hold { path, .. } | WritesMsg::Outside { path, .. } => Some(path),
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
pub(super) fn seen_failed(docs: &mut Docs, ticket: Ticket, (notes, gone, busy): (&[crate::docs::notes::Note], &[PathBuf], &[PathBuf])) {
    if docs.files.waiting_load() != Some(ticket) {
        return;
    }
    let failed: Vec<PathBuf> = docs.writes.unsaved().map(|(path, ..)| path.clone()).collect();
    let there = |path: &PathBuf| notes.iter().any(|note| &note.path == path) || busy.contains(path);
    let seen = failed.into_iter().filter_map(|path| match (there(&path), gone.contains(&path)) {
        (true, _) => Some((path, true)),
        (false, true) => Some((path, false)),
        (false, false) => None,
    });
    seen.collect::<Vec<_>>().into_iter().for_each(|(path, there)| drop(docs.writes_update(WritesMsg::Seen { path, there })));
}

/// What the library said goes on; a load goes on as a command, built here for each load of the
/// docs group: it also looks whether the files of failed writes are there, so that its answer
/// names the ones that are gone (S76-22). The load that a new one replaces is cancelled, and so
/// is each request that the library ends (TICKET-6, TICKET-7).
pub(super) fn said(docs: &Docs, effect: crate::core::app::Effect) -> Vec<super::Out> {
    use crate::core::app::{Cmd, Effect, Task};
    match effect {
        Effect::Load { ticket, replaces, dir, mut extra } => {
            extra.extend(docs.writes.unsaved().map(|(path, ..)| path.clone()).filter(|path| !extra.contains(path)).collect::<Vec<_>>());
            // The open note keeps its mode while it is open: the load reads it whatever its size,
            // so that it does not leave the library when it grows past the budget (A6W-91).
            let open = docs.files.current().filter(|path| docs.files.notes().iter().any(|note| &note.path == *path)).cloned();
            Cmd::cancel(Task::Notes, replaces).into_iter().chain([Cmd::LoadNotes { ticket, dir, extra, open }]).map(super::Out::Cmd).collect()
        }
        Effect::Cancel(task, ticket) => vec![super::Out::Cmd(Cmd::Cancel(task, ticket))],
        Effect::HashNotes(texts) => texts.into_iter().map(|body| super::Out::Cmd(Cmd::HashNote { body })).collect(),
        effect => vec![super::Out::Files(effect)],
    }
}

/// The runtime ended the requests of `path` up to its request `done`: the text that waits goes on
/// the file that an answer told, when none is out any more (S76-19, S76-21).
pub(super) fn ended(docs: &mut Docs, path: PathBuf, done: u64) -> Vec<super::Out> {
    let outs = docs.writes_update(WritesMsg::Ended { path, done });
    let write = |docs: &mut Docs, out| match out {
        crate::core::app::WritesOut::Resend { path, body, base } => write(docs, path, body, (base, false, false)),
        out => super::Out::Writes(out),
    };
    outs.into_iter().map(|out| write(docs, out)).collect()
}

/// The save of `body` to `path` starts in the writes and in the library; `new` for the first save
/// of a new note. While a move of `path` that the core asked for waits for its answer, the
/// library has the text under the new name: a save of the moved note takes its base there, and
/// the library keeps the new name (S76-27). A new note that took the old name is not the moved
/// note: it has no base, so it goes to a free name and never over the moved note (NOTE-35).
pub(super) fn save(docs: &mut Docs, (path, body, new): (PathBuf, Shared, bool), at: chrono::DateTime<chrono::Local>) -> Vec<super::Out> {
    use crate::core::app::WritesOut;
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
    let in_folder = Some(docs.moving.last_name(&path)).filter(|_| !docs.moving.from(&path));
    let known = [Some(named.clone()), Some(docs.moving.source_of(&path)), in_folder].iter().flatten().find_map(|name| docs.files.shared_body_of(name)).cloned();
    // A new note whose write failed is still new: its write goes to a free name (S76-18).
    let new = new || docs.writes.new_again(&path);
    let outs = docs.writes.update(WritesMsg::Ask { path: path.clone(), text: body.clone(), known });
    let held = outs.contains(&WritesOut::Held);
    let base = outs.into_iter().find_map(|o| if let WritesOut::Base(b) = o { Some(b) } else { None }).expect("a write gives its base");
    docs.files.update(crate::core::app::FilesMsg::HasText { path: named, body: body.clone(), at });
    // The note pane in read mode that holds the document shows the new text (DOC-1).
    crate::core::editor::update(&mut docs.writer, crate::core::editor::Msg::Rebase { path: path.clone(), text: body.trim_new_lines() });
    // A backup of the file waits: the write waits for the choice, and the question comes again
    // (WRITE-26).
    if held {
        return super::backups::conflicts_msg(docs, crate::core::app::conflicts::Msg::Again { path, text: body.to_string() }, at);
    }
    docs.load_before.asked(&path, &body, docs.files.waiting_load());
    // A held move goes to this name: the write waits for it, so that the move finds no file there
    // and the note stays one file (B4B-82).
    if let Some(after) = docs.moving.held_over(&path) {
        docs.moving.hold((path, body, (base.text, base.queued, new)), after);
        return Vec::new();
    }
    vec![write(docs, path, body, (base.text, base.queued, new))]
}

/// A write for the runtime, with its base, whether it waits on the write before it, and whether
/// it is of a new note: each one is a request that the writes count, here and nowhere else
/// (S76-25).
pub(super) fn write(docs: &mut Docs, path: PathBuf, body: Shared, (base, queued, new): (Option<Shared>, bool, bool)) -> super::Out {
    docs.writes_update(WritesMsg::Sent(path.clone()));
    super::Out::Write { path, body, base, queued, new }
}
