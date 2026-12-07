//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2). A call can block; the caller chooses its thread (ASYNC-3).
use std::path::{Path, PathBuf};

use crate::core::app::{Cmd, FileOp, KeysNow, Msg, Own};
use crate::docs::notes::{self, Note};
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
    pub(super) placed: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<PathBuf, PathBuf>>>,
    /// The cache of the view for the highlight of code: the commands fill it, the draw reads it
    /// (DOC-3, TICKET-9).
    pub decor: std::sync::Arc<std::sync::Mutex<crate::text::decor::Decor>>,
}

impl Context {
    pub fn new(root: PathBuf) -> Self {
        Self { locks: root.join(".zendo").join("locks"), root, opener: crate::text::clipboard::open_outside, placed: Default::default(), decor: Default::default() }
    }

    /// The file that the path of a command names: the file that a new note got in place of the
    /// name that the core asked for.
    pub(super) fn real(&self, path: PathBuf) -> PathBuf {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(&path).cloned().unwrap_or(path)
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
            let failure = write_own(&context.root, file, &text).err().map(|error| error.to_string());
            vec![Msg::Wrote { file, failure }]
        }
        Cmd::WriteNote { path, body, base, new, .. } => files::write_note(context, path, body, base, new),
        Cmd::NoteFollowed { asked } => {
            context.placed.lock().unwrap_or_else(|e| e.into_inner()).remove(&asked);
            Vec::new()
        }
        Cmd::File(op) => {
            let result = files::file_op(&context.locks, &files::in_place(context, op.clone()));
            // The commands that wait in the queue still name the file as it was: they go to the
            // file under its new name until the core follows it (FILES-13).
            if let (FileOp::Move { old, target, .. }, Ok(_)) = (&op, &result) {
                context.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(old.clone(), target.clone());
            }
            vec![Msg::FileDone { op, result }]
        }
        Cmd::SetConfig { config, profile, setting } => {
            let file = config::layers::file_for(&config, profile.as_deref(), setting.key());
            let failure = UserConfig::update(&file, |user| setting.apply(user)).err();
            vec![Msg::ConfigSet { setting, failure }]
        }
        Cmd::WriteKeys { config, profile, target, keys, word } => {
            let file = profile.as_deref().map(|n| config::layers::profile_file(&config, n));
            let result = config::write_keys(&config, file.as_deref(), target.pane, target.action, &keys).map(|path| Box::new(keys_now(&config, profile.as_deref(), path)));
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
        Cmd::LoadNotes { ticket, dir, extra } => match load_notes(&context.locks, &dir, &extra) {
            Ok((notes, gone)) => vec![Msg::NotesLoaded { ticket, notes, gone }],
            Err(error) => vec![Msg::NotesFailed { ticket, error }],
        },
        Cmd::Read { why, source } => vec![Msg::WasRead { why, text: disk::read(&context.locks, &source) }],
        Cmd::OpenDocument { ticket, path, text, wrap, visible } => vec![files::open_document(context, ticket, path, text, (wrap, visible))],
        Cmd::FindMeta { paths } => vec![Msg::FindMeta(paths.into_iter().map(|path| file_meta(&context.locks, path)).collect())],
        Cmd::FindPreview { ticket, path, line, width, height } => vec![files::find_preview(context, ticket, &path, line, (width, height))],
        Cmd::Highlight(highlight) => files::highlight(context, *highlight),
        Cmd::Diff(ask) => files::diff(context, *ask),
        Cmd::DeltaText(ask) => vec![Msg::DeltaTold { diff: crate::docs::delta::unified(&ask.old, &ask.new, &ask.rel), label: ask.label }],
        Cmd::LoadTips { config, profile } => vec![Msg::TipsLoaded(config::layers::load(&config, profile.as_deref()).cfg.tips != Some(false))],
        Cmd::WorktreeDiff { root, wt } => {
            let diff = crate::docs::tree::worktree::diff(&root.join(&wt), DIFF_MAX);
            vec![Msg::WorktreeDiff { wt, diff }]
        }
        Cmd::ListFiles { root, session } => vec![Msg::FilesListed { session, files: disk::repo_files(&root) }],
        Cmd::ListFolders { root, parent } => {
            let names = disk::folders_in(&root, &parent);
            vec![Msg::FoldersListed { parent, names }]
        }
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
        Cmd::HashFiles { root, known } => vec![Msg::FilesMarked(disk::changed_files(&root, &context.locks, &known))],
        Cmd::ScanTree(scan) => vec![Msg::TreeScanned(Box::new(crate::docs::tree::perform(scan)))],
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
        Cmd::DroppedFiles { text } => {
            let files = crate::text::select::dropped_files(&text);
            vec![Msg::Dropped { text, files }]
        }
        Cmd::StopGroup { pgid, force, label } => stop_group(&context.root, pgid, force, label),
        Cmd::Log(lines) => {
            lines.iter().for_each(|line| log_line(&context.root, line));
            Vec::new()
        }
        Cmd::Board(crate::core::board_link::Cmd { dir, at, asks, .. }) => vec![Msg::Board(Box::new(board(&dir, at, asks)))],
        Cmd::LookAtFonts { dirs, recipes, terminal } => vec![fonts_seen(&dirs, &recipes, &terminal)],
        Cmd::SetFont { recipes, terminal, family, name } => {
            let result = set_font(&recipes, &terminal, &family);
            vec![Msg::FontSet { family, name, result }]
        }
        Cmd::FindApi { kind, names, hints, env } => {
            use crate::agent::api::Api;
            let find = |model| Api::find(kind, model, &crate::agent::api::on_path).map(|api| Api { env: env.clone(), ..api });
            vec![Msg::ApiFound { names: find(names), hints: find(hints) }]
        }
        Cmd::CheckApi(api) => vec![Msg::ApiChecked(Some(api).filter(crate::agent::api::Api::usable))],
        Cmd::AskApi { api, question, prompt, image } => {
            let result = crate::agent::api::ask(&api, &prompt, image.as_deref());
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

/// The keymap as the settings of the run give it after a write of keys (PROFILE-11).
fn keys_now(config: &Path, profile: Option<&str>, path: PathBuf) -> KeysNow {
    let user = config::layers::load(config, profile).cfg;
    let (keys, problems) = user.keymap();
    KeysNow { path, keys, problems, file: user.keymap.clone() }
}

/// The notes of `dir` and the files `extra` that can be read, the newest first, and the files of
/// `extra` that are there no more. A folder that cannot be read gives its reason, not an empty
/// list (FAIL-1).
fn load_notes(locks: &Path, dir: &Path, extra: &[PathBuf]) -> Result<(Vec<Note>, Vec<PathBuf>), String> {
    let store = notes::Store::new(PathBuf::new(), dir.to_path_buf());
    let mut all = store.load_all(locks).map_err(|error| format!("{error:#}"))?;
    let more: Vec<Note> = extra.iter().filter(|path| !all.iter().any(|note| &note.path == *path)).filter_map(|path| notes::load_in(locks, path).ok()).collect();
    all.extend(more);
    all.sort_by_key(|note| std::cmp::Reverse(note.modified));
    Ok((all, extra.iter().filter(|path| !path.exists()).cloned().collect()))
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
fn set_font(recipes: &std::path::Path, terminal: &str, family: &str) -> Result<Option<String>, String> {
    use crate::setup::fonts::recipe;
    let all = recipe::Recipes::load(recipes)?;
    let own = all.get(terminal).ok_or_else(|| format!("no font recipe for {terminal}"))?;
    let escape = own.set(family, &recipe::System)?;
    recipe::remember(recipes, terminal, family)?;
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
