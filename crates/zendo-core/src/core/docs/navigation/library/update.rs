//! The update of the library (MODEL-3): each message changes the model in place, and what the
//! parent does with it goes up as an `Out` (COMP-3).
use super::msg::{Asked, Cmd};
use super::peek::Msg as Peek;
use super::{Library, Msg, Out, prompt};
use crate::core::shared::{At, FileOp, Refusal};
use std::path::{Path, PathBuf};
use std::time::Instant;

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
            Msg::Prompt { key, act, root } => self.key_prompt(key, act, &root),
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
        let effect = match (op, result) {
            (FileOp::Delete { path } | FileOp::DeleteFolder { path }, Ok(_)) => {
                Out::Deleted(self.deleted(&path))
            }
            (
                FileOp::Move {
                    old,
                    target,
                    done: Some(done),
                },
                Ok(_),
            ) => {
                // The file that opens, or its folder, moved (B4B-262, B4B-282).
                let file = self.open_moved(|path| (path == old.as_path()).then(|| target.clone()));
                self.moved(&old, &target);
                reopen = self.moved_inside(&old, &target).or(file);
                Out::Moved { old, target, done }
            }
            // The model follows the file since it asked for the move (`move_file`).
            (
                FileOp::Move {
                    old,
                    target,
                    done: None,
                },
                Ok(_),
            ) => Out::Followed { old, target },
            (FileOp::Make { path, .. }, Ok(body)) => {
                self.made(&path, &body.unwrap_or_default(), at);
                Out::MadeFile(path)
            }
            (FileOp::MakeFolder { path }, Ok(_)) => Out::MadeFolder(path),
            (op, Err(refusal)) => Out::Refused { op, refusal },
        };
        [Some(effect), reopen].into_iter().flatten().collect()
    }

    /// The note `d` places after the open one shows, within the notes; with no notes none.
    fn step_note(&mut self, d: isize) -> Option<Out> {
        let last = self.notes().len().checked_sub(1)?;
        let i = self.note_index().unwrap_or(0) as isize + d;
        self.show_note(i.clamp(0, last as isize) as usize);
        Some(Out::Stepped)
    }

    /// The worktree `wt` of the worktree view at `at`: the runtime reads its changes at most every
    /// `RECAP_EVERY` (FILES-29).
    fn recap(
        &mut self,
        wt: PathBuf,
        base: Option<String>,
        name: String,
        at: Instant,
    ) -> Option<Out> {
        let since = |t: Instant| at.saturating_duration_since(t);
        let check = self.worktree.recap_check;
        if check.is_some_and(|t| since(t) < super::RECAP_EVERY) {
            return None;
        }
        self.worktree.recap_check = Some(at);
        let root = self.store.root.clone();
        Some(Out::Do(Cmd::WorktreeDiff {
            root,
            wt,
            base,
            name,
        }))
    }

    /// A move by hand drops the place of the open of the document that shows; the place of an open
    /// of another document stays for that document (A6W-140).
    fn by_hand(&mut self) {
        let other = self
            .opening()
            .is_some_and(|p| Some(p) != self.current.as_ref());
        if !other {
            self.place = None;
        }
    }

    /// The changes that tell the parent nothing.
    fn change(&mut self, msg: Msg, now: At) -> Option<Out> {
        match msg {
            Msg::AskAgain(path) => {
                self.prompt = self.prompt.take().or_else(|| self.prompt_asked.take());
                self.prompt_why = self.prompt.clone().map(|prompt| (prompt, path));
            }
            Msg::PromptMoved { old, new } => {
                let prompt = self.prompt.iter_mut();
                prompt.for_each(|prompt| prompt::moved(prompt, &old, &new));
            }
            Msg::FollowAtLook => self.follow_at_look(),
            Msg::Session(n) => self.session = n,
            Msg::NotesView => self.notes_changed(),
            Msg::ReloadSoon => self.disk.again(),
            Msg::Refused { path, why } => {
                let shows = self.current.as_ref() == Some(&path);
                self.refused = shows.then_some((path, why));
            }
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
