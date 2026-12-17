//! A command that panics: its failure comes to the core as a message, as the failure of each
//! other command does (COMMAND-2, FAIL-1), and the thread that did it goes on: the lane of the
//! commands in order does the next write. A safe command that panics sends the failure of the
//! guard too (COMMAND-10).
use std::any::Any;
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use super::executor::Perform;
use super::perform::Context;
use super::terminal::Restore;
use crate::core::app::{Cmd, FileOp, Msg, Own, PasteInto, Refusal, SafeCmd, Setting, Ticket, Why};
use crate::core::{agent, app, base_pick, chat_input, conflicts, docs, find, fonts, jobs, library, link, recaps, rekey, side_chats, status, tree as core_tree, work, writes};
use crate::core::chat_input::News;
use crate::core::docs::large::LargeCmd;
use crate::core::side_chats::ForkEdit;
use crate::core::shared::tree as docs_tree;
use crate::docs::disk;
use crate::docs::disk::StructureNow;
use crate::core::shared::tree::base::{AtBase, BaseSaid};
use crate::setup::state;
use std::{fmt, thread};
use tokio::sync::mpsc::UnboundedSender;

/// `perform` of `command`; a panic in it gives the failure of the command.
pub(super) fn guarded(perform: Perform, command: Cmd, context: &Context) -> Vec<Msg> {
    let (name, asked) = (name_of(&command), Asked::of(&command));
    match catch(|| perform(command, context)) {
        Ok(messages) => messages,
        Err(panic) => asked.failed(name, reason(panic.as_ref())),
    }
}

/// `work` of the command `command` on a thread of its own, such as a look or a scan of a
/// source: a panic in it sends the failure of the command to `sink`.
pub(super) fn caught(sink: &UnboundedSender<Msg>, command: &Cmd, work: impl FnOnce()) {
    let (name, asked) = (name_of(command), Asked::of(command));
    if let Err(panic) = catch(work) {
        asked.failed(name, reason(panic.as_ref())).into_iter().for_each(|msg| drop(sink.send(msg)));
    }
}

/// `work` of the safe command `command` (COMMAND-9) where the runtime takes it before `perform`,
/// such as the abort of a cancel on the thread of the loop: a panic in it sends the failure of the
/// guard to `sink` (COMMAND-10). A safe command has no answer, so the failure is all that comes.
pub(super) fn safe(sink: &UnboundedSender<Msg>, command: SafeCmd, work: impl FnOnce(SafeCmd)) {
    let name = word(&command);
    if let Err(panic) = catch(|| work(command)) {
        drop(sink.send(Msg::Status(status::Msg::CommandFailed { command: name, error: reason(panic.as_ref()) })));
    }
}

/// `work`, with its panic caught: the hook of the terminal leaves the terminal to the loop, which
/// goes on, also where the work runs on the thread of the loop (COMMAND-10, FAIL-8).
fn catch<R>(work: impl FnOnce() -> R) -> thread::Result<R> {
    catch_unwind(AssertUnwindSafe(|| Restore::guarded(work)))
}

/// What the core waits for after a command, with the part of the command that its answer names.
enum Asked {
    Write(Own),
    Note(PathBuf),
    /// A command of the backup of the file.
    Backup(PathBuf),
    Notes(Ticket),
    Read(Why),
    /// The read of the text of `rel` at a base of the delta, for the ticket.
    Head(String, Ticket),
    Open(u64, PathBuf),
    Preview(Ticket),
    Font(String, String),
    File(FileOp),
    Config(Setting),
    Keys(String),
    /// The question to the light model about free keys (REKEY-13).
    Hint(u64),
    Api(link::Question),
    /// The question to the light model about the lost changes of a backup, by its ticket
    /// (WRITE-20).
    Lost(u64),
    Clipboard(PasteInto),
    Chip(usize, Ticket, String),
    State,
    Structure,
    Hashes(Ticket),
    Files(usize),
    Folders(String),
    Base(base_pick::Cmd),
    /// A question about the checkouts of the forks, by its ticket.
    Forks(u64),
    /// The look at an edit of a fork.
    ForkEdit(Box<ForkEdit>),
    Recap(bool),
    Apis,
    ApiCheck,
    Dropped(String),
    Titles,
    Scan(docs_tree::Scan),
    /// The key of the input of a diff of the delta pane.
    Diff(u64),
    /// A scan or a read of a large document: its answer holds the failure (A6b draft).
    Large(LargeCmd),
    /// No answer, an answer that the core does not wait for, or an answer that has no value
    /// for "it failed": a look at the disk, whose next look comes in a second.
    Nothing,
}

impl Asked {
    fn of(command: &Cmd) -> Self {
        match command {
            Cmd::Write { file, .. } => Asked::Write(*file),
            Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { path, .. })) => Asked::Note(path.clone()),
            Cmd::Docs(docs::Cmd::Conflicts(conflicts::Cmd::Explain { ticket, .. })) => Asked::Lost(*ticket),
            Cmd::Docs(docs::Cmd::Conflicts(conflicts::Cmd::Look { path } | conflicts::Cmd::Keep { path, .. } | conflicts::Cmd::Choose { path, .. })) => Asked::Backup(path.clone()),
            Cmd::Docs(docs::Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) => Asked::Notes(*ticket),
            Cmd::Read { why, .. } => Asked::Read(why.clone()),
            Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument { ticket, path, .. })) => Asked::Open(*ticket, path.clone()),
            Cmd::Docs(docs::Cmd::Find(find::Cmd::Preview { ticket, .. })) => Asked::Preview(*ticket),
            Cmd::Fonts(fonts::Cmd::Set { family, name, .. }) => Asked::Font(family.clone(), name.clone()),
            Cmd::File(op) => Asked::File(op.clone()),
            Cmd::SetConfig { setting, .. } => Asked::Config(setting.clone()),
            Cmd::Rekey { ask: rekey::Cmd::Write { word, .. }, .. } => Asked::Keys(word.clone()),
            Cmd::Rekey { ask: rekey::Cmd::Ask { generation, .. }, .. } => Asked::Hint(*generation),
            Cmd::Agent(agent::Cmd::Link(link::Cmd::AskApi { question, .. })) => Asked::Api(question.clone()),
            Cmd::ReadClipboard { into } => Asked::Clipboard(*into),
            Cmd::Agent(agent::Cmd::ChatInput(chat_input::Cmd::OpenChip { session, ticket, label, .. })) => Asked::Chip(*session, *ticket, label.clone()),
            Cmd::LoadState { .. } => Asked::State,
            Cmd::Docs(docs::Cmd::Tree(core_tree::Cmd::LoadStructure { .. })) => Asked::Structure,
            Cmd::Docs(docs::Cmd::Library(library::Cmd::HashFiles { ticket, .. })) => Asked::Hashes(*ticket),
            Cmd::Agent(agent::Cmd::ChatInput(chat_input::Cmd::ListFiles { session })) => Asked::Files(*session),
            Cmd::Docs(docs::Cmd::Library(library::Cmd::ListFolders { parent, .. })) => Asked::Folders(parent.clone()),
            Cmd::Base(ask) => Asked::Base(ask.clone()),
            Cmd::Agent(agent::Cmd::Jobs(jobs::Cmd::Recaps(recaps::Cmd::Input { auto, .. }))) => Asked::Recap(*auto),
            Cmd::Agent(agent::Cmd::Link(link::Cmd::FindApi(_))) => Asked::Apis,
            Cmd::Agent(agent::Cmd::Link(link::Cmd::CheckApi(_))) => Asked::ApiCheck,
            Cmd::Agent(agent::Cmd::ChatInput(chat_input::Cmd::DroppedFiles { text })) => Asked::Dropped(text.clone()),
            Cmd::Docs(docs::Cmd::Find(find::Cmd::Titles { .. })) => Asked::Titles,
            Cmd::Docs(docs::Cmd::Tree(core_tree::Cmd::ScanTree(scan))) => Asked::Scan(scan.clone()),
            Cmd::Docs(docs::Cmd::Work(work::Cmd::Diff(ask))) => Asked::Diff(ask.key),
            Cmd::Docs(docs::Cmd::Work(work::Cmd::Read { rel, ticket, .. })) => Asked::Head(rel.clone(), *ticket),
            Cmd::Large(command) => Asked::Large(command.clone()),
            Cmd::Agent(agent::Cmd::Forks(side_chats::Cmd::Number { ticket, .. } | side_chats::Cmd::Dirty { ticket, .. })) => Asked::Forks(*ticket),
            Cmd::Agent(agent::Cmd::Forks(side_chats::Cmd::Edit(edit))) => Asked::ForkEdit(edit.clone()),
            _ => Asked::Nothing,
        }
    }

    /// The messages of the command `name` that failed with `error`: its own answer, which ends
    /// the wait of the core, and for an answer that holds no failure, the failure beside it.
    fn failed(self, name: String, error: String) -> Vec<Msg> {
        let told = Msg::Status(status::Msg::CommandFailed { command: name, error: error.clone() });
        match self.told(error) {
            (Some(answer), true) => vec![answer],
            (answer, _) => answer.into_iter().chain([told]).collect(),
        }
    }

    /// The answer of the command, and whether it holds the failure `error`: else it is the
    /// answer of "nothing found", or none.
    fn told(self, error: String) -> (Option<Msg>, bool) {
        let answer = match self {
            Asked::Write(file) => Msg::Wrote { file, failure: Some(error) },
            Asked::Note(path) => Msg::docs(writes::News::Written { path, result: Err(error) }),
            Asked::Backup(path) => Msg::docs(conflicts::News::Found { path, found: conflicts::Found::Failed(error) }),
            Asked::Notes(ticket) => Msg::docs(library::News::LoadFailed { ticket, error }),
            Asked::Large(command) => super::range_read::told(command.failed(error)),
            Asked::Font(family, name) => Msg::Fonts(fonts::Msg::Set { family, name, result: Err(error) }),
            Asked::File(op) => Msg::FileDone { op, result: Err(Refusal::Failed(error)) },
            Asked::Config(setting) => Msg::ConfigSet { setting, failure: Some(error) },
            Asked::Keys(word) => Msg::Rekey(rekey::Msg::Written { word, result: Err(error) }),
            Asked::Hint(generation) => Msg::Rekey(rekey::Msg::Answer { generation, text: None }),
            Asked::Base(ask) => Msg::Base(base_pick::Msg::Answer(ask.failed(error))),
            // WORK-17: the delta says why it has no base, and shows no new file.
            Asked::Head(rel, ticket) => {
                let said = BaseSaid { base: None, missing: None, unread: Some(error) };
                let read = Box::new(AtBase { text: None, said });
                Msg::docs(work::News::Read { rel, ticket, read })
            }
            Asked::Api(question) => Msg::agent(link::News::Answer { question, result: Err(error) }),
            Asked::Lost(ticket) => Msg::docs(conflicts::News::Explained { ticket, answer: Err(error) }),
            Asked::Chip(session, ticket, label) => Msg::agent(News::ChipOpened { session, ticket, label, opened: disk::Opened::Failed(error) }),
            // The structure file with a reason why it does not read (FAIL-1).
            Asked::Structure => Msg::docs(core_tree::News::Structure(Box::new(StructureNow { structure: Some(Err(error)), ..Default::default() }))),
            other => return (other.empty(error), false),
        };
        (Some(answer), true)
    }

    /// The answer of a command that found nothing, which is what a failed read gives too.
    fn empty(self, error: String) -> Option<Msg> {
        use crate::core::shared::tree::Scanned;
        Some(match self {
            Asked::Read(why) => Msg::WasRead { why, text: None },
            Asked::Open(ticket, path) => Msg::docs(library::News::Opened { ticket, path, read: None, kept: None, refused: None }),
            Asked::Preview(ticket) => Msg::docs(find::News::Preview { ticket, note: None, kept: None }),
            Asked::Clipboard(into) => Msg::Clipboard { into, image: None, text: None, files: None },
            // A state that does not read is the state of a first start, as `State::load` gives it.
            Asked::State => Msg::StateLoaded(app::Saved { state: Box::new(state::State::unread()), logs: Box::default() }),
            Asked::Hashes(ticket) => Msg::docs(library::News::Marked { ticket, marks: Default::default() }),
            Asked::Files(session) => Msg::agent(News::FilesListed { session, files: Vec::new() }),
            Asked::Folders(parent) => Msg::docs(library::News::Folders { parent, names: Vec::new() }),
            Asked::Recap(auto) => Msg::agent(jobs::Msg::Read(recaps::News::Input { auto, input: None })),
            Asked::Apis => Msg::agent(link::News::ApiFound { names: None, hints: None }),
            Asked::ApiCheck => Msg::agent(link::News::ApiChecked(None)),
            Asked::Dropped(text) => Msg::agent(News::Dropped { text, files: None }),
            Asked::Titles => Msg::docs(find::News::Titles(Vec::new())),
            // The pane keeps the diff that it shows and asks again for the next input.
            Asked::Diff(key) => Msg::docs(work::News::DiffFailed(key)),
            // The action that waits for the question waits no more; the failure shows beside it.
            Asked::Forks(ticket) => super::perform_forks::told_msg(side_chats::Told::Failed { ticket }),
            // An edit that cannot be told may go anywhere: the user answers it (FORK-10, ASK-2).
            Asked::ForkEdit(edit) => super::perform_forks::told_msg(side_chats::Told::Edit { edit, outside: true }),
            // The tree waits for the answer of its scan: no rows, and the failure where the
            // changes of a worktree show theirs.
            Asked::Scan(scan) => Msg::docs(core_tree::News::Scanned(Box::new(Scanned { scan, files: Vec::new(), dirs: Vec::new(), notes_files: Vec::new(), named_files: Vec::new(), changes: Some(Err(error)), made: Default::default(), against: None }))),
            _ => return None,
        })
    }
}

/// The failure of the command `command` that panicked with `panic`, for the status bar (FAIL-1):
/// the journal worker of the board tells it once for a batch that panics.
pub(super) fn failure(command: &Cmd, panic: &(dyn Any + Send)) -> Msg {
    Msg::Status(status::Msg::CommandFailed { command: name_of(command), error: reason(panic) })
}

/// The name of the kind of `command`, with none of its data: a command can hold a whole text.
/// A command of the agent group is named by the command of its child (`Board`), which tells the
/// user more than the wrapper.
fn name_of(command: &Cmd) -> String {
    let mut name = Word(String::new());
    let _ = match command {
        // A safe command is named by its own kind: `Cancel`, `NoteFollowed`, `Record`,
        // `Attention` and `Fonts`.
        Cmd::Safe(inner) => write!(name, "{inner:?}"),
        // The commands of the chat inputs keep the names that they had before the agent group:
        // `ListFiles`, `OpenChip` and `DroppedFiles`.
        Cmd::Agent(agent::Cmd::ChatInput(inner)) => write!(name, "{inner:?}"),
        // The commands of the link keep the names that they had before the agent group:
        // `StartAgent`, `Agent`, `FindApi`, `CheckApi` and `AskApi`.
        Cmd::Agent(agent::Cmd::Link(inner)) => write!(name, "{inner:?}"),
        // The read of the input of a recap keeps the name of the command that it was before the
        // agent group.
        Cmd::Agent(agent::Cmd::Jobs(jobs::Cmd::Recaps(recaps::Cmd::Input { .. }))) => name.write_str("RecapInput"),
        Cmd::Agent(inner) => write!(name, "{inner:?}"),
        // The question to the light model about the lost changes of a backup keeps the name of
        // the command that it was before the backups asked it.
        Cmd::Docs(docs::Cmd::Conflicts(conflicts::Cmd::Explain { .. })) => write!(name, "AskApi"),
        // The command of a backup keeps the name `Reconcile`, for a status failure in case its
        // answer ever stops holding the failure; today the answer carries it.
        Cmd::Docs(docs::Cmd::Conflicts(_)) => write!(name, "Reconcile"),
        // The question of the tabs keeps the name of the command that it was before the docs group.
        Cmd::Docs(docs::Cmd::Tabs { .. }) => write!(name, "TabsWhose"),
        // The write of a document keeps the name of the command that it was before the docs group.
        Cmd::Docs(docs::Cmd::Writes(_)) => write!(name, "WriteNote"),
        // The commands of the work keep the names that they had before the docs group: `Diff`,
        // `DeltaText`, and `Read` for the text of a base.
        Cmd::Docs(docs::Cmd::Work(inner)) => write!(name, "{inner:?}"),
        // The command of the editor keeps the name that it had before the docs group: `Spare`.
        Cmd::Docs(docs::Cmd::Editor(inner)) => write!(name, "{inner:?}"),
        // The commands of the file tree keep the names that they had before the docs group:
        // `ScanTree` and `LoadStructure`.
        Cmd::Docs(docs::Cmd::Tree(inner)) => write!(name, "{inner:?}"),
        // The commands of the library keep the names that they had before the docs group:
        // `LoadNotes`, `OpenDocument`, `ListFolders`, `LookAtDisk`, `HashFiles`, `HashNote` and
        // `WorktreeDiff`.
        Cmd::Docs(docs::Cmd::Library(inner)) => write!(name, "{inner:?}"),
        // The commands of the find panel keep the names that they had before the docs group:
        // `Find` for the worker, `FindMeta` for the titles and `FindPreview` for the preview.
        Cmd::Docs(docs::Cmd::Find(inner)) => name.write_str(match inner {
            find::Cmd::Worker(_) => "Find",
            find::Cmd::Titles { .. } => "FindMeta",
            find::Cmd::Preview { .. } => "FindPreview",
        }),
        command => write!(name, "{command:?}"),
    };
    name.0
}

/// Takes the first word of a text and stops the writer of the rest.
struct Word(String);

impl Write for Word {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let word: String = text.chars().take_while(|c| c.is_alphanumeric()).collect();
        self.0.push_str(&word);
        if word.len() == text.len() { Ok(()) } else { Err(fmt::Error) }
    }
}

/// The first word of the debug text of `value`: the name of its kind, with none of its data.
fn word(value: &impl fmt::Debug) -> String {
    let mut name = Word(String::new());
    let _ = write!(name, "{value:?}");
    name.0
}

/// What a panic said.
fn reason(panic: &(dyn Any + Send)) -> String {
    let said = panic.downcast_ref::<&str>().map(|s| (*s).to_string()).or_else(|| panic.downcast_ref::<String>().cloned());
    format!("a defect in zendo: {}", said.as_deref().unwrap_or("a panic with no message"))
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
