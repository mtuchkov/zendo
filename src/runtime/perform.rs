//! The commands of the core, done: each function here does the IO of one command and gives its
//! result as messages (COMMAND-2). A call can block; the caller chooses its thread (ASYNC-3).
use std::path::{Path, PathBuf};

use crate::app::{Cmd, FileOp, KeysNow, Msg, Own, Refusal};
use crate::docs::notes::{self, Note};
use crate::setup::config::{self, UserConfig};
use crate::setup::state;

/// What the runtime knows from the start of zendo, and no command has to repeat.
#[derive(Clone, Debug)]
pub struct Context {
    /// The root of the repository.
    pub root: PathBuf,
    /// Opens a file in the program of the system (CLAUDE-52); a test puts its own here.
    pub opener: fn(&std::path::Path) -> std::io::Result<()>,
}

impl Context {
    pub fn new(root: PathBuf) -> Self {
        Self { root, opener: crate::text::clipboard::open_outside }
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
        Cmd::WriteNote { path, body, base } => vec![write_note(path, body, base)],
        Cmd::File(op) => {
            let result = file_op(&op);
            vec![Msg::FileDone { op, result }]
        }
        Cmd::SetConfig { config, setting } => {
            let failure = UserConfig::update(&config, |user| setting.apply(user)).err();
            vec![Msg::ConfigSet { setting, failure }]
        }
        Cmd::WriteKeys { config, target, keys, word } => {
            let result = config::write_keys(&config, target.pane, target.action, &keys).map(|path| Box::new(keys_now(&config, path)));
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
            vec![Msg::StateLoaded(crate::app::Saved { state: Box::new(state), logs: Box::new(logs) })]
        }
        Cmd::LoadNotes { ticket, dir, extra } => {
            let (notes, gone) = load_notes(&dir, &extra);
            vec![Msg::NotesLoaded { ticket, notes, gone }]
        }
        Cmd::Read { why, source } => vec![Msg::WasRead { why, text: disk::read(&source) }],
        Cmd::FindMeta { paths } => vec![Msg::FindMeta(paths.into_iter().map(file_meta).collect())],
        Cmd::FindPreview { ticket, path } => vec![Msg::FindPreview { ticket, note: crate::docs::notes::load(&path).ok().map(Box::new) }],
        Cmd::LoadTips { config } => vec![Msg::TipsLoaded(UserConfig::load_from(&config).tips != Some(false))],
        Cmd::WorktreeDiff { root, wt } => {
            let diff = crate::docs::tree::worktree::diff(&root.join(&wt), DIFF_MAX);
            vec![Msg::WorktreeDiff { wt, diff }]
        }
        Cmd::ListFiles { root, session } => vec![Msg::FilesListed { session, files: disk::repo_files(&root) }],
        Cmd::ListFolders { root, parent } => {
            let names = disk::folders_in(&root, &parent);
            vec![Msg::FoldersListed { parent, names }]
        }
        Cmd::OpenChip { session, ticket, label, path, image } => {
            let opened = disk::open_chip(&path, image, context.opener);
            vec![Msg::ChipOpened { session, ticket, label, opened }]
        }
        Cmd::RecapInput { root, candidates, auto } => {
            let input = disk::recap_input(&root, &candidates, auto, crate::setup::state::hash);
            vec![Msg::RecapInput { auto, input: input.map(Box::new) }]
        }
        Cmd::LookAtDisk(look) => vec![Msg::DiskSeen(Box::new(disk::look(&look)))],
        Cmd::LoadStructure { root } => vec![Msg::StructureLoaded(Box::new(disk::load_structure(&root)))],
        Cmd::HashFiles { root, known } => vec![Msg::FilesMarked(disk::changed_files(&root, &known))],
        Cmd::ScanTree(scan) => vec![Msg::TreeScanned(Box::new(crate::docs::tree::perform(scan)))],
        other => return Err(Box::new(other)),
    })
}

/// The commands for the system around zendo: the clipboard, the bell, the light model, the
/// signals. The commands of the services have no answer here: the services of the runtime take
/// them before.
fn system(command: Cmd, context: &Context) -> Result<Vec<Msg>, Box<Cmd>> {
    Ok(match command {
        Cmd::Find(_) | Cmd::StartAgent { .. } | Cmd::Agent(_) | Cmd::Term(_) | Cmd::WatchProcs { .. } | Cmd::Record(_) | Cmd::Music(_) => Vec::new(),
        Cmd::Copy(text) => {
            crate::text::select::copy(&text);
            Vec::new()
        }
        Cmd::Ring => {
            crate::tui::ring();
            Vec::new()
        }
        Cmd::ReadClipboard { into } => {
            let image = (into == crate::app::PasteInto::Chat).then(crate::text::select::paste_image).flatten();
            let text = image.is_none().then(crate::text::select::paste).flatten();
            vec![Msg::Clipboard { into, image, text }]
        }
        Cmd::StopGroup { pgid, force, label } => stop_group(&context.root, pgid, force, label),
        Cmd::Log(lines) => {
            lines.iter().for_each(|line| log_line(&context.root, line));
            Vec::new()
        }
        Cmd::Board { dir, repo, at, asks } => vec![Msg::Board(Box::new(board(&dir, &repo, at, asks)))],
        Cmd::LookAtFonts { dirs, recipes, terminal } => vec![fonts_seen(&dirs, &recipes, &terminal)],
        Cmd::SetFont { recipes, terminal, family, name } => {
            let result = set_font(&recipes, &terminal, &family);
            vec![Msg::FontSet { family, name, result }]
        }
        // The loop writes an escape sequence itself, between two frames.
        Cmd::Escape(_) => Vec::new(),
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

/// The keymap as the config gives it after a write of keys.
fn keys_now(config: &Path, path: PathBuf) -> KeysNow {
    let user = UserConfig::load_from(config);
    let (keys, problems) = user.keymap();
    KeysNow { path, keys, problems, file: user.keymap.clone() }
}

/// WRITE-15: the file is read directly before the write. If it holds what the core knows, or
/// there is no file, `body` is written; else nothing is written, and the core gets the file.
fn write_note(path: PathBuf, body: String, base: Option<String>) -> Msg {
    let trim = |text: &str| text.trim_end_matches('\n').to_string();
    let disk = std::fs::read_to_string(&path).ok().map(|text| trim(&text));
    let known = base.or_else(|| disk.clone().filter(|disk| *disk == trim(&body)));
    if let Some(disk) = disk.filter(|disk| Some(disk) != known.as_ref()) {
        return Msg::NoteOutside { path, disk };
    }
    let result = notes::save(&path, &body).map(|()| trim(&body)).map_err(|error| error.to_string());
    Msg::NoteWritten { path, result }
}

fn file_op(op: &FileOp) -> Result<Option<String>, Refusal> {
    let failed = |error: std::io::Error| Refusal::Failed(error.to_string());
    let folder_of = |path: &Path| path.parent().map_or(Ok(()), std::fs::create_dir_all);
    match op {
        FileOp::Delete { path } => std::fs::remove_file(path).map(|()| None).map_err(failed),
        FileOp::Move { target, .. } | FileOp::Make { path: target, .. } if target.exists() => Err(Refusal::Exists),
        FileOp::Move { old, target, .. } => folder_of(target).and_then(|()| std::fs::rename(old, target)).map(|()| None).map_err(failed),
        FileOp::Make { path, title, template } => {
            let template = template.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
            let body = title.as_ref().map(|title| crate::app::new_text(title, template.as_deref())).unwrap_or_default();
            folder_of(path).and_then(|()| crate::atomic::write(path, &body)).map(|()| Some(body)).map_err(failed)
        }
        FileOp::MakeFolder { path } => std::fs::create_dir_all(path).map(|()| None).map_err(failed),
    }
}

/// The notes of `dir` and the files `extra` that can be read, the newest first, and the files of
/// `extra` that are there no more.
fn load_notes(dir: &Path, extra: &[PathBuf]) -> (Vec<Note>, Vec<PathBuf>) {
    let store = notes::Store::new(PathBuf::new(), dir.to_path_buf());
    let mut all = store.load_all().unwrap_or_default();
    let more: Vec<Note> = extra.iter().filter(|path| !all.iter().any(|note| &note.path == *path)).filter_map(|path| notes::load(path).ok()).collect();
    all.extend(more);
    all.sort_by_key(|note| std::cmp::Reverse(note.modified));
    (all, extra.iter().filter(|path| !path.exists()).cloned().collect())
}

/// Do what the model asks of the journal of the message board, in its order, and read the
/// journal from the place `at` that the model read to (ADR 0021).
fn board(dir: &std::path::Path, repo: &str, at: (u64, u64), asks: Vec<crate::app::BoardAsk>) -> crate::app::BoardNews {
    use crate::app::BoardAsk;
    use crate::board::{Beat, How, Journal, now_ms, proc_alive};
    let journal = Journal::at(dir);
    let (mut alive, mut won) = (None, Vec::new());
    for ask in asks {
        match ask {
            BoardAsk::Poll { posts } => alive = Some(posts.into_iter().filter(|(_, pid, start)| proc_alive(*pid, *start)).map(|(id, ..)| id).collect()),
            BoardAsk::Claim(claims) => {
                let mine = |(session, ids): (usize, Vec<String>)| (session, ids.into_iter().filter(|id| journal.claim(id, session, How::Delivered)).collect::<Vec<_>>());
                won.extend(claims.into_iter().map(mine).filter(|(_, ids)| !ids.is_empty()));
            }
            BoardAsk::Append(events) => drop(journal.append(&events)),
            BoardAsk::Land { session, ids } => journal.land(&ids, session),
            BoardAsk::Beat(sessions) => drop(journal.beat(&Beat { pid: std::process::id(), repo: repo.to_string(), at: now_ms(), sessions })),
            BoardAsk::Unbeat => journal.unbeat(std::process::id()),
        }
    }
    let (file, len) = journal.stamp();
    let reset = file != at.1 || len < at.0;
    let (lines, offset) = journal.read_from(if reset { 0 } else { at.0 });
    crate::app::BoardNews { file, offset, reset, lines, now: now_ms(), beat: journal.last_beat(repo), alive, won }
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
fn file_meta(path: PathBuf) -> (PathBuf, String, bool) {
    let md = path.extension().is_some_and(|e| e == "md");
    let (title, text) = match md {
        true => (crate::docs::notes::load(&path).map(|n| n.title).unwrap_or_default(), true),
        false => (path.file_name().unwrap_or_default().to_string_lossy().into_owned(), crate::docs::tree::is_text(&path)),
    };
    (path, title, text)
}

#[cfg(test)]
#[path = "perform_tests.rs"]
mod tests;
