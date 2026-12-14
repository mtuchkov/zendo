//! The messages of the library of documents (ADR 0008): the actions on files that the tree and
//! the questions about a file ask for, and the structure file as the runtime read it. The answer is
//! an `Effect`, the out-message of the library to its parent.
use super::{Effect, Files};
use crate::core::app::TreeAct;
use crate::docs::disk::StructureNow;
use ratatui::crossterm::event::KeyEvent;
use std::path::PathBuf;

/// A message of the library.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A file action from the tree; `works`: a worktree view shows, and the agent of its worktree
    /// answers now, so a popup asks first (FILES-37); `at`: the folder of the selection of the
    /// tree, where a new file or folder starts.
    Tree { act: TreeAct, works: bool, at: String },
    /// The answer of the popup: `y` goes on, any other key drops the action; `at` as in `Tree`.
    Confirm { yes: bool, at: String },
    /// A key while a question about a file is open, with its action of `[question]`, in the
    /// repository `root`.
    Prompt { key: KeyEvent, act: Option<crate::keys::QuestionAct>, root: PathBuf },
    /// The operation of the last question waits for the move of this path: the question opens
    /// again with its text, and its line says why (B4B-245, B4B-261).
    AskAgain(PathBuf),
    /// The tree moved `old` to `new`, both from the root of the repository: the paths of the open
    /// question follow (B4B-281).
    PromptMoved { old: PathBuf, new: PathBuf },
    /// `project-structure.toml` as the runtime read it.
    Structure(Box<StructureNow>),
    /// The answer of the look with the number of the next look makes the screen follow the active
    /// agent session.
    FollowAtLook,
    /// The rows of the Notes view are made again, with the date of today (FILES-69).
    NotesView,
    /// The runtime did the file operation `op` at `at`, or refused it.
    Done { op: crate::core::app::FileOp, result: Result<Option<String>, crate::core::app::Refusal>, at: chrono::DateTime<chrono::Local> },
    /// Read the documents again.
    Reload,
    /// Read the documents again after the load that waits, or now when none waits: a look that
    /// saw a change asks no second load in the ordered lane (S75-1).
    ReloadSoon,
    /// The next look at the disk; the paths that the screen names, to watch.
    NextLook,
    Watch(Vec<PathBuf>),
    /// What a look found, for the agent session `session`.
    Seen { seen: Box<crate::docs::disk::Seen>, session: usize },
    /// The model has the text `body` of `path` since `at`, before the disk has it.
    HasText { path: PathBuf, body: crate::text::shared::Shared, at: chrono::DateTime<chrono::Local> },
    /// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1); the runtime made
    /// the hash `hash` of the text `body`.
    AskHashes,
    Hashed { body: crate::text::shared::Shared, hash: String },
    /// The reader goes to `place` when the text of the open document comes; take the place.
    WhenOpen(crate::core::app::Place),
    TakePlace,
    /// The user moves the view of the document that shows, or edits it: the place of an open of
    /// that document goes, and the place of an open of another document stays (A6W-140).
    ByHand,
    /// The documents of load `ticket` came, and the paths that are gone; `waiting`: the documents
    /// that keep the text of the model, whose writes wait (the docs group gives them) or whose
    /// read was busy; `busy`: the reads that a second zendo held, which a look reads again when
    /// its write ends (S71-27, S73-6).
    Loaded { ticket: crate::core::app::Ticket, notes: Vec<crate::core::app::Note>, gone: Vec<PathBuf>, waiting: Vec<PathBuf>, busy: Vec<PathBuf> },
    /// The load of the documents failed, with the reason.
    LoadFailed { ticket: crate::core::app::Ticket, error: String },
    /// The date of today.
    Today(chrono::NaiveDate),
    /// The document `path` is on disk with `body` since `at`.
    Saved { path: PathBuf, body: crate::text::shared::Shared, at: chrono::DateTime<chrono::Local> },
    /// The file `old` is `new` now.
    Moved { old: PathBuf, new: PathBuf },
    /// The note `d` places after the open one shows, within the notes; the file `path` opens.
    StepNote(isize),
    Open { path: PathBuf, at: std::time::Instant },
    /// Write mode starts on the document that opens, when it shows (FILES-19); the user chose
    /// the document that shows: the open that waits is dropped (DOC-12).
    WriteWhenOpen,
    DropOpen,
    /// The command `ticket` of the open asked for `wrap`; the read view has the wrap `wrap` at
    /// `at` (DOC-14).
    Asked { ticket: u64, wrap: crate::core::app::Wrap },
    WrapOpen { wrap: crate::core::app::Wrap, at: std::time::Instant },
    /// The answer of the open `ticket` of `path`, with the note of its file when the open read it
    /// (DOC-9).
    Opened { ticket: u64, path: PathBuf, read: Option<Box<crate::docs::notes::Note>> },
    /// The document `path` that opened could not be read, for the reason `why` (S71-21).
    Refused { path: PathBuf, why: String },
    /// The document `path` stays as it is: it went to spec (SPEC-7).
    KeepAsIs(PathBuf),
    /// The label of the sync of the notes repository.
    Sync(Option<String>),
    /// Ask for the files of `known` (path from `root`, hash of the text) that changed, for the
    /// marks of the tree.
    Mark { root: PathBuf, known: Vec<(String, String)> },
    /// The files that changed, for the marks of the tree: the answer of the ask `ticket`.
    Marked { ticket: crate::core::app::Ticket, marks: std::collections::BTreeSet<PathBuf> },
    /// The folder of the typed path of the open question, when its folders are not known and not
    /// asked for: it counts as asked.
    WantFolders,
    /// The paths whose branch the screen names: those that no look told count as asked.
    Branches(Vec<PathBuf>),
    /// zendo may look at `at` whether the recap of the worktree is out of date: it looks at most
    /// every `RECAP_EVERY`, and tells when it does (FILES-29).
    RecapCheck(std::time::Instant),
    /// The recap of the worktree is made again at the next check: its base changed (FILES-100).
    RecapAgain,
    /// The key that shows another version of the open document, held in read mode.
    Peek(crate::core::app::peek::Msg),
    /// The folders under `parent`, for a question about a file.
    Folders { parent: String, names: Vec<PathBuf> },
}

impl Files {
    /// The move that the operation of the open question waits for, until its next key or a change
    /// of the question (B4B-261, B4B-281).
    pub fn prompt_waits(&self) -> Option<&std::path::Path> {
        self.prompt_why.as_ref().filter(|(prompt, _)| self.prompt.as_ref() == Some(prompt)).map(|(_, path)| path.as_path())
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let said = match msg {
            Msg::Tree { act, works, at } => self.tree_act(act, works, at),
            Msg::Confirm { yes, at } => self.key_confirm(yes, at),
            Msg::Prompt { key, act, root } => self.key_prompt(key, act, &root),
            Msg::AskAgain(path) => {
                self.prompt = self.prompt.take().or_else(|| self.prompt_asked.take());
                self.prompt_why = self.prompt.clone().map(|prompt| (prompt, path));
                None
            }
            Msg::PromptMoved { old, new } => {
                self.prompt.iter_mut().for_each(|prompt| prompt.moved(&old, &new));
                None
            }
            Msg::Structure(now) => self.structure_loaded(*now),
            Msg::Done { op, result, at } => return self.done(op, result, at),
            Msg::Loaded { ticket, notes, gone, waiting, busy } => {
                let taken = self.loaded(ticket, notes, &gone, |path| waiting.iter().any(|w| w == path));
                if !taken {
                    return Vec::new();
                }
                self.disk.busy(busy);
                return [Some(Effect::Loaded), self.disk.take_again().then(|| self.reload())].into_iter().flatten().collect();
            }
            Msg::LoadFailed { ticket, error } => return self.load_failed(ticket, &error),
            Msg::NextLook => Some(Effect::Look(self.next_look())),
            Msg::Watch(paths) => self.watch(&paths).then_some(Effect::Watched),
            Msg::Seen { seen, session } => {
                let changed = self.seen(*seen, session);
                let load = changed.came.then(|| self.reload());
                return [Some(Effect::Seen(changed)), load].into_iter().flatten().collect();
            }
            Msg::Peek(msg) => {
                let (read, cancel) = self.peek.update(msg);
                return read.map(Effect::Peek).into_iter().chain(cancel.map(|ticket| Effect::Cancel(crate::core::app::Task::Peek, ticket))).collect();
            }
            Msg::Mark { root, known } => {
                let (ticket, replaced) = self.mark_ticket();
                let cancel = replaced.map(|old| Effect::Cancel(crate::core::app::Task::Marks, old));
                return cancel.into_iter().chain([Effect::Hash { ticket, root, known }]).collect();
            }
            Msg::TakePlace => self.place.take().map(Effect::Place),
            Msg::ByHand if self.opening().is_none_or(|path| Some(path) == self.current.as_ref()) => self.place.take().map(Effect::Place),
            Msg::AskHashes => Some(self.hash_asks()).filter(|asks| !asks.is_empty()).map(Effect::HashNotes),
            Msg::FollowAtLook => {
                self.follow_at_look();
                None
            }
            Msg::NotesView => {
                self.notes_changed();
                None
            }
            Msg::WantFolders => self.folders_wanted().map(Effect::WantFolders),
            Msg::StepNote(d) => self.step_note(d),
            Msg::Opened { ticket, path, read } => return self.answer_of_open(ticket, path, read.map(|n| *n)),
            Msg::Branches(wanted) => Some(Effect::Unknown(self.unknown_branches(wanted))),
            Msg::RecapCheck(at) if self.worktree.recap_check.is_some_and(|t| at.saturating_duration_since(t) < crate::core::app::RECAP_EVERY) => None,
            Msg::RecapCheck(at) => {
                self.worktree.recap_check = Some(at);
                Some(Effect::RecapDue)
            }
            other => self.change(other),
        };
        said.into_iter().collect()
    }

    /// The answer of a file operation: the library follows it, and tells the parent; the docs group
    /// gives a move to the tree, which pairs its two places, and a new folder (FILES-17, FILES-87).
    fn done(&mut self, op: crate::core::app::FileOp, result: Result<Option<String>, crate::core::app::Refusal>, at: chrono::DateTime<chrono::Local>) -> Vec<Effect> {
        use crate::core::app::FileOp;
        // A file that opens in a renamed folder opens under its new name (B4B-262).
        let mut reopen = None;
        let effect = match (op, result) {
            (FileOp::Delete { path }, Ok(_)) => Effect::Deleted(self.deleted(&path)),
            (FileOp::Move { old, target, done: Some(done) }, Ok(_)) => {
                // The file that opens, or its folder, moved (B4B-262, B4B-282).
                let file = self.open_moved(|path| (path == old.as_path()).then(|| target.clone()));
                self.moved(&old, &target);
                reopen = self.moved_inside(&old, &target).or(file);
                Effect::Moved { old, target, done }
            }
            // The model follows the file since it asked for the move (`move_file`).
            (FileOp::Move { old, target, done: None }, Ok(_)) => Effect::Followed { old, target },
            (FileOp::Make { path, .. }, Ok(body)) => {
                self.made(&path, &body.unwrap_or_default(), at);
                Effect::MadeFile(path)
            }
            (FileOp::MakeFolder { path }, Ok(_)) => Effect::MadeFolder(path),
            (op, Err(refusal)) => Effect::Refused { op, refusal },
        };
        [Some(effect), reopen].into_iter().flatten().collect()
    }

    /// The note `d` places after the open one shows, within the notes; with no notes none.
    fn step_note(&mut self, d: isize) -> Option<Effect> {
        let last = self.notes().len().checked_sub(1)?;
        let i = self.note_index().unwrap_or(0) as isize + d;
        self.show_note(i.clamp(0, last as isize) as usize);
        Some(Effect::Stepped)
    }

    /// The changes that tell the parent nothing but a load of the documents to ask for.
    fn change(&mut self, msg: Msg) -> Option<Effect> {
        match msg {
            Msg::Reload => return Some(self.reload()),
            Msg::ReloadSoon if self.notes.is_waiting() => self.disk.again(),
            Msg::ReloadSoon => return Some(self.reload()),
            Msg::Open { path, at } => return self.open(path, at),
            Msg::Refused { path, why } => self.refused = (self.current.as_ref() == Some(&path)).then_some((path, why)),
            Msg::WrapOpen { wrap, at } => return self.wrap_open(wrap, at),
            Msg::Asked { ticket, wrap } => self.asked(ticket, wrap),
            Msg::WriteWhenOpen => self.write_when_open(),
            Msg::DropOpen => self.drop_open(),
            Msg::Saved { path, body, at } => self.saved(path, &body, at),
            Msg::Moved { old, new } => self.moved(&old, &new),
            Msg::KeepAsIs(path) => self.keep_as_is(path),
            Msg::Sync(label) => self.sync = label,
            Msg::Marked { ticket, marks } => self.mark_changed(ticket, marks),
            Msg::Folders { parent, names } => self.folders_listed(parent, names),
            Msg::HasText { path, body, at } => self.has_text(path, &body, at),
            Msg::Hashed { body, hash } => self.hashed(&body, &hash),
            Msg::Today(date) => self.today = date,
            Msg::WhenOpen(place) => self.place = Some(place),
            Msg::RecapAgain => self.worktree.recap_check = None,
            _ => {}
        }
        None
    }
}
