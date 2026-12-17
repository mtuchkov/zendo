//! Start: the first model and the first commands from the config, with no IO (CORE-6); the
//! saved state, the documents and the facts of the disk come as messages (CORE-7).
use super::{App, At, Attention, Background, ChatMsg, Cmd, Commands, Config, Focus, KeyHelp, PathBuf, State, THEMES, rekey, theme};
use crate::core::shared::agent::api::Api;
use crate::setup::config::UserConfig;
use crate::core::{agent, agent_log, board_link, docs, fonts as core_fonts, jobs, key_seq, link, logs, picker, recaps, rekey as core_rekey};
use crate::core::agent::Agent;
use crate::core::app::{chat, events, files, find, fonts as app_fonts, forks, info, library, lsp, note_tabs, step, syntax_question, terminal, tree};
use crate::core::app::cli::codex_hooks;
use crate::core::app::note_tabs::colors;
use crate::core::codex_trust::CodexTrust;
use crate::core::music::Music;
use crate::core::picker::ThemePicker;
use crate::core::terms_io::Terminals;
use crate::core::tips::Tips;
use crate::core::ui::COLUMN;
use crate::core::version::Update;
use crate::responsiveness::Responsiveness;
use crate::core::shared::codex_home;
use crate::text::answers;
use crate::core::shared::profile::kind_of;
use crate::text::answers::CODEX_TRUST;
use crate::text::editor::DateFormat;
use crate::text::loglets::Loglets;
use ratatui::layout::Size;
use std::{fmt, mem};
use std::fmt::{Debug, Formatter};

/// The saved state of zendo and the undo history, as the runtime read them.
pub struct Saved {
    pub state: Box<State>,
    pub logs: Box<Loglets>,
}

impl Debug for Saved {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Saved")
    }
}

/// What the start still waits for before the first document counts as seen.
pub(crate) const NOTES: u8 = 1;
const DISK: u8 = 2;

/// The facts of the machine that the model keeps as they came.
#[derive(Default)]
pub struct Facts {
    /// The version line of the help; empty: the version of the package.
    pub version: String,
    /// The date format of the locale of the system.
    pub dates: DateFormat,
    /// The bytes past which an open note shows as plain rows, with no markdown; none: the budget
    /// of the windows of a document (A6W-121). A test lowers it.
    pub plain_past: Option<u64>,
    /// The Codex config and the popup of the trust of the hooks of zendo (CODEXCLI-6).
    pub codex: CodexTrust,
}

/// What the runtime read from the machine at the start, and the core cannot read itself: the
/// core reads no environment variable and no file (CORE-1). `init` takes it: the model keeps
/// `facts`, and the fonts and the board go to their components.
#[derive(Default)]
pub struct Machine {
    /// The version line of the help; empty: the version of the package.
    pub version: String,
    /// The date format of the locale of the system.
    pub dates: DateFormat,
    /// The folders where fonts are on this machine, the file of the font recipes, and the name
    /// of the terminal (FONT-42).
    pub fonts: (Vec<PathBuf>, PathBuf, String),
    /// The folder of the message board of the user, and the repository of this run in it
    /// (ADR 0021); none: this run has no board.
    pub board: Option<(PathBuf, String)>,
    /// The actions are measured: `stats` of the config of the user, as the start read it
    /// (TELEM-12, RESP-1).
    pub measured: bool,
    /// The folder of the lock files of the writes of user data, where the start reads the keymap
    /// file (WRITE-17, A3R-82, A3R-92): the program gives `atomic::user_locks`, a test the folder of
    /// its own. Empty, as in `Machine::default()`: the start reads the keymap with no lock, which
    /// only a test that writes no settings may do (A3R-100).
    pub locks: PathBuf,
    /// A development build that install-dev.sh made (`ZENDO_DEV_BUILD`): it does not upgrade (CMD-29).
    pub dev: bool,
    /// A release build of the release workflow (`ZENDO_RELEASE`): it suggests no update from the
    /// commits of main (CMD-34).
    pub release: bool,
    /// The Codex home of the process, `$CODEX_HOME` or `~/.codex`, where the Codex config is
    /// (CODEXCLI-6); none: zendo does not look at the trust of its hooks, as in a test.
    pub codex: Option<PathBuf>,
    /// The file of the answers of the user, with their states (CMD-32); none: no answer is kept.
    pub answers: Option<PathBuf>,
    /// The program `zendo`, for `zendo setup fonts`; none: `zendo` on the `PATH`.
    pub zendo: Option<PathBuf>,
    /// This start follows the upgrade of the top bar: the questions that it skipped come (CMD-31).
    pub after_upgrade: bool,
    /// The questions whose yes did not persist: they come again at this start (CMD-33).
    pub ask_again: Vec<String>,
    /// The bytes past which an open note shows as plain rows (`Facts::plain_past`); none: the
    /// budget of the windows of a document. A test lowers it.
    pub plain_past: Option<u64>,
}

/// The buttons and floats save their settings in the config file (LOFI-8, ATTN-8, TIPS-7); the
/// start counts as input for the recaps, and the log gets the records of the trust (TRUST-10).
fn settings_file(app: &mut App, cmds: &mut Commands, user: &UserConfig, at: At) {
    rekey::rekey_msg(app, cmds, core_rekey::Msg::Config(app.cfg.user_config.clone()));
    find::start_rules(app, cmds, user);
    start_recaps(app, cmds, user, at);
    log_trust(app, cmds);
}

/// TRUST-10: the records of the trust that zendo found, in the log of the repository.
fn log_trust(app: &mut App, cmds: &mut Commands) {
    if !app.cfg.agent_env.trusted.is_empty() {
        let lines = app.cfg.agent_env.trusted.iter().map(|line| format!("zendo: {line}")).collect();
        agent_log_msg(app, cmds, agent_log::Msg::Append(lines));
    }
}

/// A message of the log of the start: its command goes to the runtime, and its words wait for
/// the words that show (COMP-3, FAIL-1, COMMAND-8).
pub(crate) fn agent_log_msg(app: &mut App, cmds: &mut Commands, msg: agent_log::Msg) {
    for out in app.agent_log.update(msg) {
        match out {
            agent_log::Out::Do(ask) => cmds.push(Cmd::AgentLog(ask)),
            agent_log::Out::Tell(text) => info::flash_each(app, [text]),
        }
    }
}

/// The first model, and the commands that bring the rest: the saved state, the documents,
/// the light model, and with `connect` the agent. `user` is the config file as the runtime
/// read it, `machine` what it read from the machine, `at` the time of the start, `identity` the
/// one that the runtime gives this app (`runtime::app_identity`). The first frame draws from this model and waits for none of them
/// (CORE-6, CORE-7, ZENDO-2).
pub fn init(cfg: Config, user: &UserConfig, machine: Machine, at: At, identity: u64, connect: bool) -> (App, Vec<Cmd>) {
    let docs = docs::Docs::of(cfg.root.clone(), cfg.notes_dir.clone(), at);
    let (keys, key_problems) = user.keymap_in(&machine.locks);
    let kind = kind_of(&cfg.agent);
    let naming_off = light_off(&cfg, "name_models");
    let name_model = user.name_model(kind).filter(|_| !naming_off);
    let cmds = &mut Commands::default();
    let Machine { version, dates, fonts, board, measured, dev, release, codex, answers, zendo, after_upgrade, ask_again, plain_past, .. } = machine;
    // The buttons and floats save their settings in this file (LOFI-8, ATTN-8, TIPS-7).
    let config_file = cfg.user_config.clone();
    // Codex runs with the variables of the agents: their `CODEX_HOME` names its config.
    let codex_config = codex.map(|home| codex_home::config_of(&cfg.agent_env.vars, home));
    let root = cfg.root.clone();
    let terminals = Terminals::of_run(at.instant, cfg.agent_env.vars.clone(), cfg.agent_env.shell_vars()).with_programs(cfg.programs.clone());
    let find_api = link::Msg::FindApi { kind, hints: user.hint_model(kind), env: cfg.agent_env.vars.clone() };
    let mut app = App {
        identity,
        now: at,
        cfg,
        docs,
        keys,
        key_help: KeyHelp::new(key_problems, user.keymap.clone()),
        width_default: user.width.unwrap_or(COLUMN).clamp(30, 300),
        attention: Attention::new(user.sound, config_file.clone(), terminal::slots()),
        bg: Background::default(),
        copies: Default::default(),
        agent_log: Default::default(),
        music: Music::new(user.music, config_file.clone()),
        watch_limit: Default::default(),
        syntaxes: Default::default(),
        agent: Agent::of(name_model, naming_off, terminals, root),
        start_waits: NOTES | DISK,
        machine: Facts { version, dates, plain_past, codex: CodexTrust::of(codex_config, answers, zendo.unwrap_or_else(|| "zendo".into())) },
        screen: Size::new(80, 24),
        sized: false,
        unfit: false,
        side: Default::default(),
        picker: ThemePicker::new(THEMES.len()),
        state: Default::default(),
        update: Update::of_build(dev, release),
        focus: Default::default(),
        tab_run: Default::default(),
        status: Default::default(),
        red: Default::default(),
        responsiveness: Responsiveness::for_process(measured),
        quit: false,
        ending: Default::default(),
        font_tip: Default::default(),
        rekey: Default::default(),
        base_pick: Default::default(),
        tips: Tips::default().with_config(config_file).picked(at.local.timestamp_subsec_nanos()),
        overlays: Default::default(),
        find_back: None,
        pointer: Default::default(),
        wakes: Default::default(),
        held: Default::default(),
        link_open: Default::default(),
        step_read: Default::default(),
        write_failed: Vec::new(),
        lsp: lsp::of_config(user),
        nav: Default::default(),
        fork_waits: Default::default(),
        key_seq: key_seq::KeySeq::default(),
    };
    first_asks(&mut app, cmds, (user, at), (find_api, connect));
    place(&mut app, cmds, fonts, board, (after_upgrade, &ask_again));
    let first = step::finish(&mut app, mem::take(cmds));
    (app, first)
}

/// The first asks of the start, in their order: the settings of the config file, the saved state,
/// the light model (`find_api`), the documents, and with `connect` the agent.
fn first_asks(app: &mut App, cmds: &mut Commands, (user, at): (&UserConfig, At), (find_api, connect): (link::Msg, bool)) {
    settings_file(app, cmds, user, at);
    cmds.push(Cmd::LoadState { root: app.cfg.root.clone() });
    events::agent_msg(app, cmds, agent::Msg::Link(find_api));
    files::reload(app, cmds);
    if connect {
        with_agent(app, cmds, user);
    }
}

/// The start with the agent: it connects, and the search for the syntaxes that the agent can find
/// starts (SYNTAX-1).
fn with_agent(app: &mut App, cmds: &mut Commands, user: &UserConfig) {
    chat::ensure_agent(app, cmds);
    syntax_question::at_start(app, cmds, user);
}

/// The fonts of the machine go to the font list, and the message board between the sessions
/// opens (ADR 0021), with nothing to send.
fn place(app: &mut App, cmds: &mut Commands, (dirs, recipes, terminal): (Vec<PathBuf>, PathBuf, String), board: Option<(PathBuf, String)>, (after_upgrade, again): (bool, &[String])) {
    // After the upgrade of the top bar, the questions that it skipped (CMD-31); else the ones whose
    // yes did not persist (CMD-33).
    // The mark of the font recipe names its terminal: another terminal neither asks nor drops it.
    let asks = |mark: &str| after_upgrade || again.iter().any(|q| q == mark);
    let (trust, recipe) = (asks(CODEX_TRUST), asks(&answers::recipe_mark(&terminal)));
    codex_hooks::ask_at_start(app, cmds, (trust, recipe), recipes.clone(), terminal.clone());
    app_fonts::fonts_msg(app, cmds, core_fonts::Msg::Place { dirs, recipes, terminal });
    if let Some((dir, repo)) = board {
        events::agent_msg(app, cmds, agent::Msg::Board(board_link::Msg::Open { dir, repo }));
    }
}

/// The saved state came: the theme, the agent session, the chat inputs as the user left
/// them (CLAUDE-45). The look at the disk that follows opens the last document of the
/// session (FILES-55), and the structure file gives the tree its view.
pub(crate) fn state_loaded(app: &mut App, cmds: &mut Commands, saved: Saved) {
    let Saved { mut state, logs } = saved;
    // Each start shows the structure view, else docs; the view of the last run goes (FILES-66).
    state.tree_view.clear();
    state.tree_all = false;
    app.picker.update(picker::Msg::Show(theme::index_of(&state.theme)));
    note_tabs::clean_keys(app, &mut state);
    app.state = *state;
    // The tabs of the state replace the tabs of the model, and their questions (TICKET-7).
    colors::tabs_go(app, cmds);
    note_tabs::load_tabs(app);
    app.docs.update(docs::Msg::Logs(logs::Msg::Loaded(logs)), app.now);
    let drafts = app.state.drafts.clone();
    events::agent_msg(app, cmds, agent::Msg::Chat(ChatMsg::Load(drafts)));
    library::follow_at_look(app, cmds);
    let moves = app.state.moves.iter().map(|(old, new)| (PathBuf::from(old), PathBuf::from(new))).collect();
    super::tree::own_moves(app, cmds, moves);
    files::look_now(app, cmds);
    tree::load_structure(app, cmds);
    forks::restore_forks(app, cmds);
}

/// The first look at the disk with the saved state came: the start knows the agent session and its
/// worktree.
pub(crate) fn knows_session(app: &App) -> bool {
    app.start_waits & DISK == 0
}

/// The first documents came.
pub(crate) fn start_has_notes(app: &mut App, cmds: &mut Commands) {
    start_step(app, cmds, NOTES);
}

/// The first look at the disk with the saved state came.
pub(crate) fn start_has_disk(app: &mut App, cmds: &mut Commands) {
    start_step(app, cmds, DISK);
}

/// The light model of the key hints that the runtime found on the machine, which the link tells
/// after its light model of the names: it asks with low effort (REKEY-6). PROFILE-14: with `hints`
/// off no key hint comes.
pub(crate) fn hints_found(app: &mut App, cmds: &mut Commands, hints: Option<Api>) {
    let hints = hints.filter(|_| !light_off(&app.cfg, "hint_models"));
    rekey::rekey_msg(app, cmds, core_rekey::Msg::Api(hints.map(|a| Api { effort: Some("low".into()), ..a })));
}

/// PROFILE-14: with an error in `env` or `agent` no agent starts, also no light model; with one
/// in the strict setting `key` (`name_models`, `hint_models`) that light model is off.
fn light_off(cfg: &Config, key: &str) -> bool {
    cfg.agent_env.agents_error().is_some() || cfg.agent_env.off.contains_key(key)
}

/// The recaps wait for an idle user from the start; `auto_recap = false`, or an error of it in a
/// file of the run, turns the automatic ones off (WORK-18, WORK-19, PROFILE-14).
fn start_recaps(app: &mut App, cmds: &mut Commands, user: &UserConfig, at: At) {
    let send = |app: &mut App, cmds: &mut Commands, msg| events::agent_msg(app, cmds, agent::Msg::Jobs(jobs::Msg::Recaps(msg)));
    send(app, cmds, recaps::Msg::Input(at.instant));
    if user.auto_recap == Some(false) || app.cfg.agent_env.off.contains_key("auto_recap") {
        send(app, cmds, recaps::Msg::AutoOff);
    }
}

/// One thing of the start came. With the documents and the look: the document on the screen
/// is not a new recent file, and the tree that was open last time fills; with no document,
/// zendo starts in it.
fn start_step(app: &mut App, cmds: &mut Commands, came: u8) {
    if app.start_waits & came == 0 {
        return;
    }
    app.start_waits &= !came;
    if app.start_waits != 0 {
        return;
    }
    let seen = app.docs.library_view().current.cloned();
    find::started(app, cmds, seen);
    if app.state.tree {
        info::scan_tree(app, cmds);
        if app.docs.library_view().current.is_none() {
            app.focus = Focus::Tree;
        }
    }
}

#[cfg(test)]
#[path = "new_tests.rs"]
pub(crate) mod tests;
