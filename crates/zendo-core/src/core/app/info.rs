//! Small getters of the app state.
use super::{
    ALL_KEY, App, Cmd, Commands, DEFAULT_WORDS, Duration, Instant, NEW_KEY, Pass, Path, PathBuf,
    SESSIONS, SPLIT_PROMPT, Setting, THEMES, Theme, WAITS_FOR_NOTES, session_key,
};
use crate::core::app::handoff::handoff_command;
use crate::core::app::{chat, cmd, events, fit, side_info, version};
use crate::core::screen::side::SidePanels;
use crate::core::screen::status;
use crate::core::shared::base_window::BaseView;
use crate::core::shared::note::Facts;
use crate::core::shared::profile::{Names, Profile, kind_of};
use crate::core::shared::session;
use crate::core::{agent, docs, ui};
use crate::text::code;
use crate::text::code::CODE_WIDTH;
use std::path;

/// Fill the file tree. In a repo: the repo. Outside a repo (the home folder): only the notes.
pub(in crate::core) fn scan_tree(app: &mut App, cmds: &mut Commands) {
    // FILES-25: the notes of the notes repo live outside the repository. FILES-32: the worktree
    // views show the worktree of the active agent session. The docs group decides the scan in a
    // repository and outside one.
    let scan = docs::Wish::ScanTree {
        root: app.cfg.root.clone(),
        notes: repo_notes_outside(app),
        under: app.cfg.notes_dir.clone(),
        session: app.state.session,
    };
    super::tree::tree(app, cmds, docs::Msg::Wish(scan));
}

/// The notes folder in the notes repo, while the notes repo is on and the folder is outside the
/// repository (FILES-25, FIND-18).
pub fn repo_notes_outside(app: &App) -> Option<PathBuf> {
    app.cfg
        .notes_repo
        .as_ref()
        .map(|_| app.cfg.notes_dir.clone())
        .filter(|d| !d.starts_with(&app.cfg.root))
}

/// The agent profile, when zendo knows the agent.
pub fn profile(app: &App) -> Option<&'static Profile> {
    Profile::by_kind(kind_of(&app.cfg.agent))
}

/// "note" for a file of the notes folder, "document" for any other file.
pub fn file_word(app: &App) -> &'static str {
    match app.docs.library_view().current {
        Some(p) if !p.starts_with(app.docs.library_view().notes_dir) => "document",
        _ => "note",
    }
}

/// The agent as the user knows it: claude or codex; else the name the agent gave.
pub fn agent_short(app: &App) -> String {
    match profile(app) {
        Some(p) => p.name.to_lowercase(),
        None => app.agent.agent_name().unwrap_or_default(),
    }
}

/// The agent process does not answer: zendo asked for it, and it has not told its name
/// within its time limit. An adapter that `npx` downloads first has more time (ZENDO-2).
pub fn agent_late(app: &App) -> bool {
    let limit = Duration::from_secs(if app.cfg.agent.starts_with("npx") {
        180
    } else {
        60
    });
    let since = app.agent.agent_waits_since();
    since.is_some_and(|at| app.now.instant.saturating_duration_since(at) > limit)
}

/// The time at which the agent that has not answered counts as late, for the status bar.
pub(in crate::core) fn agent_late_at(app: &App) -> Option<Instant> {
    let limit = Duration::from_secs(if app.cfg.agent.starts_with("npx") {
        180
    } else {
        60
    });
    let since = app.agent.agent_waits_since();
    since
        .map(|at| at + limit + Duration::from_millis(1))
        .filter(|at| *at > app.now.instant)
}

/// The names of the agent and its command-line tool in the text of the UI, from the config
/// (CODEXCLI-4). Another agent: the name that it gave, and the program of the hand-off.
pub fn names(app: &App) -> Names {
    if let Some(p) = profile(app) {
        return p.names();
    }
    let agent = app
        .agent
        .agent_name()
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "the agent".to_string());
    let program = handoff_cli(app).map(|c| c.program);
    let cli = program
        .as_deref()
        .and_then(|p| path::Path::new(p).file_name())
        .map_or("the command line".into(), |n| {
            n.to_string_lossy().into_owned()
        });
    Names { agent, cli }
}

pub fn agent_label(app: &App) -> &'static str {
    profile(app).map_or("this agent", |p| p.name)
}

/// The command line for `ctrl-o`, when the agent has one with a resume: the one of the programs
/// of the run, else the one of the agent profile.
pub fn handoff_cli(app: &App) -> Option<session::Command> {
    app.cfg
        .programs
        .handoff
        .clone()
        .or_else(|| handoff_command(profile(app)?))
}

/// A feature that the agent cannot do: its keys stay, and say so.
pub fn agent_can(app: &App, action: &str) -> bool {
    action != "handoff" || handoff_cli(app).is_some()
}

/// The word limit of a file: from project-structure.toml, else 1,000.
pub fn word_limit_for(app: &App, path: &Path) -> usize {
    let rel = path.strip_prefix(&app.cfg.root).unwrap_or(path);
    app.docs.words_for(rel).unwrap_or(DEFAULT_WORDS)
}

/// `S`: ask Claude to split the open document, and keep the altitude.
pub(in crate::core) fn split_document(app: &mut App, cmds: &mut Commands) {
    let (words, limit, over) = words(app);
    if over.is_none() {
        flash(app, format!("{words} words: within the limit of {limit}"));
        return;
    }
    let Some(path) = app.docs.library_view().current.cloned() else {
        return;
    };
    let rel = rel(app, &path);
    let ctx = SPLIT_PROMPT
        .replace("{{FILE}}", &rel)
        .replace("{{WORDS}}", &words.to_string())
        .replace("{{LIMIT}}", &limit.to_string());
    chat::open_panel(app, cmds);
    if !app.agent.chat_shown() {
        return;
    }
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input_context(side_info::input_slot(app), ctx),
    );
    let scope = scope(app, Pass::Front);
    // The task is about the document: it goes, whatever the chat tool says (TOOLS-14); not while
    // the checkout of the session has no version of it (FILES-40).
    let (q, doc) = (
        format!("Split {rel}: {words} words, the limit is {limit}. Keep the altitude."),
        version::session_path(app, &path),
    );
    if app.docs.library_view().open_missing {
        chat::ask(app, cmds, q, scope)
    } else {
        chat::ask_about(app, cmds, q, scope, doc)
    }
}

/// The warning of a failure that holds now, the first by its weight: a text in no file, the parse
/// of `project-structure.toml`, the agent that does not answer. The view takes it from the model,
/// so it stays while its cause holds and goes with it (FAIL-4, WRITE-34).
pub fn warning(app: &App) -> Option<String> {
    let late =
        || agent_late(app).then(|| format!("{} does not answer · zendo doctor", agent_label(app)));
    app.docs
        .quit_warning()
        .or_else(|| app.docs.large_warning())
        .or_else(|| app.docs.structure_warning())
        .or_else(late)
}

/// What the notes sync wants the user to know, if anything.
pub fn sync_label(app: &App) -> Option<String> {
    app.docs.library_view().sync_label.map(str::to_string)
}

pub fn theme(app: &App) -> &Theme {
    &THEMES[app.look.view().theme]
}

/// The facts of the document on the screen.
pub fn note_facts(app: &App) -> Option<Facts<'_>> {
    app.docs.note_facts()
}

pub fn note_index(app: &App) -> Option<usize> {
    app.docs.note_index()
}

pub fn rel(app: &App, p: &Path) -> String {
    let root = app.docs.library_view().root;
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// The thread that the chat shows: the tab of a side chat or a fork, else the thread of the active
/// agent session, for every file.
pub fn key(app: &App) -> String {
    let s = app.state.session.min(SESSIONS - 1);
    app.agent.side_shown(s).unwrap_or_else(|| session_key(s))
}

/// What a question is about: the file on screen, a new note, or all notes. The float is
/// about its own note.
pub fn scope(app: &App, pass: Pass) -> String {
    if let Some(p) = app.agent.chat_pinned().filter(|_| !app.docs.float_in(pass)) {
        return p.to_string();
    }
    if app.docs.writes_in(pass) && app.docs.path_in(pass).is_none() {
        return NEW_KEY.into();
    }
    match active_doc(app, pass) {
        Some(p) => rel(app, p),
        None => ALL_KEY.into(),
    }
}

pub(in crate::core) fn flash(app: &mut App, s: impl Into<String>) {
    app.status
        .update(status::Msg::Say(s.into()), app.now.instant);
}

/// The message `s` goes from the status line, if it shows.
pub(in crate::core) fn unsay(app: &mut App, s: String) {
    app.status.update(status::Msg::Unsay(s), app.now.instant);
}

/// Why no agent starts in this run: the error of `env`, `agent` or `[profile_dirs]` (PROFILE-14).
pub(in crate::core) fn agents_off(app: &App) -> Option<String> {
    app.cfg.agent_env.agents_error().map(|(_, m)| m.clone())
}

/// Why the chat has no agent: an error of `env` or `agent`, in red (PROFILE-14), else `--offline`.
pub(in crate::core) fn say_offline(app: &mut App) {
    match agents_off(app) {
        Some(why) => flash_red(app, [why]),
        None => flash(
            app,
            format!(
                "offline: start zendo without --offline to use {}",
                names(app).agent
            ),
        ),
    }
}

/// PROFILE-14: without the variables of the profile, no Claude Code session starts; zendo says
/// why in red.
pub(in crate::core) fn cli_off(app: &mut App) -> bool {
    agents_off(app).map(|why| flash_red(app, [why])).is_some()
}

/// Show `messages` in red, one after another: errors that turned a feature off (PROFILE-19).
pub fn flash_red(app: &mut App, messages: impl IntoIterator<Item = String>) {
    let messages: Vec<String> = messages.into_iter().collect();
    app.red.extend(messages.iter().cloned());
    flash_each(app, messages);
}

/// Show `messages` one after another, each for the time of a flash, so that no message hides
/// another (ENV-7).
pub fn flash_each(app: &mut App, messages: impl IntoIterator<Item = String>) {
    app.status.update(
        status::Msg::SayEach(messages.into_iter().collect()),
        app.now.instant,
    );
}

/// The width of the text column: the one of this repository, else the one of the settings; the
/// one of the settings while the width keys write it into a file (PANES-72).
pub fn column_width(app: &App) -> u16 {
    app.state
        .column
        .filter(|_| !app.width_layered)
        .unwrap_or(app.width_default)
}

/// The repository has no project structure file, and zendo init can make one.
pub fn structure_missing(app: &App) -> bool {
    !app.docs.library_view().has_structure
        && app.docs.library_view().structure_error.is_none()
        && app.docs.library_view().in_repo
        && !app.docs.library_view().has_structure_file
}

/// The width of the code column: the one of this repository, else 120.
pub fn code_width(app: &App) -> u16 {
    app.state.code_column.unwrap_or(CODE_WIDTH)
}

/// `alt-=` and `alt--`: a wider or a narrower column, kept for the repository: the code column
/// on a code file, else the text column (PANES-22). While the profile file or an overrides file
/// that a change of `width` goes to sets it, the text column goes into that file (PANES-72), and the
/// status bar says it when the answer comes (`config_set`).
pub(in crate::core) fn change_width(app: &mut App, cmds: &mut Commands, by: i16) {
    let code = active_doc(app, Pass::Front).is_some_and(|path| code::is_code(path));
    let now = if code {
        code_width(app)
    } else {
        column_width(app)
    };
    let w = (now as i16 + by).clamp(30, 300) as u16;
    match (code, app.width_layered) {
        (true, _) => app.state.code_column = Some(w),
        (false, false) => app.state.column = Some(w),
        (false, true) => {
            app.width_default = w;
            return cmds.push(Cmd::SetConfig {
                config: app.cfg.user_config.clone(),
                layers: app.cfg.agent_env.sources(),
                setting: Setting::Width(w),
            });
        }
    }
    cmd::save_state(app, cmds);
    flash(
        app,
        format!("{} width {w}", if code { "code" } else { "text" }),
    );
}

/// The file of the editor that has the keys: the note of the float while one is open (none before
/// its first save), else the open document.
pub(in crate::core) fn active_doc(app: &App, pass: Pass) -> Option<&PathBuf> {
    if app.docs.float_in(pass) {
        app.docs.path_in(pass)
    } else {
        app.docs.library_view().current
    }
}

/// The note pane reads and has the keys of read mode: in read mode, and no theme picker beside it
/// takes them (ACTIVE-2, PANES-15).
pub(in crate::core) fn reads(app: &App, pass: Pass) -> bool {
    !app.docs.writes_in(pass) && !app.look.open()
}

/// The identity of this app among the apps of the process (VIEW-6).
pub fn identity(app: &App) -> u64 {
    app.identity
}

/// A message told the size of the terminal (LAYOUT-4).
pub fn sized(app: &App) -> bool {
    app.sized
}

/// What the base window of the worktree changed view shows, while it is open (FILES-92).
pub fn base_view(app: &App) -> Option<BaseView> {
    app.docs.base_view()
}

/// The name of the worktree changed view that shows now is a button (FILES-91).
pub fn base_armed(app: &App) -> bool {
    let armed = app.docs.base_armed();
    armed.is_some() && super::tree::changes_shown(app).as_deref() == armed
}

/// The open side panels (SIDE-6).
pub fn side(app: &App) -> &SidePanels {
    &app.side
}

/// The start still waits for the first documents.
pub fn waits_for_notes(app: &App) -> bool {
    app.start_waits & WAITS_FOR_NOTES != 0
}

#[cfg(test)]
#[path = "info_tests.rs"]
mod tests;

/// The words of the document on the screen, its word limit, and the row of the word after
/// the limit.
fn words(app: &App) -> (usize, usize, Option<usize>) {
    if app.docs.writing() {
        let plan = fit::written(app, Pass::Front);
        return (plan.word_count, plan.word_limit, plan.over_limit);
    }
    // The read view counts them from the blocks of the model (DOC-10).
    let lay = ui::layout(app, Pass::Front);
    let plan = ui::read_plan(app, lay.note_area().unwrap_or_else(|| lay.main()));
    (plan.word_count, plan.word_limit, plan.over_limit)
}
