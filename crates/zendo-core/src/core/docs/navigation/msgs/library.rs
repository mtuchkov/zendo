//! The messages of the library as the navigation group takes them, built here for the constructors
//! of the docs group, so that the docs group names no message of a child of the navigation
//! group (COMP-2, COMP-5). Each one is written by hand: the search of the code sees a function
//! as an item, not one that a macro writes.
use crate::core::docs::navigation::Msg;
use crate::core::docs::navigation::library;
use crate::core::shared::FileOp;
use crate::core::shared::Other;
use crate::core::shared::Place;
use crate::core::shared::Refusal;
use crate::core::shared::Ticket;
use crate::core::shared::TreeEntry;
use crate::core::shared::Visible;
use crate::core::shared::Wrap;
use crate::core::shared::disk::Look;
use crate::core::shared::disk::Seen;
use crate::core::shared::field_msg::{FieldAt, FieldMsg};
use crate::core::shared::note::Note;
use crate::keys::QuestionAct;
use crate::text::shared::Shared;
use std::path::PathBuf;

impl Msg {
    /// A new file or folder from the tree (FILES-17); `works`: a worktree view shows, and the agent
    /// of its worktree answers now, so a popup asks first (FILES-37); `at`: the folder of the
    /// selection of the tree, where a new file or folder starts.
    pub(in crate::core::docs) fn library_new_file(folder: bool, works: bool, at: String) -> Msg {
        Msg::Library(library::Msg::NewFile { folder, works, at })
    }

    /// `d`, `r` or `m` (`what`) on the file `rel` of the tree, or `D` on its folder `rel`
    /// (FILES-126), from its root (FILES-37); `works` and `at` as in `NewFile`.
    pub(in crate::core::docs) fn library_file_act(
        rel: Option<PathBuf>,
        what: char,
        works: bool,
        at: String,
    ) -> Msg {
        Msg::Library(library::Msg::FileAct {
            rel,
            what,
            works,
            at,
        })
    }

    /// The answer of the popup: `y` goes on, any other key drops the action; `at` as in `Tree`.
    pub(in crate::core::docs) fn library_confirm(yes: bool, at: String) -> Msg {
        Msg::Library(library::Msg::Confirm { yes, at })
    }

    /// The operation of the last question waits for the move of this path: the question opens
    /// again with its text, and its line says why (B4B-245, B4B-261).
    pub(in crate::core::docs) fn library_ask_again(path: PathBuf) -> Msg {
        Msg::Library(library::Msg::AskAgain(path))
    }

    /// The tree moved `old` to `new`, both from the root of the repository: the paths of the open
    /// question follow (B4B-281).
    pub(in crate::core::docs) fn library_prompt_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Library(library::Msg::PromptMoved { old, new })
    }

    /// The delete of the folder `path` went to the runtime (FILES-129).
    pub(in crate::core::docs) fn library_deleting(path: PathBuf) -> Msg {
        Msg::Library(library::Msg::Deleting(path))
    }

    /// Another overlay took a key while the question was open (FILES-133).
    pub(in crate::core::docs) fn library_covered() -> Msg {
        Msg::Library(library::Msg::Covered)
    }

    /// The folder of the typed path of the open question, when its folders are not known and not
    /// asked for: it counts as asked, and the runtime lists it.
    pub(in crate::core::docs) fn library_want_folders() -> Msg {
        Msg::Library(library::Msg::WantFolders)
    }

    /// The answer of the look with the number of the next look makes the screen follow the active
    /// agent session.
    pub(in crate::core::docs) fn library_follow_at_look() -> Msg {
        Msg::Library(library::Msg::FollowAtLook)
    }

    /// The rows of the Notes view are made again, with the date of today (FILES-69).
    pub(in crate::core::docs) fn library_notes_view() -> Msg {
        Msg::Library(library::Msg::NotesView)
    }

    /// The runtime did the file operation `op`, or refused it.
    pub(in crate::core::docs) fn library_done(
        op: FileOp,
        result: Result<Option<String>, Refusal>,
    ) -> Msg {
        Msg::Library(library::Msg::Done { op, result })
    }

    /// `tree.undo`: the question about the newest action of the tree (FILES-135).
    pub(in crate::core::docs) fn library_undo(newest: Option<TreeEntry>) -> Msg {
        Msg::Library(library::Msg::Undo { newest })
    }

    /// zendo starts: the runtime cleans the trash (FILES-144).
    pub(in crate::core::docs) fn library_clean_trash() -> Msg {
        Msg::Library(library::Msg::CleanTrash)
    }

    /// zendo starts: the runtime looks for the folders of deletes that did not finish (FILES-151).
    pub(in crate::core::docs) fn library_find_left() -> Msg {
        Msg::Library(library::Msg::FindLeft)
    }

    /// Read the documents again.
    pub(in crate::core::docs) fn library_reload() -> Msg {
        Msg::Library(library::Msg::Reload)
    }

    /// Read the documents again after the load that waits, or now when none waits: a look that
    /// saw a change asks no second load in the ordered lane (S75-1).
    pub(in crate::core::docs) fn library_reload_soon() -> Msg {
        Msg::Library(library::Msg::ReloadSoon)
    }

    /// The look at the disk `look`, which goes with the notes folder, the open document and the
    /// number of the next look; the paths that the screen names, to watch.
    pub(in crate::core::docs) fn library_look(look: Box<Look>) -> Msg {
        Msg::Library(library::Msg::Look(look))
    }

    /// The message `Watch` of the library.
    pub(in crate::core::docs) fn library_watch(path: Vec<PathBuf>) -> Msg {
        Msg::Library(library::Msg::Watch(path))
    }

    /// What a look found, for the active agent session that the root told last (`Session`).
    pub(in crate::core::docs) fn library_seen(seen: Box<Seen>) -> Msg {
        Msg::Library(library::Msg::Seen(seen))
    }

    /// The active agent session is `n` now: a look follows its checkout (FILES-38, FILES-42).
    pub(in crate::core::docs) fn library_session(n: usize) -> Msg {
        Msg::Library(library::Msg::Session(n))
    }

    /// The paths whose branch the screen names: those whose branch the library neither knows nor
    /// waits for count as asked.
    pub(in crate::core::docs) fn library_branches(path: Vec<PathBuf>) -> Msg {
        Msg::Library(library::Msg::Branches(path))
    }

    /// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1); the runtime made
    /// the hash `hash` of the text `body`.
    pub(in crate::core::docs) fn library_ask_hashes() -> Msg {
        Msg::Library(library::Msg::AskHashes)
    }

    /// The documents of load `ticket` came, and the paths that are gone; `waiting`: the documents
    /// that keep the text of the model, whose writes wait (the docs group gives them) or whose
    /// read was busy; `busy`: the reads that a second zendo held, which a look reads again when
    /// its write ends (S71-27, S73-6); `held`: the document of the note pane that write mode
    /// holds, which stays open while its file is gone and follows a rename (TOOLS-16).
    pub(in crate::core::docs) fn library_loaded(
        ticket: Ticket,
        notes: Vec<Note>,
        gone: Vec<PathBuf>,
        waiting: Vec<PathBuf>,
        busy: Vec<PathBuf>,
        held: Option<PathBuf>,
    ) -> Msg {
        Msg::Library(library::Msg::Loaded {
            ticket,
            notes,
            gone,
            waiting,
            busy,
            held,
        })
    }

    /// The load of the documents failed, with the reason.
    pub(in crate::core::docs) fn library_load_failed(ticket: Ticket, error: String) -> Msg {
        Msg::Library(library::Msg::LoadFailed { ticket, error })
    }

    /// The day of the update is today (FILES-69).
    pub(in crate::core::docs) fn library_today() -> Msg {
        Msg::Library(library::Msg::Today)
    }

    /// The document `path` is on disk with `body` since the time of the update.
    pub(in crate::core::docs) fn library_saved(path: PathBuf, body: Shared) -> Msg {
        Msg::Library(library::Msg::Saved { path, body })
    }

    /// The note `d` places after the open one shows, within the notes.
    pub(in crate::core::docs) fn library_step_note(by: isize) -> Msg {
        Msg::Library(library::Msg::StepNote(by))
    }

    /// The file `path` opens, from the time of the update (DOC-13).
    pub(in crate::core::docs) fn library_open(path: PathBuf) -> Msg {
        Msg::Library(library::Msg::Open { path })
    }

    /// Write mode starts on the document that opens, when it shows, or now when none opens
    /// (FILES-19); the user chose the document that shows: the open that waits is dropped (DOC-12).
    pub(in crate::core::docs) fn library_write_when_open() -> Msg {
        Msg::Library(library::Msg::WriteWhenOpen)
    }

    /// The message `DropOpen` of the library.
    pub(in crate::core::docs) fn library_drop_open() -> Msg {
        Msg::Library(library::Msg::DropOpen)
    }

    /// Write mode starts on the document that shows: the library tells when its file could not be
    /// read, so that it is no new note (S71-21, FAIL-5).
    pub(in crate::core::docs) fn library_may_write() -> Msg {
        Msg::Library(library::Msg::MayWrite)
    }

    /// The open `ticket` of `path` with the text that the library has asks for `wrap`, with the
    /// part of the screen `visible` (DOC-9); the read view has the wrap `wrap` at the time of the
    /// update (DOC-14).
    pub(in crate::core::docs) fn library_ask(
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
        wrap: Wrap,
        visible: Visible,
    ) -> Msg {
        Msg::Library(library::Msg::Ask {
            ticket,
            path,
            text,
            wrap,
            visible,
        })
    }

    /// The message `WrapOpen` of the library.
    pub(in crate::core::docs) fn library_wrap_open(wrap: Wrap) -> Msg {
        Msg::Library(library::Msg::WrapOpen { wrap })
    }

    /// The document `path` that opened could not be read, for the reason `why` (S71-21).
    pub(in crate::core::docs) fn library_refused(path: PathBuf, why: String) -> Msg {
        Msg::Library(library::Msg::Refused { path, why })
    }

    /// The reader goes to `place` when the text of the open document comes; take the place, which
    /// waits while a document opens (DOC-12).
    pub(in crate::core::docs) fn library_when_open(place: Place) -> Msg {
        Msg::Library(library::Msg::WhenOpen(place))
    }

    /// The message `TakePlace` of the library.
    pub(in crate::core::docs) fn library_take_place() -> Msg {
        Msg::Library(library::Msg::TakePlace)
    }

    /// The user moves the view of the document that shows, or edits it: the place of an open of
    /// that document goes, and the place of an open of another document stays (A6W-140).
    pub(in crate::core::docs) fn library_by_hand() -> Msg {
        Msg::Library(library::Msg::ByHand)
    }

    /// The document `path` stays as it is: it went to spec (SPEC-7).
    pub(in crate::core::docs) fn library_keep_as_is(path: PathBuf) -> Msg {
        Msg::Library(library::Msg::KeepAsIs(path))
    }

    /// Ask for the files of `known` (path from `root`, hash of the text) that changed, for the
    /// marks of the tree.
    pub(in crate::core::docs) fn library_mark(root: PathBuf, known: Vec<(String, String)>) -> Msg {
        Msg::Library(library::Msg::Mark { root, known })
    }

    /// The worktree `wt` of the worktree view, with its base and the name of the base: the runtime
    /// reads its changes for the recap at most every `RECAP_EVERY` (FILES-29).
    pub(in crate::core::docs) fn library_recap(
        wt: PathBuf,
        base: Option<String>,
        name: String,
    ) -> Msg {
        Msg::Library(library::Msg::Recap { wt, base, name })
    }

    /// The recap of the worktree is made again at the next check: its base changed (FILES-100).
    pub(in crate::core::docs) fn library_recap_again() -> Msg {
        Msg::Library(library::Msg::RecapAgain)
    }

    /// The key of the other version `other` of the open document came, held in read mode: while a
    /// document of the repository is open, the library asks the runtime for that version
    /// (FILES-45, FILES-48).
    pub(in crate::core::docs) fn library_peek_hold(other: Other) -> Msg {
        Msg::Library(library::Msg::PeekHold { other })
    }

    /// The text of the other version `other` of the open document came for `ticket`; none: there
    /// is none. It counts while the key of `other` is held (FILES-45, FILES-48).
    pub(in crate::core::docs) fn library_peek_read(
        ticket: Ticket,
        other: Other,
        text: Option<String>,
    ) -> Msg {
        Msg::Library(library::Msg::PeekRead {
            ticket,
            other,
            text,
        })
    }

    /// A key event while a key may be held: its release (`up`), or a key that is no key of another
    /// version (`held` false), ends the hold (FILES-45).
    pub(in crate::core::docs) fn library_peek_key(up: bool, held: bool) -> Msg {
        Msg::Library(library::Msg::PeekKey { up, held })
    }

    /// The time goes on: the held key is up when no auto-repeat of it came for a while (FILES-46).
    pub(in crate::core::docs) fn library_peek_tick() -> Msg {
        Msg::Library(library::Msg::PeekTick)
    }

    /// A key `key` with its action `act` of `[question]` while a question about a file of the
    /// repository `root` is open.
    pub(in crate::core::docs) fn library_prompt(
        key: FieldMsg,
        act: Option<QuestionAct>,
        root: PathBuf,
    ) -> Msg {
        match key {
            FieldMsg::Key { key, .. } => Msg::Library(library::Msg::Prompt { key, act, root }),
            FieldMsg::Paste(text) => Msg::Field {
                at: FieldAt::Prompt,
                msg: FieldMsg::Paste(text),
            },
        }
    }
}
