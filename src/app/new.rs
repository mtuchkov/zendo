//! Start: the app state from the config.
use super::*;

impl App {
    pub fn new(cfg: Config) -> anyhow::Result<Self> {
        let store = Store::new(cfg.root.clone(), cfg.notes_dir.clone());
        let mut files = Files::start(store)?;
        files.set_branch(notes::git_branch(&cfg.root));
        let mut state = State::load(&cfg.root);
        // Each start shows the structure view, else docs; the view of the last run goes (FILES-66).
        state.tree_view.clear();
        state.tree_all = false;
        let theme = theme::index_of(&state.theme);
        // The settings of the run: the profile file over the config (PROFILE-11).
        let user = crate::setup::config::layers::load(&cfg.user_config, cfg.agent_env.profile.as_deref()).cfg;
        let (keys, key_problems) = user.keymap();
        let Light { name_model, api, hints, naming_off } = light(&cfg, &user);
        crate::text::highlight::init(user.highlight.as_ref());
        let logs = crate::setup::logs::Logs::load(&cfg.root);
        let mut app = Self {
            logs,
            cfg,
            files,
            theme,
            theme_before: theme,
            state,
            keys,
            key_help: KeyHelp::new(key_problems, user.keymap.clone()),
            frame: crate::ui::frame::Frame::sized(20, 70, DEFAULT_WORDS),
            width_default: user.width.unwrap_or(crate::ui::COLUMN).clamp(30, 300),
            attention: Attention::from_config(&user),
            bg: Background::default(),
            music: crate::music::Music::from_config(&user),
            link: AgentLink::with_name_model(name_model),
            ..Default::default()
        };
        // The buttons and floats save their settings in this file (LOFI-8, ATTN-8, TIPS-7).
        for config in [&mut app.attention.config, &mut app.music.config, &mut app.tips.config, &mut app.rekey.config] {
            config.clone_from(&app.cfg.user_config);
        }
        app.cli.env = app.cfg.agent_env.vars.clone();
        app.cli.shell_env = app.cfg.agent_env.shell_vars();
        if naming_off {
            app.link.turn_naming_off();
        }
        app.link.start_api(api);
        app.rekey.api = hints.map(|a| crate::agent::api::Api { effort: Some("low".into()), ..a });
        // The chat input of each session, as the user left it (CLAUDE-45).
        let drafts = app.state.drafts.clone();
        app.chat.load(&drafts);
        // The last document of the active session, where the user left it (FILES-55).
        app.open_session_doc();
        app.files.find.seen = app.files.current().cloned();
        app.load_structure();
        app.restore_forks();
        // The tree was open last time: fill it; with no note on screen, start in it.
        if app.state.tree {
            app.scan_tree();
            if app.files.current().is_none() {
                app.focus = Focus::Tree;
            }
        }
        // TRUST-10: the records of the trust that zendo found, in the log of the repository.
        for line in &app.cfg.agent_env.trusted {
            let _ = std::fs::create_dir_all(crate::setup::state::dir(&app.cfg.root));
            background::log_line(&app.cfg.root, &format!("zendo: {line}"));
        }
        Ok(app)
    }
}

/// The light models of a run: the name model and its API, the API of the key hints, and whether
/// nothing names.
struct Light {
    name_model: Option<String>,
    api: Option<crate::agent::api::Api>,
    hints: Option<crate::agent::api::Api>,
    naming_off: bool,
}

/// PROFILE-14: with an error in `env` or `agent` no agent starts, also no light model; with one in
/// `name_models` nothing names, and with one in `hint_models` no key hint comes.
fn light(cfg: &Config, user: &crate::setup::config::UserConfig) -> Light {
    use crate::agent::api::{Api, on_path};
    let kind = crate::setup::config::kind_of(&cfg.agent);
    let (off, no_agent) = (|k: &str| cfg.agent_env.off.contains_key(k), cfg.agent_env.agents_error().is_some());
    let (naming_off, hints_off) = (no_agent || off("name_models"), no_agent || off("hint_models"));
    let name_model = user.name_model(kind).filter(|_| !naming_off);
    // The light model gets the variables of the agents (ENV-1).
    let with_env = |a: Api| Api { env: cfg.agent_env.vars.clone(), ..a };
    let api = Api::find(kind, name_model.clone(), &on_path).map(with_env).filter(|_| !naming_off);
    let hints = Api::find(kind, user.hint_model(kind), &on_path).map(with_env).filter(|_| !hints_off);
    Light { name_model, api, hints, naming_off }
}
