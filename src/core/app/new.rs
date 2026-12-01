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

impl App {
    /// The first model, and the commands that bring the rest: the saved state, the documents,
    /// the light model, and with `connect` the agent. `user` is the config file as the runtime
    /// read it, `at` the time of the start. The first frame draws from this model and waits for
    /// none of them (CORE-6, CORE-7, ZENDO-2).
    pub fn init(cfg: Config, user: &UserConfig, at: At, connect: bool) -> (Self, Vec<Cmd>) {
        let files = Files::blank(Store::new(cfg.root.clone(), cfg.notes_dir.clone()), at);
        let (keys, key_problems) = user.keymap();
        let kind = crate::setup::config::kind_of(&cfg.agent);
        let name_model = user.name_model(kind);
        let mut app = Self {
            now: at,
            cfg,
            docs: crate::core::docs::Docs { files, ..Default::default() },
            keys,
            key_help: KeyHelp::new(key_problems, user.keymap.clone()),
            width_default: user.width.unwrap_or(crate::ui::COLUMN).clamp(30, 300),
            attention: Attention::from_config(user),
            bg: Background::default(),
            music: crate::music::Music::from_config(user),
            agent: crate::core::agent::Agent { link: AgentLink::with_name_model(name_model.clone()), ..Default::default() },
            start_waits: NOTES | DISK,
            ..Default::default()
        };
        // The buttons and floats save their settings in this file (LOFI-8, ATTN-8, TIPS-7).
        for config in [&mut app.attention.config, &mut app.music.config, &mut app.tips.config, &mut app.rekey.config] {
            config.clone_from(&app.cfg.user_config);
        }
        crate::app::events::agent_msg(&mut app, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Input(at.instant))));
        app.agent.cli.born_at(at.instant);
        app.tips.pick(at.local.timestamp_subsec_nanos());
        app.agent.cli.env = app.cfg.agent_env.vars.clone();
        app.agent.cli.shell_env = app.cfg.agent_env.shell_vars();
        // TRUST-10: the records of the trust that zendo found, in the log of the repository.
        if !app.cfg.agent_env.trusted.is_empty() {
            app.out.push(Cmd::Log(app.cfg.agent_env.trusted.iter().map(|line| format!("zendo: {line}")).collect()));
        }
        app.out.push(Cmd::LoadState { root: app.cfg.root.clone() });
        app.out.push(Cmd::FindApi { kind, names: name_model, hints: user.hint_model(kind), env: app.cfg.agent_env.vars.clone() });
        app.reload();
        if connect {
            app.ensure_agent();
        }
        let first = crate::app::step::take_out(&mut app);
        (app, first)
    }

    /// The saved state came: the theme, the agent session, the chat inputs as the user left
    /// them (CLAUDE-45). The look at the disk that follows opens the last document of the
    /// session (FILES-55), and the structure file gives the tree its view.
    pub(crate) fn state_loaded(&mut self, saved: Saved) {
        let Saved { mut state, logs } = saved;
        // Each start shows the structure view, else docs; the view of the last run goes (FILES-66).
        state.tree_view.clear();
        state.tree_all = false;
        self.picker.update(crate::core::picker::Msg::Show(theme::index_of(&state.theme)));
        (self.state, self.docs.logs) = (*state, *logs);
        let drafts = self.state.drafts.clone();
        self.agent.chat.load(&drafts);
        super::tree::tree(self, crate::app::TreeMsg::FollowAtLook);
        self.look_now();
        self.load_structure();
    }

    /// The first documents came.
    pub(crate) fn start_has_notes(&mut self) {
        start_step(self, NOTES);
    }

    /// The first look at the disk with the saved state came.
    pub(crate) fn start_has_disk(&mut self) {
        start_step(self, DISK);
    }

    /// The light models that the runtime found on the machine: the one of the names counts after
    /// its check, the one of the key hints asks with low effort (REKEY-6).
    pub(crate) fn api_found(&mut self, names: Option<Api>, hints: Option<Api>) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Link(crate::app::LinkMsg::StartApi(names)));
        self.rekey.api = hints.map(|a| Api { effort: Some("low".into()), ..a });
    }
}

/// One thing of the start came. With the documents and the look: the document on the screen
/// is not a new recent file, and the tree that was open last time fills; with no document,
/// zendo starts in it.
fn start_step(app: &mut App, came: u8) {
    if app.start_waits & came == 0 {
        return;
    }
    app.start_waits &= !came;
    if app.start_waits != 0 {
        return;
    }
    let seen = app.docs.files.current().cloned();
    app.docs_msg(crate::core::docs::Msg::Find(crate::app::FindMsg::Started(seen)));
    if app.state.tree {
        app.scan_tree();
        if app.docs.files.current().is_none() {
            app.focus = Focus::Tree;
        }
    }
}
