//! Start: the first model and the first commands from the config, with no IO (CORE-6); the
//! saved state, the documents and the facts of the disk come as messages (CORE-7).
use super::{App, At, Cmd, Commands, Config, KeyHelp, PathBuf, State, THEMES, rekey};
use crate::core::agent::Agent;
use crate::core::app::cli::codex_hooks;
use crate::core::app::shown;
use crate::core::app::{chat, events, files, find, lsp, modes, step, syntax_question, terminal};
use crate::core::machine::codex_trust::CodexTrust;
use crate::core::machine::run_settings::{Files, RunSettings, Values};
use crate::core::machine::version::Update;
use crate::core::media::Sound;
use crate::core::screen::look::Look;
use crate::core::screen::tips::Tips;
use crate::core::screen::{key_seq, look, rekey as core_rekey};
use crate::core::shared::agent::api::Api;
use crate::core::shared::codex_home;
use crate::core::shared::profile::kind_of;
use crate::core::shared::settings::{Settings, model_of};
use crate::core::ui::COLUMN;
use crate::core::{agent, docs};
use crate::responsiveness::Responsiveness;
use crate::text::answers;
use crate::text::answers::CODEX_TRUST;
use crate::text::code::CODE_WIDTH;
use crate::text::editor::DateFormat;
use crate::text::loglets::Loglets;
use ratatui::layout::Size;
use std::fmt::{Debug, Formatter};
use std::{fmt, mem};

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
pub(in crate::core) const NOTES: u8 = 1;
const DISK: u8 = 2;

/// The facts of the machine that the model keeps as they came.
#[derive(Default)]
pub struct Facts {
    /// The version line of the help, which the program makes: the core reads the version of no
    /// package (ADR 0049); empty: the help shows no version.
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
    /// The version line of the help, which the program makes: the core reads the version of no
    /// package (ADR 0049); empty: the help shows no version.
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
fn settings_file(app: &mut App, cmds: &mut Commands, user: &Settings) {
    rekey::rekey_msg(
        app,
        cmds,
        core_rekey::Msg::Config(app.cfg.user_config.clone()),
    );
    find::start_rules(app, cmds, user);
    start_recaps(app, cmds, user);
    log_trust(app, cmds);
}

/// TRUST-10: the records of the trust that zendo found, in the log of the repository.
fn log_trust(app: &mut App, cmds: &mut Commands) {
    if !app.cfg.agent_env.trusted.is_empty() {
        let lines = app
            .cfg
            .agent_env
            .trusted
            .iter()
            .map(|line| format!("zendo: {line}"))
            .collect();
        events::agent_msg(app, cmds, agent::Msg::log_lines(lines));
    }
}

/// The first model, and the commands that bring the rest: the saved state, the documents,
/// the light model, and with `connect` the agent. `user` is the config file as the runtime
/// read it, `machine` what it read from the machine, `at` the time of the start, `identity` the
/// one that the runtime gives this app (`runtime::terminal::app_identity`). The first frame draws
/// from this model and waits for none of them (CORE-6, CORE-7, ZENDO-2).
pub fn init(
    cfg: Config,
    user: &Settings,
    machine: Machine,
    at: At,
    identity: u64,
    connect: bool,
) -> (App, Vec<Cmd>) {
    let cmds = &mut Commands::default();
    let Machine {
        version,
        dates,
        fonts,
        board,
        measured,
        dev,
        release,
        codex,
        answers,
        zendo,
        after_upgrade,
        ask_again,
        plain_past,
        ..
    } = machine;
    // Codex runs with the variables of the agents: their `CODEX_HOME` names its config.
    let codex_config = codex.map(|home| codex_home::config_of(&cfg.agent_env.vars, home));
    let facts = Facts {
        version,
        dates,
        plain_past,
        codex: CodexTrust::of(
            codex_config,
            answers,
            zendo.unwrap_or_else(|| "zendo".into()),
        ),
    };
    let (start, find_api) = agent_start(&cfg, user, at);
    let mut app = model(
        cfg,
        user,
        (start, facts),
        (at, identity),
        Update::of_build(dev, release),
        Responsiveness::for_process(measured),
    );
    first_asks(&mut app, cmds, user, (find_api, connect));
    place(&mut app, cmds, fonts, board, (after_upgrade, &ask_again));
    let first = step::finish(&mut app, mem::take(cmds));
    (app, first)
}

/// The start of the agent and the ask of the light model (`find_api`), from the config.
fn agent_start(cfg: &Config, user: &Settings, at: At) -> (agent::Start, agent::Msg) {
    let kind = kind_of(&cfg.agent);
    let naming_off = light_off(cfg, "name_models");
    let name_model = model_of(&user.name_models, kind).filter(|_| !naming_off);
    let root = cfg.root.clone();
    let start = agent::Start {
        name_model,
        naming_off,
        root,
        at: at.instant,
        env: cfg.agent_env.vars.clone(),
        shell_env: cfg.agent_env.shell_vars(),
        programs: cfg.programs.clone(),
    };
    let find_api = agent::Msg::find_api(
        kind,
        model_of(&user.hint_models, kind),
        cfg.agent_env.vars.clone(),
    );
    (start, find_api)
}

/// The first model: the config, the documents, the keys, the agent, the facts of the machine, and
/// the defaults of the rest.
fn model(
    cfg: Config,
    user: &Settings,
    (start, facts): (agent::Start, Facts),
    (at, identity): (At, u64),
    update: Update,
    responsiveness: Responsiveness,
) -> App {
    let docs = docs::Docs::of(cfg.root.clone(), cfg.notes_dir.clone(), at);
    let (keys, key_problems) = user.keymap.clone();
    // The buttons and floats save their settings in this file (LOFI-8, ATTN-8, TIPS-7).
    let config_file = cfg.user_config.clone();
    App {
        identity,
        now: at,
        cfg,
        docs: shown::kept::keep_pillar(docs),
        keys,
        key_help: KeyHelp::new(key_problems, user.keymap_file.clone()),
        run_settings: RunSettings::new(
            Values {
                width: user.width.unwrap_or(COLUMN),
                code_width: user.code_width.unwrap_or(CODE_WIDTH),
            },
            user.ask_to_keep_settings != Some(false),
            Files {
                width: user.keep_files.get("width").cloned().unwrap_or_default(),
                code_width: user
                    .keep_files
                    .get("code_width")
                    .cloned()
                    .unwrap_or_default(),
            },
        ),
        sound: shown::kept::keep_pillar(Sound::new(
            user.sound,
            user.music,
            config_file.clone(),
            terminal::slots(),
        )),
        copies: Default::default(),
        watch_limit: Default::default(),
        syntaxes: Default::default(),
        agent: shown::kept::keep_pillar(Agent::of(start)),
        shown: Default::default(),
        start_waits: NOTES | DISK,
        machine: facts,
        screen: Size::new(80, 24),
        sized: false,
        unfit: false,
        side: Default::default(),
        look: shown::kept::keep_pillar(Look::new(THEMES.len())),
        state: Default::default(),
        update,
        focus: Default::default(),
        tab_run: Default::default(),
        status: Default::default(),
        red: Default::default(),
        responsiveness,
        quit: false,
        quit_asked: false,
        looked: None,
        leaving: Default::default(),
        rekey: Default::default(),
        tips: Tips::default()
            .with_config(config_file)
            .picked(at.local.timestamp_subsec_nanos()),
        overlays: Default::default(),
        find_back: None,
        pointer: Default::default(),
        wakes: Default::default(),
        held: Default::default(),
        step_read: Default::default(),
        write_failed: Vec::new(),
        codenav: lsp::of_config(user),
        fork_waits: Default::default(),
        key_seq: key_seq::KeySeq::default(),
    }
}

/// The first asks of the start, in their order: the settings of the config file, the saved state,
/// the light model (`find_api`), the documents, and with `connect` the agent.
fn first_asks(
    app: &mut App,
    cmds: &mut Commands,
    user: &Settings,
    (find_api, connect): (agent::Msg, bool),
) {
    settings_file(app, cmds, user);
    cmds.push(Cmd::LoadState {
        root: app.cfg.root.clone(),
    });
    events::agent_msg(app, cmds, find_api);
    files::reload(app, cmds);
    if connect {
        with_agent(app, cmds, user);
    }
}

/// The start with the agent: it connects, and the search for the syntaxes that the agent can find
/// starts (SYNTAX-1).
fn with_agent(app: &mut App, cmds: &mut Commands, user: &Settings) {
    chat::ensure_agent(app, cmds);
    syntax_question::at_start(app, cmds, user);
}

/// The fonts of the machine go to the font list, and the message board between the sessions
/// opens (ADR 0021), with nothing to send.
fn place(
    app: &mut App,
    cmds: &mut Commands,
    (dirs, recipes, terminal): (Vec<PathBuf>, PathBuf, String),
    board: Option<(PathBuf, String)>,
    (after_upgrade, again): (bool, &[String]),
) {
    // After the upgrade of the top bar, the questions that it skipped (CMD-31); else the ones whose
    // yes did not persist (CMD-33).
    // The mark of the font recipe names its terminal: another terminal neither asks nor drops it.
    let asks = |mark: &str| after_upgrade || again.iter().any(|q| q == mark);
    let (trust, recipe) = (asks(CODEX_TRUST), asks(&answers::recipe_mark(&terminal)));
    codex_hooks::ask_at_start(
        app,
        cmds,
        (trust, recipe),
        recipes.clone(),
        terminal.clone(),
    );
    modes::look_msg(app, cmds, look::Msg::place(dirs, recipes, terminal));
    if let Some((dir, repo)) = board {
        events::agent_msg(app, cmds, agent::Msg::board_open(dir, repo));
    }
}

/// The light model of the key hints that the runtime found on the machine, which the link tells
/// after its light model of the names: it asks with low effort (REKEY-6). PROFILE-14: with `hints`
/// off no key hint comes.
pub(in crate::core) fn hints_found(app: &mut App, cmds: &mut Commands, hints: Option<Api>) {
    let hints = hints.filter(|_| !light_off(&app.cfg, "hint_models"));
    rekey::rekey_msg(
        app,
        cmds,
        core_rekey::Msg::Api(hints.map(|a| Api {
            effort: Some("low".into()),
            ..a
        })),
    );
}

/// PROFILE-14: with an error in `env` or `agent` no agent starts, also no light model; with one
/// in the strict setting `key` (`name_models`, `hint_models`) that light model is off.
fn light_off(cfg: &Config, key: &str) -> bool {
    cfg.agent_env.agents_error().is_some() || cfg.agent_env.off.contains_key(key)
}

/// The recaps wait for an idle user from the start; `auto_recap = false`, or an error of it in a
/// file of the run, turns the automatic ones off (WORK-18, WORK-19, PROFILE-14).
fn start_recaps(app: &mut App, cmds: &mut Commands, user: &Settings) {
    events::agent_msg(app, cmds, agent::Msg::recap_input());
    if user.auto_recap == Some(false) || app.cfg.agent_env.off.contains_key("auto_recap") {
        events::agent_msg(app, cmds, agent::Msg::recap_auto_off());
    }
}

#[path = "new_loaded.rs"]
mod loaded;
pub(in crate::core) use loaded::{knows_session, start_has_disk, start_has_notes, state_loaded};

#[cfg(test)]
#[path = "new_tests.rs"]
pub(in crate::core) mod tests;
