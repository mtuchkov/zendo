//! The one input of the core (chapter 2 of the zendo book): each event from outside is a message,
//! a value that says what occurred, and each message goes into `update` (MSG-1, MSG-2, MSG-5).
//! The runtime brings the time with the message; the core reads no clock (MSG-3).
use super::*;

/// What can change the state. A message holds data only (MSG-6).
#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    Paste(String),
    Mouse(MouseEvent),
    /// The terminal got or lost the focus.
    Focus(bool),
    Agent(Event),
    /// The poll of the services, until each of them is a subscription.
    Tick,
    /// The find service has a result: the files of the repository, or the matches of a query.
    Found(crate::docs::grep::Out),
    /// The titles of files, and whether each is text, for the rows of the find panel.
    FindMeta(Vec<(PathBuf, String, bool)>),
    /// The file of the selected row of the find panel; none: it does not read.
    FindPreview { ticket: Ticket, note: Option<Box<Note>> },
    /// The short timer of a drag at the edge of the transcript.
    Pulse,
    /// The write of a file of zendo ended; the failure, if it failed (COMMAND-2).
    Wrote { file: Own, failure: Option<String> },
    /// The write of a document ended: the text that the file holds now, or the failure.
    NoteWritten { path: PathBuf, result: Result<String, String> },
    /// A document was not written: its file holds `disk`, a change from outside zendo.
    NoteOutside { path: PathBuf, disk: String },
    /// The documents as they are on the disk, the newest first; `gone` are the files from outside
    /// the notes folder that are there no more.
    NotesLoaded { ticket: Ticket, notes: Vec<Note>, gone: Vec<PathBuf> },
    /// A text that the core asked for; none when there is no such file or commit.
    WasRead { why: Why, text: Option<String> },
    /// A scan of the process tree: the process of zendo, the processes, and the groups that
    /// the model lists and that are still there.
    Procs { me: u32, procs: Vec<crate::procs::Proc>, exist: Vec<u32> },
    /// A process group got no stop signal: it is not a background process.
    StopRefused { pgid: u32, label: String },
    /// What is new in the terminals: their facts, the ones that ended, the messages of Claude
    /// Code.
    Terms(Box<crate::session::News>),
    /// The screens of the terminals that changed.
    Screens(Vec<(usize, crate::session::Snap)>),
    /// The program of a terminal did not start.
    TermFailed { n: usize, error: String },
    /// The light model can be used, or not: the answer of the check.
    ApiChecked(Option<crate::agent::api::Api>),
    /// The answer of the light model to one question, or its error.
    ApiAnswer { question: crate::agent::api::Question, result: Result<String, String> },
    /// The changes of a worktree, for its recap.
    WorktreeDiff { wt: PathBuf, diff: String },
    /// The files of the repository, for the `@` suggestions of an agent session.
    FilesListed { session: usize, files: Vec<PathBuf> },
    /// The folders in a folder of the repository.
    FoldersListed { parent: String, names: Vec<PathBuf> },
    /// The clipboard of the system, for the paste key: an image as a file, or text.
    Clipboard { into: PasteInto, image: Option<PathBuf>, text: Option<String> },
    /// What the file of a chip gave.
    ChipOpened { session: usize, ticket: Ticket, label: String, opened: crate::docs::disk::Opened },
    /// The input of a recap; none: no file needs one, or its file is not there.
    RecapInput { auto: bool, input: Option<Box<crate::docs::disk::RecapInput>> },
    /// What a look at the disk found.
    DiskSeen(Box<crate::docs::disk::Seen>),
    /// `project-structure.toml` as it is now.
    StructureLoaded(Box<crate::docs::disk::StructureNow>),
    /// The files whose text differs from the last visit that counted.
    FilesMarked(std::collections::BTreeSet<PathBuf>),
    /// The answer to a scan of the file tree.
    TreeScanned(Box<crate::docs::tree::Scanned>),
    /// A file operation ended. A new file comes with its first text.
    FileDone { op: FileOp, result: Result<Option<String>, Refusal> },
    /// The change of a setting in the config ended.
    ConfigSet { setting: Setting, failure: Option<String> },
    /// The write of the keys of an action ended: the keymap as it is now, or the failure.
    KeysWritten { word: String, result: Result<Box<KeysNow>, String> },
}

/// The keymap after a write of keys, read again from the config.
#[derive(Debug)]
pub struct KeysNow {
    /// The file that got the keys.
    pub path: PathBuf,
    pub keys: crate::keys::Keymap,
    pub problems: Vec<String>,
    /// The keymap file that the config names.
    pub file: Option<String>,
}

impl Msg {
    /// The type of the message, for the records of the time budget (BUDGET-3).
    pub fn kind(&self) -> &'static str {
        match self {
            Msg::Key(_) => "Key",
            Msg::Paste(_) => "Paste",
            Msg::Mouse(_) => "Mouse",
            Msg::Focus(_) => "Focus",
            Msg::Agent(_) => "Agent",
            Msg::Tick => "Tick",
            Msg::Found(_) => "Found",
            Msg::FindMeta(_) => "FindMeta",
            Msg::FindPreview { .. } => "FindPreview",
            Msg::Pulse => "Pulse",
            Msg::Wrote { .. } => "Wrote",
            Msg::NoteWritten { .. } => "NoteWritten",
            Msg::NoteOutside { .. } => "NoteOutside",
            Msg::NotesLoaded { .. } => "NotesLoaded",
            Msg::WasRead { .. } => "WasRead",
            Msg::Procs { .. } => "Procs",
            Msg::StopRefused { .. } => "StopRefused",
            Msg::Terms(_) => "Terms",
            Msg::Screens(_) => "Screens",
            Msg::TermFailed { .. } => "TermFailed",
            Msg::ApiChecked(_) => "ApiChecked",
            Msg::ApiAnswer { .. } => "ApiAnswer",
            Msg::WorktreeDiff { .. } => "WorktreeDiff",
            Msg::FilesListed { .. } => "FilesListed",
            Msg::FoldersListed { .. } => "FoldersListed",
            Msg::Clipboard { .. } => "Clipboard",
            Msg::ChipOpened { .. } => "ChipOpened",
            Msg::RecapInput { .. } => "RecapInput",
            Msg::DiskSeen(_) => "DiskSeen",
            Msg::StructureLoaded(_) => "StructureLoaded",
            Msg::FilesMarked(_) => "FilesMarked",
            Msg::TreeScanned(_) => "TreeScanned",
            Msg::FileDone { .. } => "FileDone",
            Msg::ConfigSet { .. } => "ConfigSet",
            Msg::KeysWritten { .. } => "KeysWritten",
        }
    }
}

/// The time of a message, as the runtime read it: on the clock that only goes forward, and on the
/// calendar of the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub instant: Instant,
    pub local: chrono::DateTime<Local>,
}

impl At {
    /// The time from `earlier` to this time; zero if `earlier` is later.
    pub fn since(&self, earlier: Instant) -> Duration {
        self.instant.saturating_duration_since(earlier)
    }

    pub fn today(&self) -> chrono::NaiveDate {
        self.local.date_naive()
    }
}

impl App {
    /// The only way into the state: the message changes it, and the commands that it asks for go
    /// back to the runtime (MSG-2, COMMAND-6).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Cmd> {
        self.now = at;
        self.files.today = at.today();
        match msg {
            Msg::Key(key) => self.on_key(key),
            Msg::Paste(text) => self.on_paste(text),
            Msg::Mouse(event) => self.on_mouse(event),
            Msg::Focus(focused) => self.on_focus(focused),
            Msg::Agent(event) => self.on_agent(event),
            Msg::Tick => self.tick(),
            Msg::Found(out) => self.found(out),
            Msg::FindMeta(metas) => self.find_meta_read(metas),
            Msg::FindPreview { ticket, note } => drop(self.files.find.preview.resolve(ticket, note.map(|note| *note))),
            Msg::Pulse => self.edge_scroll(),
            Msg::Wrote { file, failure } => self.wrote(file, failure),
            Msg::NoteWritten { path, result } => self.note_written(path, result),
            Msg::NoteOutside { path, disk } => self.note_outside(path, disk),
            Msg::NotesLoaded { ticket, notes, gone } => self.notes_loaded(ticket, notes, &gone),
            Msg::WasRead { why: Why::Peek(other, ticket), text } => self.peeked(other, ticket, text),
            Msg::WasRead { why: Why::DeltaHead(rel, ticket), text } => self.work.head_read(ticket, rel, text),
            Msg::WasRead { why: Why::Step { place, line }, text } => self.step_read(place, line, text.is_some()),
            Msg::Procs { me, procs, exist } => self.on_procs(me, &procs, &exist),
            Msg::StopRefused { pgid, label } => self.stop_refused(pgid, &label),
            Msg::Terms(news) => {
                self.cli.news(*news);
                self.cli_tick();
            }
            Msg::Screens(snaps) => self.cli.screens(snaps),
            Msg::TermFailed { n, error } => self.term_failed(n, &error),
            Msg::ApiChecked(api) => self.link.set_api(api),
            Msg::ApiAnswer { question, result } => self.api_answer(question, result),
            Msg::WorktreeDiff { wt, diff } => self.worktree_diff(wt, diff),
            Msg::FilesListed { session, files } => self.files_listed(session, files),
            Msg::FoldersListed { parent, names } => self.files.folders_listed(parent, names),
            Msg::Clipboard { into, image, text } => self.clipboard(into, image, text),
            Msg::ChipOpened { session, ticket, label, opened } => self.chip_opened(session, ticket, label, opened),
            Msg::RecapInput { auto, input } => self.recap_input(auto, input.map(|input| *input)),
            Msg::DiskSeen(seen) => self.disk_seen(*seen),
            Msg::StructureLoaded(now) => self.structure_loaded(*now),
            Msg::FilesMarked(changed) => self.files.mark_changed(changed),
            Msg::TreeScanned(answer) => {
                if self.files.tree_scanned(*answer, at.instant) {
                    self.mark_tree();
                }
            }
            Msg::FileDone { op, result } => self.file_done(op, result),
            Msg::ConfigSet { setting, failure } => self.config_set(setting, failure),
            Msg::KeysWritten { word, result } => self.keys_written(word, result),
        }
        self.take_out()
    }

    /// The commands that the state asked for since the last call, those of the files with them.
    pub fn take_out(&mut self) -> Vec<Cmd> {
        self.look_for_new_paths();
        self.ask_folders();
        self.ask_delta_head();
        self.out.append(&mut self.files.asks);
        self.out.append(&mut self.link.take_out());
        self.out.append(&mut self.cli.take_out());
        std::mem::take(&mut self.out)
    }

    /// FAIL-1: a write of a file of zendo that fails shows once, until a write passes again.
    fn wrote(&mut self, file: Own, failure: Option<String>) {
        let failed = failure.is_some();
        let name = match file {
            Own::State => "the state of zendo",
            Own::Logs => "the undo history",
        };
        if let Some(error) = failure.filter(|_| !self.write_failed.contains(&file)) {
            self.flash(format!("{name} is not saved: {error}"));
        }
        self.write_failed.retain(|f| *f != file);
        if failed {
            self.write_failed.push(file);
        }
    }

    /// The status bar says what the button changed, and whether the config has it (CMD-19).
    fn config_set(&mut self, setting: Setting, failure: Option<String>) {
        let word = match &setting {
            Setting::Sound(on) => format!("sound {}", if *on { "on" } else { "off" }),
            Setting::Music { word, .. } => word.clone(),
            Setting::TipsOff => match failure {
                Some(error) => return self.flash(format!("tips: not saved: {error}")),
                None => return,
            },
        };
        match failure {
            None => self.flash(word),
            Some(error) => self.flash(format!("{word}; not saved: {error}")),
        }
    }
}
