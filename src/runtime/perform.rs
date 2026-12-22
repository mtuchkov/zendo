//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2), or only its failure where a success tells the core nothing
//! (COMMAND-8). A call can block; the caller chooses its thread (ASYNC-3). The function of a
//! command answers with the message of its owner only, and `perform` wraps it once; a command of
//! the root answers with the data of the message of the root, which only `perform` builds (COMP-6,
//! ADR 0043).
use crate::text::note_hash;
use std::path::{Path, PathBuf};
use crate::core::app::{Cmd, FileOp, Msg, Own, PasteInto, Refusal, SafeCmd, Setting};
use crate::core::{codenav, leaving, look};
use crate::setup::config::{self, UserConfig};
use crate::setup::{logs, state};
use super::perform_files as files;
use crate::procs;
use crate::agent::api;
use crate::core::shared::agent::api::Api;
use crate::core::{agent, agent_log, app, background as core_background, chat_input as core_chat_input, codex_trust as core_codex_trust, conflicts, copies as core_copies, docs, editor as core_editor, find as core_find, jobs as core_jobs, library as core_library, link as core_link, rekey as core_rekey, syntax_ask, tabs, tips as core_tips, tree as core_tree};
use crate::core::rekey::KeysNow;
use crate::core::shared::LogFailure;
use crate::docs::tree as docs_tree;
use crate::docs::{disk as docs_disk, notes};
use crate::text::{clipboard, select, shared, windows};
use crate::text::decor::Decor;
use std::{fs, io, process};
use std::fs::OpenOptions;
use std::sync::{Arc, Mutex};
use crate::text::zendo_dir;
use crate::text::fnv;

/// What the runtime knows from the start of zendo, and no command has to repeat.
#[derive(Clone, Debug)]
pub struct Context {
    /// The root of the repository.
    pub root: PathBuf,
    /// The folder of the lock files of the writes and reads of documents (WRITE-17): of the root
    /// by default, of the user in the program (`atomic::user_locks`).
    pub locks: PathBuf,
    /// Opens a file in the program of the system (CLAUDE-52); a test puts its own here.
    pub opener: fn(&Path) -> io::Result<()>,
    /// The tools of the clipboard of the system that a copy tries (PANES-13, COMMAND-8); a test
    /// puts its own here.
    pub copy_tools: &'static [clipboard::Tool],
    /// The new notes that got a different file name than the core asked for, and the files that
    /// moved: the name of the core, and the name of the file. The commands that wait in the queue
    /// still have the name of the core (NOTE-35, FILES-13).
    pub(super) placed: Arc<Mutex<super::perform_files::Placed>>,
    /// The cache of the view for the highlight of code: the commands fill it, the draw reads it
    /// (DOC-3, TICKET-9).
    pub decor: Arc<Mutex<Decor>>,
    /// A file longer than this opens from its windows, not read whole (A6b draft); a test lowers it.
    pub large: u64,
    /// The global gitignore of the user counts for the tab colors (TABS-22); a test driver: off.
    pub global_ignore: bool,
}

impl Context {
    pub fn new(root: PathBuf) -> Self {
        Self { locks: root.join(".zendo").join("locks"), root, opener: clipboard::open_outside, copy_tools: SYSTEM_TOOLS, placed: Default::default(), decor: Default::default(), large: windows::BUDGET, global_ignore: true }
    }

    /// The file that the path of a command names: the file that a new note got in place of the
    /// name that the core asked for, or where the moves that the core has not followed yet took
    /// the file (S76-31).
    pub(super) fn real(&self, path: PathBuf) -> PathBuf {
        self.placed.lock().unwrap().real(path)
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new(PathBuf::new())
    }
}

/// Does one command: one arm for each command, to the function of its owner; the compiler
/// refuses a command without an arm.
pub fn perform(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        // The commands that change a file: of zendo itself, a document, the config.
        Cmd::Write { file, text } => vec![Msg::Wrote { file, failure: write_own(&context.root, file, &text.made()).err().map(|error| error.to_string()) }],
        Cmd::Docs(command) => docs_group(command, context).into_iter().map(Msg::docs).collect(),
        Cmd::Safe(command) => {
            safe(command, context);
            Vec::new()
        }
        Cmd::File(op) => vec![Msg::FileDone { result: file(context, &op), op }],
        Cmd::SetConfig { config, layers, setting } => vec![Msg::ConfigSet { failure: set_config(context, &config, &layers, &setting), setting }],
        Cmd::Rekey { ask, layers } => vec![Msg::Rekey(rekey(ask, layers.is_some(), &layers.unwrap_or_default(), context))],
        // The commands that read the disk or git.
        Cmd::LoadState { root } => vec![Msg::StateLoaded(app::Saved { state: Box::new(state::load(&root)), logs: Box::new(logs::load(&root)) })],
        Cmd::Read { why, source } => vec![Msg::WasRead { why, text: files::read_text(context, source) }],
        Cmd::Highlight(highlight) => (0..files::highlight(context, *highlight)).map(|_| Msg::Highlighted).collect(),
        Cmd::Tips { ask, layers } => vec![Msg::Tips(tips(ask, &layers, context))],
        Cmd::Syntax { ask, layers } => vec![Msg::Syntax(syntax(ask, &layers, context))],
        Cmd::Base(cmd) => vec![Msg::Base(super::tree_git_base::perform(cmd))],
        Cmd::Codex(ask) => super::perform_forks::codex(ask, &context.locks).map(core_codex_trust::Msg::Told).map(Msg::Codex).into_iter().collect(),
        Cmd::LinkOpen(ask) => vec![Msg::LinkOpen(super::perform_link::link_open(ask, context))],
        // The commands for the system around zendo: the clipboard, the bell, the light model, the
        // signals. The commands of the services have no answer here: the services of the runtime
        // take them before.
        Cmd::Sound(_) | Cmd::Copies(_) => Vec::new(),
        // The loop takes it before `perform` and reads the last frame: here it is a defect, whose
        // panic ends zendo (FAIL-9).
        Cmd::Pointer(_) => unreachable!("handled before perform: the loop writes it to the terminal"),
        Cmd::ReadClipboard { into } => {
            let (image, text, files) = read_clipboard(into);
            vec![Msg::Clipboard { into, image, text, files }]
        }
        Cmd::Leaving(ask) => match ask {
            leaving::Cmd::Stop(ask) => background(&context.root, ask).into_iter().map(Msg::leaving).collect(),
            leaving::Cmd::Log(ask) => logged(&context.root, ask).map(Msg::leaving).into_iter().collect(),
        },
        Cmd::Agent(ask) => agent_group(ask, context).into_iter().map(Msg::agent).collect(),
        Cmd::Look(ask) => {
            // The look at the fonts and the set of a font are both commands of the font list.
            let (look::Cmd::Look(ask) | look::Cmd::Set(ask)) = ask;
            vec![Msg::look(super::perform_fonts::fonts(ask, &context.locks))]
        }
        Cmd::Code(ask) => match ask {
            codenav::Cmd::Lsp(command) => super::lsp_servers::perform(command).map(Msg::code).into_iter().collect(),
        },
    }
}

/// A safe command that reaches `perform`: it gets no answer (COMMAND-9). A new note that the core
/// follows now under the name of its file: the name of the core leaves the names that the queue
/// still uses (NOTE-35). The services take an event of the telemetry before. The loop writes the
/// bell and an escape sequence to its terminal, and the executor aborts the task of a cancel
/// (TICKET-8), before `perform`: here each is a defect, and its panic ends zendo (FAIL-9).
fn safe(command: SafeCmd, context: &Context) {
    match command {
        SafeCmd::NoteFollowed { asked } => context.placed.lock().unwrap().remove(&asked),
        SafeCmd::Record(_) => {}
        SafeCmd::Sound(_) | SafeCmd::Look(_) => unreachable!("handled before perform: the loop writes it to the terminal"),
        SafeCmd::Cancel(..) => unreachable!("handled before perform: the executor aborts the task"),
    }
}

/// A change of a file of the user: a move, a copy, a delete, after a backup that waits. The
/// answer is the result of the message of the root (`FileDone`).
fn file(context: &Context, op: &FileOp) -> Result<Option<String>, Refusal> {
    let real = files::in_place(context, op.clone());
    let result = super::perform_backup::file_op_waits(&real).map_or_else(|| files::file_op(&context.locks, &real), Err);
    // The commands that wait in the queue still name the file as it was: they go to the
    // file under its new name until the core follows it (FILES-13), from the name that
    // the file left (B4B-190).
    if let (FileOp::Move { old: asked, .. }, FileOp::Move { old, target, .. }, Ok(_)) = (op, &real, &result) {
        context.placed.lock().unwrap().moved(asked.clone(), old.clone(), target.clone());
    }
    result
}

/// A setting that a button changed, into the file of the config over the `layers` of the run.
/// The answer is the failure of the message of the root (`ConfigSet`).
fn set_config(context: &Context, config: &Path, layers: &config::layers::Sources, setting: &Setting) -> Option<String> {
    let file = config::layers::file_for_in(&context.locks, config, layers, setting.key());
    let written = match setting { Setting::Declined(exts) => Setting::Declined(config::layers::declined_over_run(&context.locks, config, layers, exts)), other => other.clone() };
    UserConfig::update(&context.locks, &file, |user| config::apply_setting(&written, user)).err()
}

/// What a read of the clipboard gives the message of the root (`Clipboard`): the image, the text,
/// and the files that the text names.
type Pasted = (Option<PathBuf>, Option<String>, Option<Vec<PathBuf>>);

/// The clipboard of the system for a paste into `into`: an image for the chat first, else the
/// text, and the files that the text of a paste into the chat names.
fn read_clipboard(into: PasteInto) -> Pasted {
    let image = (into == PasteInto::Chat).then(select::paste_image).flatten();
    let text = image.is_none().then(select::paste).flatten();
    let files = text.as_deref().filter(|_| into == PasteInto::Chat).and_then(select::dropped_files);
    (image, text, files)
}

/// A command of a child of the docs group, for the one function of its owner, whose type holds
/// only the answers of that child (COMP-6, ADR 0043): a command of a backup that waits, the
/// question of the tabs of a session whose files they show, a write, a command of the work, of the
/// editor, of the find panel, of the file tree or of the library. Each answer is wrapped once,
/// with `From`, into the news of the group.
fn docs_group(command: docs::Cmd, context: &Context) -> Vec<docs::News> {
    match command {
        docs::Cmd::Conflicts(r) => vec![super::perform_backup::reconcile(context, r).into()],
        docs::Cmd::Tabs { session, ask: tabs::Cmd::Whose { ticket, files } } => vec![super::tab_whose::perform(session, ticket, files, context.global_ignore).into()],
        docs::Cmd::Writes(write) => files::write_note(context, write).into_iter().map(docs::News::from).collect(),
        docs::Cmd::Work(ask) => vec![files::work(context, ask).into()],
        docs::Cmd::Editor(ask) => vec![editor(ask).into()],
        docs::Cmd::Find(ask) => find(ask, context).map(docs::News::from).into_iter().collect(),
        docs::Cmd::Tree(ask) => vec![tree(ask).into()],
        docs::Cmd::Library(ask) => vec![library(ask, context).into()],
        docs::Cmd::Large(command) => vec![super::range_read::perform(command, &context.locks).into()],
    }
}

/// A command of the library of documents: a load, an open, the folders of a question, a look at the
/// disk, the hashes of files and of a note, the changes of a worktree. The program gives a look to
/// its source (`Executor::run`); the driver of the tests, which has no source thread, does it here.
fn library(ask: core_library::Cmd, context: &Context) -> core_library::News {
    use crate::core::library::{Cmd as Ask, News};
    use crate::docs::disk;
    match ask {
        Ask::LoadNotes { ticket, dir, extra, open } => match files::load_notes(&context.locks, &dir, (&extra, open.as_deref()), context.large) {
            Ok((notes, gone, busy)) => News::Loaded { ticket, notes, gone, busy },
            Err(error) => News::LoadFailed { ticket, error },
        },
        Ask::OpenDocument { ticket, path, text, wrap, visible } => files::open_document(context, ticket, path, text, (wrap, visible)),
        Ask::WorktreeDiff { root, wt, base, name } => {
            let diff = super::tree_git::diff(&root.join(&wt), DIFF_MAX, base.as_deref());
            News::WorktreeDiff { wt, diff, name, base }
        }
        Ask::ListFolders { root, parent } => News::Folders { names: disk::folders_in(&root, &parent), parent },
        Ask::LookAtDisk(look) => News::Seen(Box::new(super::disk_look::look(&look))),
        Ask::HashFiles { ticket, root, known } => News::Marked { ticket, marks: disk::changed_files(&root, &context.locks, &known) },
        Ask::HashNote { body } => News::Hashed { hash: note_hash::hash_text(&body), body },
    }
}

/// A command of the file tree: the read of `project-structure.toml`, or a scan. The program gives a
/// scan to the source of the tree (`Executor::run`); the driver of the tests, which has no source
/// thread, does it here.
fn tree(ask: core_tree::Cmd) -> core_tree::News {
    match ask {
        core_tree::Cmd::LoadStructure { root } => core_tree::News::Structure(Box::new(docs_disk::load_structure(&root))),
        core_tree::Cmd::ScanTree(scan) => core_tree::News::Scanned(Box::new(super::tree_git::perform(scan))),
    }
}

/// A command of the find panel: the titles of files and the file of its preview, in the news of the
/// find panel (COMP-6); the service of the worker took each command of the worker before
/// (`Services::take`, ADR 0017).
fn find(ask: core_find::Cmd, context: &Context) -> Option<core_find::News> {
    match ask {
        core_find::Cmd::Worker(_) => None,
        core_find::Cmd::Titles { paths } => Some(core_find::News::Titles(paths.into_iter().map(|path| file_meta(&context.locks, path)).collect())),
        core_find::Cmd::Preview { ticket, path, line, width, height } => Some(files::find_preview(context, ticket, &path, line, (width, height))),
    }
}

/// A command of the editor: the room for the text of a save, made off the loop, in the news of the
/// editor (BUDGET-1).
fn editor(ask: core_editor::Cmd) -> core_editor::News {
    let core_editor::Cmd::Spare { bytes } = ask;
    core_editor::News::Spare(shared::spare(bytes))
}

/// A command of a child of the agent group, for the one function of its owner, whose type holds
/// only the answers of that child (COMP-6, ADR 0043): a question about the forks, a command of the
/// chat inputs, of the link or of the jobs. Each answer is wrapped once, with `From`, into the
/// message of the group.
fn agent_group(ask: agent::Cmd, context: &Context) -> Vec<agent::Msg> {
    match ask {
        // The journal worker of the services takes each command of the board (ADR 0021).
        agent::Cmd::Board(_) => Vec::new(),
        // The services take each command of the terminals.
        agent::Cmd::Term(_) => Vec::new(),
        agent::Cmd::Forks(ask) => vec![super::perform_forks::perform(ask, &context.root).into()],
        agent::Cmd::ChatInput(ask) => vec![chat_input(ask, context).into()],
        agent::Cmd::Link(ask) => link(ask).map(agent::Msg::from).into_iter().collect(),
        agent::Cmd::Jobs(ask) => vec![jobs(ask, context).into()],
    }
}

/// A command of the jobs: the input of a recap, read from the root of the repository (WORK-12).
/// The answer is the news of the recaps in the message of the jobs (COMP-6).
fn jobs(ask: core_jobs::Cmd, context: &Context) -> core_jobs::Msg {
    use crate::core::recaps::{Cmd as Ask, News};
    let news = match ask {
        core_jobs::Cmd::Recaps(Ask::Input { candidates, auto }) => {
            let read = docs_disk::recap_input(&context.root, &context.locks, &candidates, auto, fnv::hash);
            let input = read.map(Box::new);
            News::Input { auto, input }
        }
    };
    core_jobs::Msg::Read(news)
}

/// A command of the link: the services took the start of the agent and the commands for it; the
/// light model answers in the news of the link (COMP-6): the light models on the machine with the
/// variables of the agents (NAMES-15, REKEY-6, ENV-1), the check of the `claude` login
/// (NAMES-21), and the answer to one question.
fn link(ask: core_link::Cmd) -> Option<core_link::News> {
    use crate::core::link::{Cmd as Ask, Find, News, Question};
    let news = match ask {
        Ask::StartAgent { .. } | Ask::Agent(_) => return None,
        Ask::FindApi(Find { kind, names, hints, env }) => {
            let find = |model| api::find(kind, model, &api::on_path).map(|api| Api { env: env.clone(), ..api });
            News::ApiFound { names: find(names), hints: find(hints) }
        }
        Ask::CheckApi(api) => News::ApiChecked(Some(api).filter(api::usable)),
        Ask::AskApi { api, question, prompt, image } => {
            let asked = match &question {
                Question::Name { n, id } => api::LightAsk::Name { n: *n, id: id.clone() },
                Question::Image(path) => api::LightAsk::Image(path.clone()),
                Question::Title { opened, old } => api::LightAsk::Title { opened: *opened, old: old.clone() },
            };
            News::Answer { result: api::ask(&api, &asked, &prompt, image.as_deref()), question }
        }
    };
    Some(news)
}

/// A command of the chat inputs: the files of the repository for the `@` suggestions, the file
/// of a chip for its window or the program of the system (CLAUDE-49, CLAUDE-52), and the files
/// that a paste names (CLAUDE-16). The answer is the news of the chat inputs (COMP-6).
fn chat_input(ask: core_chat_input::Cmd, context: &Context) -> core_chat_input::News {
    use crate::core::chat_input::{Cmd as Ask, News};
    use crate::docs::disk;
    match ask {
        Ask::ListFiles { session } => News::FilesListed { session, files: disk::repo_files(&context.root) },
        Ask::OpenChip { session, ticket, label, path, image } => News::ChipOpened { session, ticket, label, opened: disk::open_chip(&path, image, context.opener) },
        Ask::DroppedFiles { text } => News::Dropped { files: select::dropped_files(&text), text },
    }
}

/// A file of zendo in `.zendo`: to a file beside it first, so that a stop leaves the old one whole.
fn write_own(root: &Path, file: Own, text: &str) -> io::Result<()> {
    let name = match file {
        Own::State => "db.json",
        Own::Logs => logs::FILE,
    };
    let dir = zendo_dir::dir(root);
    fs::create_dir_all(&dir)?;
    state::ignore(&dir);
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, dir.join(name))
}

/// The keymap as the settings of the run give it after a write of keys (PROFILE-11, REPO-1).
/// The files are read under the locks of the runtime in `locks` (WRITE-17, A3R-72).
fn keys_now(locks: &Path, config: &Path, layers: &config::layers::Sources, path: PathBuf) -> KeysNow {
    let user = config::layers::load_in(locks, config, layers).cfg;
    let (keys, problems) = user.keymap_in(locks);
    KeysNow { path, keys, problems, file: user.keymap.clone() }
}

/// A command of the background processes. A stop sends the signal to the group `pgid` and writes
/// it into `.zendo/agent.log`; a group that `procs::may_stop` refuses gets no signal, and the
/// background processes hear it (BG-3, BG-9): the answer is their messages only (ADR 0043).
fn background(root: &Path, ask: core_background::Cmd) -> Vec<core_background::Msg> {
    let core_background::Cmd::Stop { pgid, force, label } = ask;
    let sent = procs::stop(pgid, force);
    let (sig, what) = (if force { "KILL" } else { "TERM" }, if sent { "sent" } else { "refused" });
    let logged = log_line(root, &format!("zendo: {what} SIG{sig} to the group {pgid} ({label}), zendo {}", process::id()));
    let refused = (!sent).then_some(core_background::Msg::Refused { pgid, label });
    let failed = logged.err().map(|error| core_background::Msg::LogFailed(log_failure(root, &error)));
    refused.into_iter().chain(failed).collect()
}

/// Add `line` to `.zendo/agent.log` of `root`: the log of the agent is a file of zendo itself.
/// The error goes to the owner of the command (COMMAND-8, #354).
fn log_line(root: &Path, line: &str) -> io::Result<()> {
    use std::io::Write;
    fs::create_dir_all(zendo_dir::dir(root))?;
    let mut file = OpenOptions::new().create(true).append(true).open(agent_log(root))?;
    writeln!(file, "{line}")
}

/// The log of the agent of the repository `root` (TRUST-10).
fn agent_log(root: &Path) -> PathBuf {
    zendo_dir::dir(root).join("agent.log")
}

/// The lines of the log of the start in the log of `root`: only a failure answers, in the message
/// of the log (COMMAND-8, ADR 0043).
fn logged(root: &Path, ask: agent_log::Cmd) -> Option<agent_log::Msg> {
    let agent_log::Cmd::Append(lines) = ask;
    let failed = lines.iter().try_for_each(|line| log_line(root, line)).err();
    failed.map(|error| agent_log::Msg::Failed(log_failure(root, &error)))
}

/// The tools of the clipboard of the system that a copy tries (PANES-13).
pub(super) const SYSTEM_TOOLS: &[clipboard::Tool] = &clipboard::COPY_TOOLS;

/// The copy of `text` with the first of the clipboard `tools` that takes it. A success gives no
/// answer; when no tool takes it, the failure of the copies names the tools: the copy went only
/// to the clipboard of the terminal (COMMAND-8, FAIL-6, ADR 0043).
pub(super) fn copied(text: &str, tools: &[(&str, &[&str])]) -> Option<core_copies::Msg> {
    (!clipboard::copy_outside(text, tools)).then(|| core_copies::Msg::Failed { tools: tools.iter().map(|(tool, _)| tool.to_string()).collect() })
}

/// The failure `error` of a line of the log of the agent of `root`, for its owner (COMMAND-8).
fn log_failure(root: &Path, error: &io::Error) -> LogFailure {
    LogFailure { file: agent_log(root), error: error.to_string() }
}

/// A command of the tips: whether the config file over its `layers` wants the tips (TIPS-7), in
/// the message of the tips (COMP-6).
fn tips(ask: core_tips::Cmd, layers: &config::layers::Sources, context: &Context) -> core_tips::Msg {
    let core_tips::Cmd::Load(config) = ask;
    let wanted = config::layers::load_in(&context.locks, &config, layers).cfg.tips != Some(false);
    core_tips::Msg::Loaded(wanted)
}

/// A command of the question about the syntaxes: the search for the extensions of the repository
/// that no syntax covers, with the file of the settings over the `layers` of the run that a decline
/// goes to (SYNTAX-1, REPO-3), or the load of the syntaxes of the plugin folder, built again
/// (SYNTAX-5). The answer is the message of the question (COMP-6).
fn syntax(ask: syntax_ask::Cmd, layers: &config::layers::Sources, context: &Context) -> syntax_ask::Msg {
    use crate::core::syntax_ask::{Cmd as Ask, Msg as Told};
    match ask {
        Ask::FindUncovered { root, declined, key, config } => Told::Found { exts: super::uncovered::uncovered(&root, &declined), file: config::layers::file_for_in(&context.locks, &config, layers, key) },
        Ask::Load { dir } => {
            super::syntax_load::load(&dir);
            Told::Loaded
        }
    }
}

/// A command of the change of a key: write the keys of one action over the `layers` of the run and read the keymap again (REKEY-2,
/// REKEY-16), a failed write changing no key (REKEY-27); or ask the light model for free keys, whose error gives none (REKEY-13).
/// The answer is the message of the change of a key, whatever panel it names (COMP-6).
fn rekey<A>(ask: core_rekey::Cmd, layered: bool, layers: &config::layers::Sources, context: &Context) -> core_rekey::Msg<A> {
    let (config, target, keys, word) = match ask {
        core_rekey::Cmd::Write { config, target, keys, word } => (config, target, keys, word),
        core_rekey::Cmd::Ask { api, generation, prompt } => return core_rekey::Msg::Answer { generation, text: api::ask(&api, &api::LightAsk::Keys(generation), &prompt, None).ok() },
    };
    // A write without the layers of the run (`layered`) would go into the wrong file (REPO-1): it fails, and changes no key.
    if !layered { return core_rekey::Msg::Written { word, result: Err("no layers of the run".into()) } }
    let (over, file) = (config::layers::keys_override(&context.locks, &config, layers, (target.pane.name(), target.action)), layers.profile.as_deref().map(|n| config::layers::profile_file(&config, n)));
    let result = config::write_keys(&context.locks, &config, (over.as_deref(), file.as_deref()), target.pane, target.action, &keys).map(|path| Box::new(keys_now(&context.locks, &config, layers, path)));
    core_rekey::Msg::Written { word, result }
}

/// The answer of the light model `api` to the question of a backup with `ticket` about its lost
/// changes, or its error: the news of the backups (WRITE-20, COMP-6).
pub(super) fn explained(api: &Api, ticket: u64, prompt: &str) -> conflicts::News {
    let answer = api::ask(api, &api::LightAsk::Lost(ticket), prompt, None);
    conflicts::News::Explained { ticket, answer }
}

/// The most chars of the changes of a worktree that go into its recap.
const DIFF_MAX: usize = 60_000;

/// The title of a file for a row of the find panel, and whether the file is text.
fn file_meta(locks: &Path, path: PathBuf) -> (PathBuf, String, bool) {
    let md = path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md {
        true => (notes::load_in(locks, &path).map(|n| n.title).unwrap_or_default(), true),
        false => (path.file_name().unwrap_or_default().to_string_lossy().into_owned(), docs_tree::is_text(&path)),
    };
    (path, title, text)
}

#[cfg(test)]
#[path = "perform_tests.rs"]
mod tests;
