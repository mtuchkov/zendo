//! The messages of the library that the root and the runtime send, built here so that they name no
//! message of a child of the group (COMP-5, step S6): each one calls the constructor of the
//! navigation group, which builds the message of its child (COMP-2). Each one is written by
//! hand: the search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::navigation;
use crate::core::shared::FileOp;
use crate::core::shared::Other;
use crate::core::shared::Place;
use crate::core::shared::Refusal;
use crate::core::shared::Ticket;
use crate::core::shared::Visible;
use crate::core::shared::Wrap;
use crate::core::shared::disk::Look;
use crate::core::shared::disk::Seen;
use crate::core::shared::field_msg::FieldMsg;
use crate::core::shared::note::Note;
use crate::keys::QuestionAct;
use crate::text::shared::Shared;
use std::path::PathBuf;

impl Msg {
    /// A new file or folder from the tree (FILES-17); `works`: a worktree view shows, and the agent
    /// of its worktree answers now, so a popup asks first (FILES-37); `at`: the folder of the
    /// selection of the tree, where a new file or folder starts.
    pub fn library_new_file(folder: bool, works: bool, at: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_new_file(folder, works, at))
    }

    /// `d`, `r` or `m` (`what`) on the file `rel` of the tree, from its root (FILES-37); `works`
    /// and `at` as in `NewFile`.
    pub fn library_file_act(rel: Option<PathBuf>, what: char, works: bool, at: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_file_act(rel, what, works, at))
    }

    /// The answer of the popup: `y` goes on, any other key drops the action; `at` as in `Tree`.
    pub(in crate::core::docs) fn library_confirm(yes: bool, at: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_confirm(yes, at))
    }

    /// The operation of the last question waits for the move of this path: the question opens
    /// again with its text, and its line says why (B4B-245, B4B-261).
    pub fn library_ask_again(path: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_ask_again(path))
    }

    /// The tree moved `old` to `new`, both from the root of the repository: the paths of the open
    /// question follow (B4B-281).
    pub fn library_prompt_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_prompt_moved(old, new))
    }

    /// The delete of the folder `path` went to the runtime: until its answer, write mode does not
    /// start on a file in it (FILES-129).
    pub fn library_deleting(path: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_deleting(path))
    }

    /// Another overlay took a key while the question about a file was open: the second question
    /// of the delete of a folder waits again (FILES-133).
    pub fn library_covered() -> Msg {
        Msg::Navigation(navigation::Msg::library_covered())
    }

    /// The folder of the typed path of the open question, when its folders are not known and not
    /// asked for: it counts as asked, and the runtime lists it.
    pub fn library_want_folders() -> Msg {
        Msg::Navigation(navigation::Msg::library_want_folders())
    }

    /// The answer of the look with the number of the next look makes the screen follow the active
    /// agent session.
    pub fn library_follow_at_look() -> Msg {
        Msg::Navigation(navigation::Msg::library_follow_at_look())
    }

    /// The rows of the Notes view are made again, with the date of today (FILES-69).
    pub(in crate::core::docs) fn library_notes_view() -> Msg {
        Msg::Navigation(navigation::Msg::library_notes_view())
    }

    /// The runtime did the file operation `op`, or refused it.
    pub fn library_done(op: FileOp, result: Result<Option<String>, Refusal>) -> Msg {
        Msg::Navigation(navigation::Msg::library_done(op, result))
    }

    /// `tree.undo`: the question about the newest action of the tree (FILES-135).
    pub fn library_undo(ws: usize) -> Msg {
        Msg::TreeUndo { ws }
    }

    /// zendo starts: the runtime cleans the trash (FILES-144).
    pub fn library_clean_trash() -> Msg {
        Msg::Navigation(navigation::Msg::library_clean_trash())
    }

    /// zendo starts: the runtime looks for the folders of deletes that did not finish, and the
    /// library moves them back or names them (FILES-151).
    pub fn library_find_left() -> Msg {
        Msg::Navigation(navigation::Msg::library_find_left())
    }

    /// Read the documents again.
    pub fn library_reload() -> Msg {
        Msg::Navigation(navigation::Msg::library_reload())
    }

    /// Read the documents again after the load that waits, or now when none waits: a look that
    /// saw a change asks no second load in the ordered lane (S75-1).
    pub fn library_reload_soon() -> Msg {
        Msg::Navigation(navigation::Msg::library_reload_soon())
    }

    /// The look at the disk `look`, which goes with the notes folder, the open document and the
    /// number of the next look; the paths that the screen names, to watch.
    pub fn library_look(look: Box<Look>) -> Msg {
        Msg::Navigation(navigation::Msg::library_look(look))
    }

    /// The message `Watch` of the library.
    pub fn library_watch(path: Vec<PathBuf>) -> Msg {
        Msg::Navigation(navigation::Msg::library_watch(path))
    }

    /// What a look found, for the active agent session that the root told last (`Session`).
    pub fn library_seen(seen: Box<Seen>) -> Msg {
        Msg::Navigation(navigation::Msg::library_seen(seen))
    }

    /// The active agent session is `n` now: a look follows its checkout (FILES-38, FILES-42).
    pub fn library_session(n: usize) -> Msg {
        Msg::Navigation(navigation::Msg::library_session(n))
    }

    /// The paths whose branch the screen names: those whose branch the library neither knows nor
    /// waits for count as asked.
    pub fn library_branches(path: Vec<PathBuf>) -> Msg {
        Msg::Navigation(navigation::Msg::library_branches(path))
    }

    /// Ask the runtime for the hashes of the texts that wait for one (BUDGET-1); the runtime made
    /// the hash `hash` of the text `body`.
    pub fn library_ask_hashes() -> Msg {
        Msg::Navigation(navigation::Msg::library_ask_hashes())
    }

    /// The documents of load `ticket` came, and the paths that are gone; `waiting`: the documents
    /// that keep the text of the model, whose writes wait (the docs group gives them) or whose
    /// read was busy; `busy`: the reads that a second zendo held, which a look reads again when
    /// its write ends (S71-27, S73-6); `held`: the document of the note pane that write mode
    /// holds, which stays open while its file is gone and follows a rename (TOOLS-16).
    pub fn library_loaded(
        ticket: Ticket,
        notes: Vec<Note>,
        gone: Vec<PathBuf>,
        waiting: Vec<PathBuf>,
        busy: Vec<PathBuf>,
        held: Option<PathBuf>,
    ) -> Msg {
        Msg::Navigation(navigation::Msg::library_loaded(
            ticket, notes, gone, waiting, busy, held,
        ))
    }

    /// The load of the documents failed, with the reason.
    pub fn library_load_failed(ticket: Ticket, error: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_load_failed(ticket, error))
    }

    /// The day of the update is today (FILES-69).
    pub fn library_today() -> Msg {
        Msg::Navigation(navigation::Msg::library_today())
    }

    /// The document `path` is on disk with `body` since the time of the update.
    pub fn library_saved(path: PathBuf, body: Shared) -> Msg {
        Msg::Navigation(navigation::Msg::library_saved(path, body))
    }

    /// The note `d` places after the open one shows, within the notes.
    pub fn library_step_note(by: isize) -> Msg {
        Msg::Navigation(navigation::Msg::library_step_note(by))
    }

    /// The file `path` opens, from the time of the update (DOC-13).
    pub fn library_open(path: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_open(path))
    }

    /// Write mode starts on the document that opens, when it shows, or now when none opens
    /// (FILES-19); the user chose the document that shows: the open that waits is dropped (DOC-12).
    pub fn library_write_when_open() -> Msg {
        Msg::Navigation(navigation::Msg::library_write_when_open())
    }

    /// The message `DropOpen` of the library.
    pub fn library_drop_open() -> Msg {
        Msg::Navigation(navigation::Msg::library_drop_open())
    }

    /// Write mode starts on the document that shows: the library tells when its file could not be
    /// read, so that it is no new note (S71-21, FAIL-5).
    pub fn library_may_write() -> Msg {
        Msg::Navigation(navigation::Msg::library_may_write())
    }

    /// The open `ticket` of `path` with the text that the library has asks for `wrap`, with the
    /// part of the screen `visible` (DOC-9); the read view has the wrap `wrap` at the time of the
    /// update (DOC-14).
    pub fn library_ask(
        ticket: u64,
        path: PathBuf,
        text: Option<String>,
        wrap: Wrap,
        visible: Visible,
    ) -> Msg {
        Msg::Navigation(navigation::Msg::library_ask(
            ticket, path, text, wrap, visible,
        ))
    }

    /// The message `WrapOpen` of the library.
    pub fn library_wrap_open(wrap: Wrap) -> Msg {
        Msg::Navigation(navigation::Msg::library_wrap_open(wrap))
    }

    /// The document `path` that opened could not be read, for the reason `why` (S71-21).
    pub fn library_refused(path: PathBuf, why: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_refused(path, why))
    }

    /// The reader goes to `place` when the text of the open document comes; take the place, which
    /// waits while a document opens (DOC-12).
    pub fn library_when_open(place: Place) -> Msg {
        Msg::Navigation(navigation::Msg::library_when_open(place))
    }

    /// The message `TakePlace` of the library.
    pub(in crate::core::docs) fn library_take_place() -> Msg {
        Msg::Navigation(navigation::Msg::library_take_place())
    }

    /// The user moves the view of the document that shows, or edits it: the place of an open of
    /// that document goes, and the place of an open of another document stays (A6W-140).
    pub fn library_by_hand() -> Msg {
        Msg::Navigation(navigation::Msg::library_by_hand())
    }

    /// The document `path` stays as it is: it went to spec (SPEC-7).
    pub fn library_keep_as_is(path: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_keep_as_is(path))
    }

    /// Ask for the files of `known` (path from `root`, hash of the text) that changed, for the
    /// marks of the tree.
    pub fn library_mark(root: PathBuf, known: Vec<(String, String)>) -> Msg {
        Msg::Navigation(navigation::Msg::library_mark(root, known))
    }

    /// The worktree `wt` of the worktree view, with its base and the name of the base: the runtime
    /// reads its changes for the recap at most every `RECAP_EVERY` (FILES-29).
    pub fn library_recap(wt: PathBuf, base: Option<String>, name: String) -> Msg {
        Msg::Navigation(navigation::Msg::library_recap(wt, base, name))
    }

    /// The recap of the worktree is made again at the next check: its base changed (FILES-100).
    pub fn library_recap_again() -> Msg {
        Msg::Navigation(navigation::Msg::library_recap_again())
    }

    /// The key of the other version `other` of the open document came, held in read mode: while a
    /// document of the repository is open, the library asks the runtime for that version
    /// (FILES-45, FILES-48).
    pub fn library_peek_hold(other: Other) -> Msg {
        Msg::Navigation(navigation::Msg::library_peek_hold(other))
    }

    /// The text of the other version `other` of the open document came for `ticket`; none: there
    /// is none. It counts while the key of `other` is held (FILES-45, FILES-48).
    pub fn library_peek_read(ticket: Ticket, other: Other, text: Option<String>) -> Msg {
        Msg::Navigation(navigation::Msg::library_peek_read(ticket, other, text))
    }

    /// A key event while a key may be held: its release (`up`), or a key that is no key of another
    /// version (`held` false), ends the hold (FILES-45).
    pub fn library_peek_key(up: bool, held: bool) -> Msg {
        Msg::Navigation(navigation::Msg::library_peek_key(up, held))
    }

    /// The time goes on: the held key is up when no auto-repeat of it came for a while (FILES-46).
    pub fn library_peek_tick() -> Msg {
        Msg::Navigation(navigation::Msg::library_peek_tick())
    }

    /// A key `key` with its action `act` of `[question]` while a question about a file of the
    /// repository `root` is open.
    pub fn library_prompt(key: FieldMsg, act: Option<QuestionAct>, root: PathBuf) -> Msg {
        Msg::Navigation(navigation::Msg::library_prompt(key, act, root))
    }
}
