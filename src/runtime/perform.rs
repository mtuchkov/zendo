//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2). A call can block; the caller chooses its thread (ASYNC-3).
use std::path::{Path, PathBuf};

use crate::core::app::{Cmd, FileOp, KeysNow, Msg, Own, Setting};
use crate::setup::config::{self, UserConfig};
use crate::setup::state;

use super::perform_files as files;

/// What the runtime knows from the start of zendo, and no command has to repeat.
#[derive(Clone, Debug)]
pub struct Context {
    /// The root of the repository.
    pub root: PathBuf,
    /// The folder of the lock files of the writes and reads of documents (WRITE-17): of the root
    /// by default, of the user in the program (`atomic::user_locks`).
    pub locks: PathBuf,
    /// Opens a file in the program of the system (CLAUDE-52); a test puts its own here.
    pub opener: fn(&std::path::Path) -> std::io::Result<()>,
    /// The new notes that got a different file name than the core asked for, and the files that
    /// moved: the name of the core, and the name of the file. The commands that wait in the queue
    /// still have the name of the core (NOTE-35, FILES-13).
    pub(super) placed: std::sync::Arc<std::sync::Mutex<super::perform_files::Placed>>,
    /// The cache of the view for the highlight of code: the commands fill it, the draw reads it
    /// (DOC-3, TICKET-9).
    pub decor: std::sync::Arc<std::sync::Mutex<crate::text::decor::Decor>>,
    /// A file longer than this opens from its windows, not read whole (A6b draft); a test lowers it.
    pub large: u64,
}

impl Context {
    pub fn new(root: PathBuf) -> Self {
        Self { locks: root.join(".zendo").join("locks"), root, opener: crate::text::clipboard::open_outside, placed: Default::default(), decor: Default::default(), large: crate::text::windows::BUDGET }
    }

    /// The file that the path of a command names: the file that a new note got in place of the
    /// name that the core asked for, or where the moves that the core has not followed yet took
    /// the file (S76-31).
    pub(super) fn real(&self, path: PathBuf) -> PathBuf {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).real(path)
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new(PathBuf::new())
    }
}

/// Does one command: each group takes its commands and gives the others back.
pub fn perform(command: Cmd, context: &Context) -> Vec<Msg> {
    writes(command, context).or_else(|command| reads(*command, context)).or_else(|command| system(*command, context)).unwrap_or_default()
}

/// The commands that change a file: of zendo itself, a document, the config.
fn writes(command: Cmd, context: &Context) -> Result<Vec<Msg>, Box<Cmd>> {
    Ok(match command {
        Cmd::Write { file, text } => {
            let failure = write_own(&context.root, file, &text.made()).err().map(|error| error.to_string());
            vec![Msg::Wrote { file, failure }]
        }
        Cmd::WriteNote { path, body, base, new, .. } => files::write_note(context, path, body, base, new),
        Cmd::Reconcile(r) => super::perform_backup::reconcile(context, r),
        Cmd::NoteFollowed { asked } => {
            context.placed.lock().unwrap_or_else(|e| e.into_inner()).remove(&asked);
            Vec::new()
        }
        Cmd::File(op) => {
            let real = files::in_place(context, op.clone());
            if let Some(answers) = super::perform_backup::file_op_waits(context, &op, &real) {
                return Ok(answers);
            }
            let result = files::file_op(&context.locks, &real);
            // The commands that wait in the queue still name the file as it was: they go to the
            // file under its new name until the core follows it (FILES-13), from the name that
            // the file left (B4B-190).
            if let (FileOp::Move { old: asked, .. }, FileOp::Move { old, target, .. }, Ok(_)) = (&op, &real, &result) {
                context.placed.lock().unwrap_or_else(|e| e.into_inner()).moved(asked.clone(), old.clone(), target.clone());
            }
            vec![Msg::FileDone { op, result }]
        }
        Cmd::SetConfig { config, layers, setting } => {
            let file = config::layers::file_for_in(&context.locks, &config, &layers, setting.key());
            let written = match &setting { Setting::Declined(exts) => Setting::Declined(config::layers::declined_over_run(&context.locks, &config, &layers, exts)), other => other.clone() };
            let failure = UserConfig::update(&context.locks, &file, |user| written.apply(user)).err();
            vec![Msg::ConfigSet { setting, failure }]
        }
        Cmd::WriteKeys { config, layers, target, keys, word } => {
            let (over, file) = (config::layers::keys_override(&context.locks, &config, &layers, (target.pane.name(), target.action)), layers.profile.as_deref().map(|n| config::layers::profile_file(&config, n)));
            let result = config::write_keys(&context.locks, &config, (over.as_deref(), file.as_deref()), target.pane, target.action, &keys).map(|path| Box::new(keys_now(&context.locks, &config, &layers, path)));
            vec![Msg::KeysWritten { word, result }]
        }
        other => return Err(Box::new(other)),
    })
}

/// The commands that read the disk or git.
fn reads(command: Cmd, context: &Context) -> Result<Vec<Msg>, Box<Cmd>> {
    use crate::docs::disk;
    Ok(match command {
        Cmd::LoadState { root } => {
            let (state, logs) = (crate::setup::state::State::load(&root), crate::setup::logs::Logs::load(&root));
            vec![Msg::StateLoaded(crate::core::app::Saved { state: Box::new(state), logs: Box::new(logs) })]
        }
        Cmd::LoadNotes { ticket, dir, extra, open } => match files::load_notes(&context.locks, &dir, (&extra, open.as_deref()), context.large) {
            Ok((notes, gone, busy)) => vec![Msg::NotesLoaded { ticket, notes, gone, busy }],
            Err(error) => vec![Msg::NotesFailed { ticket, error }],
        },
        Cmd::Read { why, source } => vec![files::was_read(context, why, source)],
        Cmd::OpenDocument { ticket, path, text, wrap, visible } => vec![files::open_document(context, ticket, path, text, (wrap, visible))],
        Cmd::FindMeta { paths } => vec![Msg::FindMeta(paths.into_iter().map(|path| file_meta(&context.locks, path)).collect())],
        Cmd::FindPreview { ticket, path, line, width, height } => vec![files::find_preview(context, ticket, &path, line, (width, height))],
        Cmd::Highlight(highlight) => files::highlight(context, *highlight),
        Cmd::Diff(ask) => files::diff(context, *ask),
        Cmd::DeltaText(ask) => vec![Msg::DeltaTold { diff: crate::docs::delta::unified(&ask.old, &ask.new, &ask.rel), label: ask.label }],
        Cmd::LoadTips { config, layers } => vec![Msg::TipsLoaded(config::layers::load_in(&context.locks, &config, &layers).cfg.tips != Some(false))],
        Cmd::WorktreeDiff { root, wt, base, name } => {
            let diff = crate::docs::tree::worktree::diff(&root.join(&wt), DIFF_MAX, base.as_deref());
            vec![Msg::WorktreeDiff { wt, diff, name, base }]
        }
        Cmd::ListFiles { root, session } => vec![Msg::FilesListed { session, files: disk::repo_files(&root) }],
        Cmd::FindUncovered { root, declined, key, config, layers } => vec![Msg::Syntax(crate::core::syntax_ask::SyntaxMsg::Found { exts: super::uncovered::uncovered(&root, &declined), file: config::layers::file_for_in(&context.locks, &config, &layers, key) })],
        Cmd::LoadSyntaxes { dir } => super::syntax_watch::load(&dir),
        Cmd::Forks(ask) => super::perform_forks::perform(ask, &context.root),
        Cmd::Base(ask) => vec![Msg::Base(crate::docs::tree::base::perform(ask))],
        Cmd::Codex(ask) => super::perform_forks::codex(ask, &context.locks),
        Cmd::ListFolders { root, parent } => vec![Msg::FoldersListed { names: disk::folders_in(&root, &parent), parent }],
        Cmd::FindLink { ticket, or, ask } => vec![Msg::LinkFound { ticket, or, opening: files::find_link(&ask) }],
        Cmd::OpenOutside(target) => {
            let failure = (context.opener)(Path::new(&target)).err().map(|error| error.to_string());
            vec![Msg::OpenedOutside { target, failure }]
        }
        Cmd::OpenChip { session, ticket, label, path, image } => {
            let opened = disk::open_chip(&path, image, context.opener);
            vec![Msg::ChipOpened { session, ticket, label, opened }]
        }
        Cmd::RecapInput { root, candidates, auto } => {
            let input = disk::recap_input(&root, &context.locks, &candidates, auto, crate::setup::state::hash);
            vec![Msg::RecapInput { auto, input: input.map(Box::new) }]
        }
        // The program gives a look and a scan to their sources (`Executor::run`); the driver of the
        // tests, which has no source thread, does them here.
        Cmd::LookAtDisk(look) => vec![Msg::DiskSeen(Box::new(disk::look(&look)))],
        Cmd::LoadStructure { root } => vec![Msg::StructureLoaded(Box::new(disk::load_structure(&root)))],
        Cmd::HashFiles { ticket, root, known } => vec![Msg::FilesMarked { ticket, marks: disk::changed_files(&root, &context.locks, &known) }],
        Cmd::HashNote { body } => vec![Msg::NoteHashed { hash: crate::docs::notes::hash_text(&body), body }],
        Cmd::Spare { bytes } => vec![Msg::SpareMade(crate::text::shared::spare(bytes))],
        Cmd::ScanTree(scan) => vec![Msg::TreeScanned(Box::new(crate::docs::tree::perform(scan)))],
        Cmd::Large(command) => vec![Msg::Large(super::range_read::perform(command, &context.locks))],
        other => return Err(Box::new(other)),
    })
}

/// The commands for the system around zendo: the clipboard, the bell, the light model, the
/// signals. The commands of the services have no answer here: the services of the runtime take
/// them before.
fn system(command: Cmd, context: &Context) -> Result<Vec<Msg>, Box<Cmd>> {
    Ok(match command {
        Cmd::Find(_) | Cmd::StartAgent { .. } | Cmd::Agent(_) | Cmd::Term(_) | Cmd::Record(_) | Cmd::Music(_) | Cmd::Annotation { .. } => Vec::new(),
        // The loop wrote the sequence of the copy to the terminal; the tool of the system is left.
        Cmd::Copy(text) => {
            crate::text::select::copy_outside(&text);
            Vec::new()
        }
        Cmd::ReadClipboard { into } => {
            let image = (into == crate::core::app::PasteInto::Chat).then(crate::text::select::paste_image).flatten();
            let text = image.is_none().then(crate::text::select::paste).flatten();
            let files = text.as_deref().filter(|_| into == crate::core::app::PasteInto::Chat).and_then(crate::text::select::dropped_files);
            vec![Msg::Clipboard { into, image, text, files }]
        }
        Cmd::DroppedFiles { text } => vec![Msg::Dropped { files: crate::text::select::dropped_files(&text), text }],
        Cmd::StopGroup { pgid, force, label } => stop_group(&context.root, pgid, force, label),
        Cmd::Log(lines) => {
            lines.iter().for_each(|line| log_line(&context.root, line));
            Vec::new()
        }
        Cmd::Board(crate::core::board_link::Cmd { dir, at, asks, .. }) => vec![Msg::Board(Box::new(board(&dir, at, asks)))],
        Cmd::LookAtFonts { dirs, recipes, terminal } => vec![fonts_seen(&dirs, &recipes, &terminal)],
        Cmd::SetFont { recipes, terminal, family, name } => {
            let result = set_font(&context.locks, &recipes, &terminal, &family);
            vec![Msg::FontSet { family, name, result }]
        }
        Cmd::FindApi { kind, names, hints, env } => {
            use crate::agent::api::Api;
            let find = |model| Api::find(kind, model, &crate::agent::api::on_path).map(|api| Api { env: env.clone(), ..api });
            vec![Msg::ApiFound { names: find(names), hints: find(hints) }]
        }
        Cmd::CheckApi(api) => vec![Msg::ApiChecked(Some(api).filter(crate::agent::api::Api::usable))],
        Cmd::AskApi { api, question, prompt, image } => {
            let result = crate::agent::api::ask(&api, &question, &prompt, image.as_deref());
            vec![Msg::ApiAnswer { question, result }]
        }
        other => return Err(Box::new(other)),
    })
}

/// A file of zendo in `.zendo`: to a file beside it first, so that a stop leaves the old one whole.
fn write_own(root: &Path, file: Own, text: &str) -> std::io::Result<()> {
    let name = match file {
        Own::State => "db.json",
        Own::Logs => crate::setup::logs::FILE,
    };
    let dir = state::dir(root);
    std::fs::create_dir_all(&dir)?;
    state::ignore(&dir);
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, dir.join(name))
}

/// The keymap as the settings of the run give it after a write of keys (PROFILE-11, REPO-1).
/// The files are read under the locks of the runtime in `locks` (WRITE-17, A3R-72).
fn keys_now(locks: &Path, config: &Path, layers: &config::layers::Sources, path: PathBuf) -> KeysNow {
    let user = config::layers::load_in(locks, config, layers).cfg;
    let (keys, problems) = user.keymap_in(locks);
    KeysNow { path, keys, problems, file: user.keymap.clone() }
}

/// Do what the model asks of the journal of the message board, in its order, and read the
/// journal from the place `at` that the model read to (ADR 0021).
fn board(dir: &std::path::Path, at: (u64, u64), asks: Vec<crate::core::app::BoardAsk>) -> crate::core::app::BoardNews {
    use crate::core::app::BoardAsk;
    use crate::board::{How, Journal};
    let journal = Journal::at(dir);
    let mut won = Vec::new();
    for ask in asks {
        match ask {
            // The read at the end is the poll.
            BoardAsk::Poll => {}
            BoardAsk::Claim(claims) => {
                let mine = |(session, ids): (usize, Vec<String>)| (session, ids.into_iter().filter(|id| journal.claim(id, session, How::Delivered)).collect::<Vec<_>>());
                won.extend(claims.into_iter().map(mine).filter(|(_, ids)| !ids.is_empty()));
            }
            BoardAsk::Append(events) => drop(journal.append(&events)),
            BoardAsk::Land { session, ids } => journal.land(&ids, session),
            BoardAsk::Unbeat => journal.unbeat(std::process::id()),
        }
    }
    let (file, len) = journal.stamp();
    let reset = file != at.1 || len < at.0;
    let (lines, offset) = journal.read_from(if reset { 0 } else { at.0 });
    crate::core::app::BoardNews { file, offset, reset, lines, won, again: Vec::new() }
}

/// The fonts on the machine, and the recipe of the terminal (FONT-34).
fn fonts_seen(dirs: &[PathBuf], recipes: &std::path::Path, terminal: &str) -> Msg {
    use crate::setup::fonts::{self, recipe};
    let missing = fonts::missing(fonts::FONTS, dirs).iter().map(|font| font.name.to_string()).collect();
    let all = recipe::Recipes::load(recipes).unwrap_or_default();
    let own = all.get(terminal);
    Msg::FontsSeen { missing, works: own.is_some_and(|r| r.check(&recipe::on_path).is_ok()), current: own.and_then(|r| r.font.clone()) }
}

/// Set the font by the recipe of the terminal, and keep it in the file of the recipes; the
/// escape sequence that the terminal has to get, if the recipe has one (FONT-35).
fn set_font(locks: &Path, recipes: &Path, terminal: &str, family: &str) -> Result<Option<String>, String> {
    use crate::setup::fonts::recipe;
    let all = recipe::Recipes::load(recipes)?;
    let own = all.get(terminal).ok_or_else(|| format!("no font recipe for {terminal}"))?;
    let escape = own.set(locks, family, &recipe::System)?;
    recipe::remember(locks, recipes, terminal, family)?;
    Ok(escape)
}

/// Send the signal to the group `pgid` and write it into `.zendo/agent.log`. A group that
/// `procs::may_stop` refuses gets no signal (BG-3, BG-9).
fn stop_group(root: &std::path::Path, pgid: u32, force: bool, label: String) -> Vec<Msg> {
    let sent = crate::procs::stop(pgid, force);
    let (sig, what) = (if force { "KILL" } else { "TERM" }, if sent { "sent" } else { "refused" });
    log_line(root, &format!("zendo: {what} SIG{sig} to the group {pgid} ({label}), zendo {}", std::process::id()));
    if sent { Vec::new() } else { vec![Msg::StopRefused { pgid, label }] }
}

/// Add `line` to `.zendo/agent.log` of `root`: the log of the agent is a file of zendo itself.
fn log_line(root: &std::path::Path, line: &str) {
    use std::io::Write;
    let dir = crate::setup::state::dir(root);
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("agent.log")) {
        let _ = writeln!(file, "{line}");
    }
}

/// The most chars of the changes of a worktree that go into its recap.
const DIFF_MAX: usize = 60_000;

/// The title of a file for a row of the find panel, and whether the file is text.
fn file_meta(locks: &Path, path: PathBuf) -> (PathBuf, String, bool) {
    let md = path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md {
        true => (crate::docs::notes::load_in(locks, &path).map(|n| n.title).unwrap_or_default(), true),
        false => (path.file_name().unwrap_or_default().to_string_lossy().into_owned(), crate::docs::tree::is_text(&path)),
    };
    (path, title, text)
}

#[cfg(test)]
#[path = "perform_tests.rs"]
mod tests;
