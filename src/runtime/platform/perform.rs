//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2), or only its failure where a success tells the core nothing
//! (COMMAND-8). A call can block; the caller chooses its thread (ASYNC-3). The function of a
//! command answers with the message of its owner only, and `perform` wraps it once; a command of
//! the root answers with the data of the message of the root, which only `perform` builds (COMP-6,
//! ADR 0043).
use super::clipboard;
use crate::core::agent::{agent_log, background as core_background};
use crate::core::app::leaving_group;
use crate::core::app::{Cmd, FileOp, Msg, Own, PasteInto, Refusal, SafeCmd};
use crate::core::codenav;
use crate::core::machine::codex_trust as core_codex_trust;
use crate::core::screen::copies as core_copies;
use crate::core::screen::look;
use crate::core::screen::look::fonts as core_fonts;
use crate::core::shared::LogFailure;
use crate::core::{agent, app};
use crate::procs;
use crate::runtime::agent::perform_forks;
use crate::runtime::codenav::lsp_servers;
use crate::runtime::docs::perform_docs::{chat_input, docs_group, jobs};
use crate::runtime::docs::perform_view as view;
use crate::runtime::docs::{perform_backup, perform_files as files, perform_link, tree_git_base};
use crate::runtime::machine::perform_settings::{link, rekey, set_config, syntax, tips};
use crate::runtime::screen::perform_fonts;
use crate::setup::{logs, state};
use crate::text::decor::Decor;
use crate::text::windows;
use crate::text::zendo_dir;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::{fs, io, process};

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
    pub(in crate::runtime) placed: Arc<Mutex<super::placed::Placed>>,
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
        Self {
            locks: root.join(".zendo").join("locks"),
            root,
            opener: clipboard::open_outside,
            copy_tools: SYSTEM_TOOLS,
            placed: Default::default(),
            decor: Default::default(),
            large: windows::BUDGET,
            global_ignore: true,
        }
    }

    /// The file that the path of a command names: the file that a new note got in place of the
    /// name that the core asked for, or where the moves that the core has not followed yet took
    /// the file (S76-31).
    pub(in crate::runtime) fn real(&self, path: PathBuf) -> PathBuf {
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
        Cmd::Write { file, text } => vec![Msg::Wrote {
            file,
            failure: failure(write_own(&context.root, file, &text.made())),
        }],
        Cmd::Docs(command) => wrap(docs_group(command, context), Msg::docs),
        Cmd::Safe(command) => {
            safe(command, context);
            Vec::new()
        }
        Cmd::File(op) => vec![Msg::FileDone {
            result: file(context, &op),
            op,
        }],
        Cmd::SetConfig {
            config,
            layers,
            setting,
        } => vec![Msg::ConfigSet {
            failure: set_config(context, &config, &layers, &setting),
            setting,
        }],
        Cmd::Rekey { ask, layers } => vec![Msg::Rekey(rekey(
            ask,
            layers.is_some(),
            &layers.unwrap_or_default(),
            context,
        ))],
        // The commands that read the disk or git.
        Cmd::LoadState { root } => vec![Msg::StateLoaded(app::Saved {
            state: Box::new(state::load(&root)),
            logs: Box::new(logs::load(&root)),
        })],
        Cmd::Read { why, source } => vec![Msg::WasRead {
            why,
            text: files::read_text(context, source),
        }],
        Cmd::Highlight(highlight) => (0..view::highlight(context, *highlight))
            .map(|_| Msg::Highlighted)
            .collect(),
        Cmd::Tips { ask, layers } => vec![Msg::Tips(tips(ask, &layers, context))],
        Cmd::Syntax { ask, layers } => vec![Msg::Syntax(syntax(ask, &layers, context))],
        Cmd::Base(cmd) => vec![Msg::Base(tree_git_base::perform(cmd))],
        Cmd::Codex(ask) => wrap(
            perform_forks::codex(ask, &context.locks).map(core_codex_trust::Msg::Told),
            Msg::Codex,
        ),
        Cmd::LinkOpen(ask) => vec![Msg::LinkOpen(perform_link::link_open(ask, context))],
        // The commands for the system around zendo: the clipboard, the bell, the light model, the
        // signals. The commands of the services have no answer here: the services of the runtime
        // take them before.
        Cmd::Sound(_) | Cmd::Copies(_) => Vec::new(),
        // The loop takes it before `perform` and reads the last frame: here it is a defect, whose
        // panic ends zendo (FAIL-9).
        Cmd::Pointer(_) => {
            unreachable!("handled before perform: the loop writes it to the terminal")
        }
        Cmd::ReadClipboard { into } => {
            let (image, text, files) = read_clipboard(into);
            vec![Msg::Clipboard {
                into,
                image,
                text,
                files,
            }]
        }
        Cmd::Leaving(ask) => wrap(leaving_group(ask, &context.root), Msg::leaving),
        Cmd::Agent(ask) => wrap(agent_group(ask, context), Msg::agent),
        Cmd::Look(ask) => vec![Msg::look(fonts(ask, &context.locks))],
        Cmd::Code(ask) => match ask {
            codenav::Cmd::Lsp(command) => wrap(lsp_servers::perform(command), Msg::code),
        },
    }
}

/// The error of a write of a file of zendo, as the message of the root names it.
fn failure(result: io::Result<()>) -> Option<String> {
    result.err().map(|error| error.to_string())
}

/// The answers of the function of an owner, each wrapped once into the message of the root.
fn wrap<T>(answers: impl IntoIterator<Item = T>, into: fn(T) -> Msg) -> Vec<Msg> {
    answers.into_iter().map(into).collect()
}

/// A command of a child of the leaving group, for the one function of its owner, whose type holds
/// only the answers of that child (COMP-6, ADR 0043): the stop of a background group, or the lines
/// of the log of the start. Each answer is wrapped once, with `From`, into the message of the
/// group.
fn leaving_group(ask: leaving_group::Cmd, root: &Path) -> Vec<leaving_group::Msg> {
    match ask {
        leaving_group::Cmd::Stop(ask) => background(root, ask)
            .into_iter()
            .map(leaving_group::Msg::from)
            .collect(),
        leaving_group::Cmd::Log(ask) => logged(root, ask)
            .into_iter()
            .map(leaving_group::Msg::from)
            .collect(),
    }
}

/// A command of the look: the look at the fonts and the set of a font are both commands of the
/// font list, whose answer is the message of the font list (COMP-6).
fn fonts(ask: look::Cmd, locks: &Path) -> core_fonts::Msg {
    let (look::Cmd::Look(ask) | look::Cmd::Set(ask)) = ask;
    perform_fonts::fonts(ask, locks)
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
        SafeCmd::Sound(_) | SafeCmd::Look(_) => {
            unreachable!("handled before perform: the loop writes it to the terminal")
        }
        SafeCmd::Cancel(..) => unreachable!("handled before perform: the executor aborts the task"),
    }
}

/// A change of a file of the user: a move, a copy, a delete, after a backup that waits. The
/// answer is the result of the message of the root (`FileDone`).
fn file(context: &Context, op: &FileOp) -> Result<Option<String>, Refusal> {
    let real = files::in_place(context, op.clone());
    let result = perform_backup::file_op_waits(&real)
        .map_or_else(|| files::file_op(&context.locks, &real), Err);
    // The commands that wait in the queue still name the file as it was: they go to the
    // file under its new name until the core follows it (FILES-13), from the name that
    // the file left (B4B-190).
    if let (FileOp::Move { old: asked, .. }, FileOp::Move { old, target, .. }, Ok(_)) =
        (op, &real, &result)
    {
        context
            .placed
            .lock()
            .unwrap()
            .moved(asked.clone(), old.clone(), target.clone());
    }
    result
}

/// What a read of the clipboard gives the message of the root (`Clipboard`): the image, the text,
/// and the files that the text names.
type Pasted = (Option<PathBuf>, Option<String>, Option<Vec<PathBuf>>);

/// The clipboard of the system for a paste into `into`: an image for the chat first, else the
/// text, and the files that the text of a paste into the chat names.
fn read_clipboard(into: PasteInto) -> Pasted {
    let image = (into == PasteInto::Chat)
        .then(clipboard::paste_image)
        .flatten();
    let text = image.is_none().then(clipboard::paste).flatten();
    let files = text
        .as_deref()
        .filter(|_| into == PasteInto::Chat)
        .and_then(clipboard::dropped_files);
    (image, text, files)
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
        agent::Cmd::Forks(ask) => {
            vec![perform_forks::perform(ask, &context.root).into()]
        }
        agent::Cmd::ChatInput(ask) => vec![chat_input(ask, context).into()],
        agent::Cmd::Link(ask) => link(ask).map(agent::Msg::from).into_iter().collect(),
        agent::Cmd::Jobs(ask) => vec![jobs(ask, context).into()],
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

/// A command of the background processes. A stop sends the signal to the group `pgid` and writes
/// it into `.zendo/agent.log`; a group that `procs::may_stop` refuses gets no signal, and the
/// background processes hear it (BG-3, BG-9): the answer is their messages only (ADR 0043).
fn background(root: &Path, ask: core_background::Cmd) -> Vec<core_background::Msg> {
    let core_background::Cmd::Stop { pgid, force, label } = ask;
    let sent = procs::stop(pgid, force);
    let (sig, what) = (
        if force { "KILL" } else { "TERM" },
        if sent { "sent" } else { "refused" },
    );
    let logged = log_line(
        root,
        &format!(
            "zendo: {what} SIG{sig} to the group {pgid} ({label}), zendo {}",
            process::id()
        ),
    );
    let refused = (!sent).then_some(core_background::Msg::Refused { pgid, label });
    let failed = logged
        .err()
        .map(|error| core_background::Msg::LogFailed(log_failure(root, &error)));
    refused.into_iter().chain(failed).collect()
}

/// Add `line` to `.zendo/agent.log` of `root`: the log of the agent is a file of zendo itself.
/// The error goes to the owner of the command (COMMAND-8, #354).
fn log_line(root: &Path, line: &str) -> io::Result<()> {
    use std::io::Write;
    fs::create_dir_all(zendo_dir::dir(root))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(agent_log(root))?;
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
pub(in crate::runtime) const SYSTEM_TOOLS: &[clipboard::Tool] = &clipboard::COPY_TOOLS;

/// The copy of `text` with the first of the clipboard `tools` that takes it. A success gives no
/// answer; when no tool takes it, the failure of the copies names the tools: the copy went only
/// to the clipboard of the terminal (COMMAND-8, FAIL-6, ADR 0043).
pub(in crate::runtime) fn copied(
    text: &str,
    tools: &[(&str, &[&str])],
) -> Option<core_copies::Msg> {
    (!clipboard::copy_outside(text, tools)).then(|| core_copies::Msg::Failed {
        tools: tools.iter().map(|(tool, _)| tool.to_string()).collect(),
    })
}

/// The failure `error` of a line of the log of the agent of `root`, for its owner (COMMAND-8).
fn log_failure(root: &Path, error: &io::Error) -> LogFailure {
    LogFailure {
        file: agent_log(root),
        error: error.to_string(),
    }
}

#[cfg(test)]
#[path = "perform_tests.rs"]
mod tests;
