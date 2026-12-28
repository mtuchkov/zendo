//! The update of the library (MODEL-3): each message changes the model in place, and what the
//! parent does with it goes up as an `Out` (COMP-3).
use super::msg::{Asked, Cmd};
use super::peek::Msg as Peek;
use super::{Library, Msg, Out};
use crate::core::shared::{At, FileOp, Refusal, TreeChange};
use std::path::{Path, PathBuf};

impl Library {
    /// The move that the operation of the open question waits for, until its next key or a change
    /// of the question (B4B-261, B4B-281).
    pub fn prompt_waits(&self) -> Option<&Path> {
        let shown =
            |(prompt, _): &&(super::FilePrompt, PathBuf)| self.prompt.as_ref() == Some(prompt);
        self.prompt_why
            .as_ref()
            .filter(shown)
            .map(|(_, path)| path.as_path())
    }

    /// The message changes the model; what the parent does with it comes back. `now` is the time
    /// of the message of the root: each part takes the form of it that it needs (MSG-3). A load
    /// names the open note as the library has it after the message (A6W-91). The load that waits
    /// goes up when it changed, first of the outs of the message; the navigation group gives each
    /// such change first of its own outs (WRITE-31).
    pub fn update(&mut self, msg: Msg, now: At) -> Vec<Out> {
        let was = self.waiting_load();
        let mut outs = self.apply(msg, now);
        self.asked_in_workspace(&outs);
        let open = self.open_note();
        for out in &mut outs {
            if let Out::Load { open: named, .. } = out {
                named.clone_from(&open);
            }
        }
        let waiting = self.waiting_load();
        if waiting != was {
            outs.insert(0, Out::LoadWaits(waiting));
        }
        outs
    }

    fn apply(&mut self, msg: Msg, now: At) -> Vec<Out> {
        match msg {
            Msg::News { news, held } => {
                let msg = super::news::message(news, &self.writes_wait, held);
                self.apply(msg, now)
            }
            Msg::Done { op, result } => self.done(op, result, now.local),
            Msg::Undo { newest } => self.ask_undo(newest),
            Msg::FindLeft => vec![self.find_left()],
            Msg::Left(left) => self.left(left),
            Msg::UndoChecked { entry, fact } => self.undo_checked(entry, fact),
            Msg::Loaded {
                ticket,
                notes,
                gone,
                waiting,
                busy,
                held,
            } => {
                let saw = self.saw(ticket, (&notes, &gone, &busy));
                let came = self.load_came(ticket, notes, (gone, waiting, busy), held);
                saw.into_iter().chain(came).collect()
            }
            Msg::LoadFailed { ticket, error } => self.load_failed(ticket, &error),
            Msg::Seen(seen) => {
                // An older look tells the backups nothing (TICKET-1).
                let backups = self.takes(seen.number).then(|| seen.backups.clone());
                let changed = self.seen(*seen, self.session);
                // The load goes first: the root asked for it before it followed the change.
                let load = changed.came.then(|| self.reload());
                [backups.map(Out::Backups), load, Some(Out::Seen(changed))]
                    .into_iter()
                    .flatten()
                    .collect()
            }
            Msg::PeekHold { other } => self.peek_hold(other, now),
            Msg::PeekRead {
                ticket,
                other,
                text,
            } => {
                let doc = self.peek_doc();
                let note = self
                    .other_version(other, doc.zip(text), now.local)
                    .map(Box::new);
                self.peek_said(Peek::Read { ticket, note }, now, |_| None)
            }
            Msg::PeekKey { up, held } => self.peek_said(Peek::Key { up, held }, now, |_| None),
            Msg::PeekTick => self.peek_said(Peek::Tick, now, |_| None),
            Msg::Mark { root, known } => {
                let (ticket, replaced) = self.mark_ticket();
                let cancel = replaced.map(|old| Out::Cancel(Asked::Marks, old));
                let ask = Out::Do(Cmd::HashFiles {
                    ticket,
                    root,
                    known,
                });
                cancel.into_iter().chain([ask]).collect()
            }
            Msg::AskHashes => {
                let asks = self.hash_asks().into_iter();
                asks.map(|body| Out::Do(Cmd::HashNote { body })).collect()
            }
            Msg::Opened {
                ticket,
                path,
                read,
                answer,
            } => self.answer_of_open(ticket, path, read.map(|n| *n), answer),
            msg => self.tell(msg, now).into_iter().collect(),
        }
    }

    /// The messages that tell the parent at most one thing.
    fn tell(&mut self, msg: Msg, now: At) -> Option<Out> {
        match msg {
            Msg::NewFile { folder, works, at } => {
                self.tree_act(super::TreeAct::New { folder }, works, at)
            }
            Msg::FileAct {
                rel,
                what,
                works,
                at,
            } => self.tree_act(super::TreeAct::File(rel, what), works, at),
            Msg::Confirm { yes, at } => self.key_confirm(yes, at),
            Msg::Prompt { key, act, root } => self.prompt_key(key, act, &root, now),
            Msg::PromptMoved { old, new } => self.prompt_moved(&old, &new),
            msg @ Msg::FolderCounted { .. } => self.counted_msg(msg, now),
            Msg::CleanTrash => Some(self.clean_trash()),
            Msg::TrashCleaned(Err(why)) => {
                super::out::flash(format!("the trash could not be cleaned: {why}"))
            }
            Msg::TrashCleaned(Ok(slots)) => Some(Out::Tree(TreeChange::Dropped(slots))),
            Msg::Identified { undo, id, ws } => Some(Self::identified(undo, id, ws)),
            Msg::KeepChecked { path, keep } => self.keep_checked(&path, keep, now),
            Msg::FieldKey { act, key } => self.field_key(act, &key),
            Msg::FieldPaste(text) => self.field_paste(&text),
            Msg::Structure(now) => self.structure_loaded(*now),
            Msg::Look(look) => Some(self.look(*look)),
            Msg::Watch(paths) => self.watch(&paths).then_some(Out::Watched),
            // The place of an open waits while the document opens (DOC-12).
            Msg::TakePlace if self.opening.is_none() => self.place.take().map(Out::Place),
            Msg::WantFolders => self.folders_wanted().map(|parent| {
                let root = self.store.root.clone();
                Out::Do(Cmd::ListFolders { root, parent })
            }),
            Msg::StepNote(d) => self.step_note(d),
            Msg::Branches(wanted) => Some(Out::Unknown(self.unknown_branches(wanted))),
            Msg::Recap { wt, base, name } => self.recap(wt, base, name, now.instant),
            Msg::WorktreeDiff {
                wt,
                diff,
                name,
                base,
            } => Some(Out::WorktreeDiff {
                wt,
                diff,
                name,
                base,
            }),
            Msg::Reload => Some(self.reload()),
            Msg::GiveNotes => self.notes_due(),
            Msg::ReloadSoon if !self.notes.is_waiting() => Some(self.reload()),
            // The open document again asks for nothing, and shows at its top (DOC-9).
            Msg::Open { path } => {
                let ask = self.open(path, now.instant);
                let again = ask.is_none() && self.opening.is_none();
                ask.or(again.then_some(Out::Again))
            }
            Msg::WriteWhenOpen if self.opening.is_none() => Some(Out::WriteNow),
            Msg::MayWrite => self.refused().map(|why| Out::Unwritable(why.to_string())),
            Msg::WrapOpen { wrap } => self.wrap_open(wrap, now.instant),
            Msg::Ask {
                ticket,
                path,
                text,
                wrap,
                visible,
            } => Some(self.ask_open(ticket, path, text, (wrap, visible))),
            // The parent opens or moves the file that the runtime names (decision D3 of #188).
            Msg::Request(request) => Some(Out::Request(request)),
            msg => self.change(msg, now),
        }
    }

    /// The answer of a file operation: the library follows it, and tells the parent; the docs group
    /// gives a move to the tree, which pairs its two places, and a new folder (FILES-17, FILES-87).
    fn done(
        &mut self,
        op: FileOp,
        result: Result<Option<String>, Refusal>,
        at: chrono::DateTime<chrono::Local>,
    ) -> Vec<Out> {
        // A file that opens in a renamed folder opens under its new name (B4B-262).
        let mut reopen = None;
        if let FileOp::DeleteAll { path, .. } | FileOp::DeleteFolder { path, .. } = &op {
            self.deleting.retain(|folder| folder != path);
        }
        let undo: Vec<Out> = match &result {
            Ok(body) => self.remember(&op, body.as_deref()),
            Err(refusal) => self.refused_undo(&op, refusal).into_iter().collect(),
        };
        let effect = match (op, result) {
            (
                FileOp::Delete { path, .. }
                | FileOp::DeleteFolder { path, .. }
                | FileOp::DeleteAll { path, .. }
                | FileOp::Unmake { path, .. }
                | FileOp::UnmakeFolder { path },
                Ok(_),
            ) => Out::Deleted(self.deleted(&path)),
            (FileOp::Restore { path, .. }, Ok(_)) => Out::Restored(path),
            (FileOp::Move { old, target, done }, Ok(_)) => {
                let moved;
                (moved, reopen) = self.move_done(old, target, done);
                moved
            }
            (FileOp::Make { path, .. }, Ok(body)) => {
                self.made(&path, &body.unwrap_or_default(), at);
                Out::MadeFile(path)
            }
            (FileOp::MakeFolder { path }, Ok(_)) => Out::MadeFolder(path),
            // FILES-130: the question counts the folder again.
            (FileOp::DeleteAll { path, .. }, Err(Refusal::Changed)) => {
                return self.count_again(&path);
            }
            (op, Err(refusal)) => Out::Refused { op, refusal },
        };
        [Some(effect), reopen]
            .into_iter()
            .flatten()
            .chain(undo)
            .collect()
    }

    /// The changes that tell the parent nothing.
    fn change(&mut self, msg: Msg, now: At) -> Option<Out> {
        match msg {
            Msg::AskAgain(path) => self.ask_again(path, now),
            Msg::Deleting(path) => self.deleting.push(path),
            Msg::Covered => self.wait_again(now),
            Msg::FollowAtLook => self.follow_at_look(),
            Msg::Session(n) => self.session = n,
            Msg::NotesView => self.notes_changed(),
            Msg::ReloadSoon => self.disk.again(),
            Msg::Refused { path, why } => self.refused_open(path, why),
            Msg::WriteWhenOpen => self.write_when_open(),
            Msg::DropOpen => self.drop_open(),
            Msg::Saved { path, body } => self.saved(path, &body, now.local),
            Msg::Moved { old, new } => self.moved(&old, &new),
            Msg::KeepAsIs(path) => self.keep_as_is(path),
            Msg::Sync(label) => self.sync = label,
            Msg::WritesWait(paths) => self.writes_wait = paths,
            Msg::Marked { ticket, marks } => self.mark_changed(ticket, marks),
            Msg::Folders { parent, names } => self.folders_listed(parent, names),
            Msg::HasText { path, body } => self.has_text(path, &body, now.local),
            Msg::Hashed { body, hash } => self.hashed(&body, &hash),
            Msg::Today => self.today = now.today(),
            Msg::WhenOpen(place) => self.place = Some(place),
            Msg::RecapAgain => self.worktree.recap_check = None,
            Msg::ByHand => self.by_hand(),
            // A document opens: its place waits for it (DOC-12).
            Msg::TakePlace => {}
            // The messages that tell the parent something are done before.
            Msg::News { .. }
            | Msg::Done { .. }
            | Msg::Loaded { .. }
            | Msg::LoadFailed { .. }
            | Msg::Seen(_)
            | Msg::PeekHold { .. }
            | Msg::PeekRead { .. }
            | Msg::PeekKey { .. }
            | Msg::PeekTick
            | Msg::Mark { .. }
            | Msg::AskHashes
            | Msg::Opened { .. }
            | Msg::NewFile { .. }
            | Msg::FileAct { .. }
            | Msg::Confirm { .. }
            | Msg::Prompt { .. }
            | Msg::FolderCounted { .. }
            | Msg::PromptMoved { .. }
            | Msg::Undo { .. }
            | Msg::UndoChecked { .. }
            | Msg::Identified { .. }
            | Msg::KeepChecked { .. }
            | Msg::TrashCleaned(_)
            | Msg::CleanTrash
            | Msg::FindLeft
            | Msg::Left(_)
            | Msg::FieldKey { .. }
            | Msg::FieldPaste(_)
            | Msg::Structure(_)
            | Msg::Look(_)
            | Msg::Watch(_)
            | Msg::WantFolders
            | Msg::StepNote(_)
            | Msg::Branches(_)
            | Msg::Recap { .. }
            | Msg::WorktreeDiff { .. }
            | Msg::Reload
            | Msg::GiveNotes
            | Msg::Open { .. }
            | Msg::MayWrite
            | Msg::WrapOpen { .. }
            | Msg::Ask { .. }
            | Msg::Request(_) => {}
        }
        None
    }
}
