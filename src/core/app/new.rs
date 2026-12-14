//! Start: the first model and the first commands from the config, with no IO (CORE-6); the
//! saved state, the documents and the facts of the disk come as messages (CORE-7).
use super::*;
use crate::agent::api::Api;
use crate::setup::config::UserConfig;

/// The saved state of zendo and the undo history, as the runtime read them.
pub struct Saved {
    pub state: Box<State>,
    pub logs: Box<crate::setup::logs::Logs>,
}

impl std::fmt::Debug for Saved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    pub dates: crate::text::editor::DateFormat,
    /// The bytes past which an open note shows as plain rows, with no markdown; none: the budget
    /// of the windows of a document (A6W-121). A test lowers it.
    pub plain_past: Option<u64>,
    /// The Codex config and the popup of the trust of the hooks of zendo (CODEXCLI-6).
    pub codex: crate::core::codex_trust::CodexTrust,
}

/// What the runtime read from the machine at the start, and the core cannot read itself: the
/// core reads no environment variable and no file (CORE-1). `init` takes it: the model keeps
/// `facts`, and the fonts and the board go to their components.
#[derive(Default)]
pub struct Machine {
    /// The version line of the help; empty: the version of the package.
    pub version: String,
    /// The date format of the locale of the system.
    pub dates: crate::text::editor::DateFormat,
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
}

/// The buttons and floats save their settings in the config file (LOFI-8, ATTN-8, TIPS-7); the
/// start counts as input for the recaps, and the log gets the records of the trust (TRUST-10).
fn settings_file(app: &mut App, cmds: &mut Commands, user: &UserConfig, at: At) {
    app.music.config.clone_from(&app.cfg.user_config);
    rekey::rekey_msg(app, cmds, crate::core::rekey::Msg::Config(app.cfg.user_config.clone()));
    crate::core::app::find::start_rules(app, cmds, user);
    start_recaps(app, cmds, user, at);
    log_trust(app, cmds);
}

/// TRUST-10: the records of the trust that zendo found, in the log of the repository.
fn log_trust(app: &App, cmds: &mut Commands) {
    if !app.cfg.agent_env.trusted.is_empty() {
        cmds.push(Cmd::Log(app.cfg.agent_env.trusted.iter().map(|line| format!("zendo: {line}")).collect()));
    }
}

/// The first model, and the commands that bring the rest: the saved state, the documents,
/// the light model, and with `connect` the agent. `user` is the config file as the runtime
/// read it, `machine` what it read from the machine, `at` the time of the start, `identity` the
/// one that the runtime gives this app (`runtime::app_identity`). The first frame draws from this model and waits for none of them
/// (CORE-6, CORE-7, ZENDO-2).
pub fn init(cfg: Config, user: &UserConfig, machine: Machine, at: At, identity: u64, connect: bool) -> (App, Vec<Cmd>) {
    let files = Files::blank(Store::new(cfg.root.clone(), cfg.notes_dir.clone()), at);
    let (keys, key_problems) = user.keymap_in(&machine.locks);
    let kind = crate::setup::config::kind_of(&cfg.agent);
    let naming_off = light_off(&cfg, "name_models");
    let name_model = user.name_model(kind).filter(|_| !naming_off);
    let cmds = &mut Commands::default();
    let Machine { version, dates, fonts, board, measured, dev, release, codex, answers, zendo, after_upgrade, ask_again, .. } = machine;
    // The buttons and floats save their settings in this file (LOFI-8, ATTN-8, TIPS-7).
    let config_file = cfg.user_config.clone();
    // Codex runs with the variables of the agents: their `CODEX_HOME` names its config.
    let codex_config = codex.map(|home| crate::setup::codex_trust::config_of(&cfg.agent_env.vars, home));
    let terminals = crate::core::terms_io::Terminals::of_run(at.instant, cfg.agent_env.vars.clone(), cfg.agent_env.shell_vars()).with_programs(cfg.programs.clone());
    let mut app = App {
        identity,
        now: at,
        cfg,
        docs: crate::core::docs::Docs::of(files),
        keys,
        key_help: KeyHelp::new(key_problems, user.keymap.clone()),
        width_default: user.width.unwrap_or(crate::core::ui::COLUMN).clamp(30, 300),
        attention: Attention::new(user.sound, config_file.clone(), crate::core::app::terminal::slots()),
        bg: Background::default(),
        music: crate::music::Music::from_config(user),
        watch_limit: Default::default(),
        syntaxes: Default::default(),
        agent: crate::core::agent::Agent::of(AgentLink::with_name_model(name_model.clone(), naming_off), terminals),
        start_waits: NOTES | DISK,
        machine: Facts { version, dates, plain_past: None, codex: crate::core::codex_trust::CodexTrust::of(codex_config, answers, zendo.unwrap_or_else(|| "zendo".into())) },
        screen: ratatui::layout::Size::new(80, 24),
        sized: false,
        unfit: false,
        side: Default::default(),
        picker: crate::core::picker::ThemePicker::new(THEMES.len()),
        state: Default::default(),
        update: crate::core::version::Update::of_build(dev, release),
        focus: Default::default(),
        tab_run: Default::default(),
        status: Default::default(),
        red: Default::default(),
        responsiveness: crate::responsiveness::Responsiveness::for_process(measured),
        quit: false,
        font_tip: Default::default(),
        rekey: Default::default(),
        base_pick: Default::default(),
        tips: crate::core::tips::Tips::default().with_config(config_file).picked(at.local.timestamp_subsec_nanos()),
        overlays: Default::default(),
        find_back: None,
        pointer: Default::default(),
        wakes: Default::default(),
        held: Default::default(),
        link_open: Default::default(),
        step_read: Default::default(),
        write_failed: Vec::new(),
        lsp: crate::core::app::lsp::of_config(user),
        nav: Default::default(),
        fork_waits: Default::default(),
        key_seq: crate::core::key_seq::KeySeq::default(),
    };
    settings_file(&mut app, cmds, user, at);
    cmds.push(Cmd::LoadState { root: app.cfg.root.clone() });
    cmds.push(Cmd::FindApi { kind, names: name_model, hints: user.hint_model(kind), env: app.cfg.agent_env.vars.clone() });
    crate::core::app::files::reload(&mut app, cmds);
    if connect {
        with_agent(&mut app, cmds, user);
    }
    place(&mut app, cmds, fonts, board, (after_upgrade, &ask_again));
    let first = crate::core::app::step::finish(&mut app, std::mem::take(cmds));
    (app, first)
}

/// The start with the agent: it connects, and the search for the syntaxes that the agent can find
/// starts (SYNTAX-1).
fn with_agent(app: &mut App, cmds: &mut Commands, user: &UserConfig) {
    crate::core::app::chat::ensure_agent(app, cmds);
    crate::core::app::syntax_question::at_start(app, cmds, user);
}

/// The fonts of the machine go to the font list, and the message board between the sessions
/// opens (ADR 0021), with nothing to send.
fn place(app: &mut App, cmds: &mut Commands, (dirs, recipes, terminal): (Vec<PathBuf>, PathBuf, String), board: Option<(PathBuf, String)>, (after_upgrade, again): (bool, &[String])) {
    // After the upgrade of the top bar, the questions that it skipped (CMD-31); else the ones whose
    // yes did not persist (CMD-33).
    // The mark of the font recipe names its terminal: another terminal neither asks nor drops it.
    let asks = |mark: &str| after_upgrade || again.iter().any(|q| q == mark);
    let (trust, recipe) = (asks(crate::setup::answers::CODEX_TRUST), asks(&crate::setup::answers::recipe_mark(&terminal)));
    crate::core::app::cli::codex_hooks::ask_at_start(app, cmds, (trust, recipe), recipes.clone(), terminal.clone());
    crate::core::app::fonts::fonts_msg(app, cmds, crate::core::fonts::Msg::Place { dirs, recipes, terminal });
    if let Some((dir, repo)) = board {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::Open { dir, repo }));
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
    app.picker.update(crate::core::picker::Msg::Show(theme::index_of(&state.theme)));
    crate::core::app::note_tabs::clean_keys(app, &mut state);
    app.state = *state;
    // The tabs of the state replace the tabs of the model, and their questions (TICKET-7).
    crate::core::app::note_tabs::colors::tabs_go(app, cmds);
    app.docs.update(crate::core::docs::Msg::TabsLoaded(app.state.session_tabs.clone()));
    app.docs.update(crate::core::docs::Msg::Logs(LogsMsg::Loaded(crate::core::app::writes::writes_msg::SavedLogs(logs))));
    let drafts = app.state.drafts.clone();
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Chat(ChatMsg::Load(drafts)));
    super::tree::tree(app, cmds, crate::core::app::TreeMsg::FollowAtLook);
    let moves = app.state.moves.iter().map(|(old, new)| (PathBuf::from(old), PathBuf::from(new))).collect();
    super::tree::tree(app, cmds, crate::core::app::TreeMsg::OwnMoves(moves));
    crate::core::app::files::look_now(app, cmds);
    crate::core::app::tree::load_structure(app, cmds);
    crate::core::app::forks::restore_forks(app, cmds);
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

/// The light models that the runtime found on the machine: the one of the names counts after
/// its check, the one of the key hints asks with low effort (REKEY-6).
/// PROFILE-14: with `names` off nothing names, and with `hints` off no key hint comes.
pub(crate) fn api_found(app: &mut App, cmds: &mut Commands, names: Option<Api>, hints: Option<Api>) {
    let names = names.filter(|_| !app.agent.link().naming_off());
    let hints = hints.filter(|_| !light_off(&app.cfg, "hint_models"));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::StartApi(names)));
    rekey::rekey_msg(app, cmds, crate::core::rekey::Msg::Api(hints.map(|a| Api { effort: Some("low".into()), ..a })));
}

/// PROFILE-14: with an error in `env` or `agent` no agent starts, also no light model; with one
/// in the strict setting `key` (`name_models`, `hint_models`) that light model is off.
fn light_off(cfg: &Config, key: &str) -> bool {
    cfg.agent_env.agents_error().is_some() || cfg.agent_env.off.contains_key(key)
}

/// The recaps wait for an idle user from the start; `auto_recap = false`, or an error of it in a
/// file of the run, turns the automatic ones off (WORK-18, WORK-19, PROFILE-14).
fn start_recaps(app: &mut App, cmds: &mut Commands, user: &UserConfig, at: At) {
    let send = |app: &mut App, cmds: &mut Commands, msg| crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(msg)));
    send(app, cmds, crate::core::recaps::Msg::Input(at.instant));
    if user.auto_recap == Some(false) || app.cfg.agent_env.off.contains_key("auto_recap") {
        send(app, cmds, crate::core::recaps::Msg::AutoOff);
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
    let seen = app.docs.files().current().cloned();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Find(crate::core::app::FindMsg::Started(seen)));
    if app.state.tree {
        crate::core::app::info::scan_tree(app, cmds);
        if app.docs.files().current().is_none() {
            app.focus = Focus::Tree;
        }
    }
}

#[cfg(test)]
#[path = "new_tests.rs"]
pub(crate) mod tests;
