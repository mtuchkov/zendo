//! Small getters of the app state.
use super::*;

impl App {
    /// Fill the file tree. In a repo: the repo. Outside a repo (the home folder): only the notes.
    pub fn scan_tree(&mut self) {
        if self.docs.files.in_repo() {
            // FILES-25: the notes of the notes repo live outside the repository.
            let notes = self.repo_notes_outside();
            // FILES-32: the worktree views show the worktree of the active agent session.
            let worktree = self.docs.files.worktree_of(self.state.session);
            // SESSIONS-23: agent session 0 works in the main checkout.
            let (root, main) = (self.cfg.root.clone(), self.state.session == 0);
            super::tree::tree(self, crate::app::TreeMsg::Scan { root, notes, worktree, main });
        } else {
            let (root, under) = (self.cfg.root.clone(), self.cfg.notes_dir.clone());
            super::tree::tree(self, crate::app::TreeMsg::ScanIn { root, under });
        }
    }

    /// The notes folder in the notes repo, while the notes repo is on and the folder is outside the
    /// repository (FILES-25, FIND-18).
    pub fn repo_notes_outside(&self) -> Option<PathBuf> {
        self.cfg.notes_repo.as_ref().map(|_| self.cfg.notes_dir.clone()).filter(|d| !d.starts_with(&self.cfg.root))
    }

    /// The agent profile, when zendo knows the agent.
    pub fn profile(&self) -> Option<&'static crate::setup::config::Profile> {
        crate::setup::config::Profile::by_kind(crate::setup::config::kind_of(&self.cfg.agent))
    }

    /// "note" for a file of the notes folder, "document" for any other file.
    pub fn file_word(&self) -> &'static str {
        match self.docs.files.current() {
            Some(p) if !p.starts_with(&self.docs.files.store().dir) => "document",
            _ => "note",
        }
    }

    /// The agent as the user knows it: claude or codex; else the name the agent gave.
    pub fn agent_short(&self) -> String {
        match self.profile() {
            Some(p) => p.name.to_lowercase(),
            None => self.agent.link.name().unwrap_or_default().to_string(),
        }
    }

    /// The agent process does not answer: zendo asked for it, and it has not told its name
    /// within its time limit. An adapter that `npx` downloads first has more time (ZENDO-2).
    pub fn agent_late(&self) -> bool {
        let limit = Duration::from_secs(if self.cfg.agent.starts_with("npx") { 180 } else { 60 });
        self.agent.link.late(self.now.instant, limit)
    }

    /// The time at which the agent that has not answered counts as late, for the status bar.
    pub(crate) fn agent_late_at(&self) -> Option<Instant> {
        let limit = Duration::from_secs(if self.cfg.agent.starts_with("npx") { 180 } else { 60 });
        self.agent.link.late_at(limit).filter(|at| *at > self.now.instant)
    }

    pub fn agent_label(&self) -> &'static str {
        self.profile().map_or("this agent", |p| p.name)
    }

    /// The command line for `ctrl-o`, when the agent has one with a resume: the one that the app
    /// sets, else the one of the agent profile.
    pub fn handoff_cli(&self) -> Option<crate::session::Command> {
        self.agent.cli.command.clone().or_else(|| self.profile()?.handoff_command())
    }

    /// A feature that the agent cannot do: its keys stay, and say so.
    pub fn agent_can(&self, action: &str) -> bool {
        action != "handoff" || self.handoff_cli().is_some()
    }

    /// The word limit of a file: from project-structure.toml, else 1,000.
    pub fn word_limit_for(&self, path: &Path) -> usize {
        let rel = path.strip_prefix(&self.cfg.root).unwrap_or(path);
        self.docs.files.structure().and_then(|s| s.words_for(rel)).unwrap_or(DEFAULT_WORDS)
    }

    /// `S`: ask Claude to split the open document, and keep the altitude.
    pub fn split_document(&mut self) {
        let (words, limit, over) = crate::app::fit::words(self);
        if over.is_none() {
            self.flash(format!("{words} words: within the limit of {limit}"));
            return;
        }
        let Some(path) = self.docs.files.current().cloned() else { return };
        let rel = self.rel(&path);
        let ctx = SPLIT_PROMPT.replace("{{FILE}}", &rel).replace("{{WORDS}}", &words.to_string()).replace("{{LIMIT}}", &limit.to_string());
        crate::app::chat::open_panel(self);
        if !self.agent.view.shown() {
            return;
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Context(ctx) });
        let scope = self.scope();
        crate::app::chat::ask(self, format!("Split {rel}: {words} words, the limit is {limit}. Keep the altitude."), scope);
    }

    /// What the notes sync wants the user to know, if anything.
    pub fn sync_label(&self) -> Option<String> {
        self.docs.files.sync_label()
    }

    pub fn theme(&self) -> &Theme {
        &THEMES[self.picker.index]
    }

    pub fn note(&self) -> Option<&Note> {
        self.docs.files.note()
    }

    pub fn note_index(&self) -> Option<usize> {
        self.docs.files.note_index()
    }

    pub fn rel(&self, p: &Path) -> String {
        self.docs.files.rel(p)
    }

    /// The key of the chat thread: the thread of the active agent session, for every file.
    /// The chat input of the active agent session (ADR 0011).
    pub fn composer(&self) -> &Composer {
        self.agent.chat.composer(self.state.session)
    }

    pub fn composer_mut(&mut self) -> &mut Composer {
        self.agent.chat.composer_mut(self.state.session)
    }

    pub fn key(&self) -> String {
        session_key(self.state.session.min(SESSIONS - 1))
    }

    /// What a question is about: the file on screen, a new note, or all notes. The float is
    /// about its own note.
    pub fn scope(&self) -> String {
        if let Some(p) = self.agent.view.pinned().filter(|_| self.docs.writer.float().is_none()) {
            return p.to_string();
        }
        if self.docs.writer.mode() == Mode::Write && self.docs.writer.path().is_none() {
            return NEW_KEY.into();
        }
        match active_doc(self) {
            Some(p) => self.rel(p),
            None => ALL_KEY.into(),
        }
    }

    pub fn flash(&mut self, s: impl Into<String>) {
        self.status.update(crate::core::status::Msg::Say(s.into(), self.now.instant));
    }

    /// Show `messages` one after another, each for the time of a flash, so that no message hides
    /// another (ENV-7).
    pub fn flash_each(&mut self, messages: impl IntoIterator<Item = String>) {
        self.status.update(crate::core::status::Msg::SayEach(messages.into_iter().collect(), self.now.instant));
    }

    /// The width of the text column: the one of this repository, else the one of the config.
    pub fn column_width(&self) -> u16 {
        self.state.column.unwrap_or(self.width_default)
    }

    /// The repository has no project structure file, and zendo init can make one.
    pub fn structure_missing(&self) -> bool {
        self.docs.files.structure().is_none() && self.docs.files.structure_error().is_none() && self.docs.files.in_repo() && !self.docs.files.has_structure_file()
    }

    /// The width of the code column: the one of this repository, else 120.
    pub fn code_width(&self) -> u16 {
        self.state.code_column.unwrap_or(crate::text::code::CODE_WIDTH)
    }

    /// `alt-=` and `alt--`: a wider or a narrower column, kept for the repository: the code column
    /// on a code file, else the text column.
    pub fn change_width(&mut self, by: i16) {
        let code = active_doc(self).is_some_and(|path| crate::text::code::is_code(path));
        let w = ((if code { self.code_width() } else { self.column_width() }) as i16 + by).clamp(30, 300) as u16;
        *(if code { &mut self.state.code_column } else { &mut self.state.column }) = Some(w);
        crate::app::cmd::save_state(self);
        self.flash(format!("{} width {w}", if code { "code" } else { "text" }));
    }
}

/// The file of the editor that has the keys: the note of the float while one is open (none before
/// its first save), else the open document.
pub(crate) fn active_doc(app: &App) -> Option<&PathBuf> {
    match app.docs.writer.float() {
        Some(_) => app.docs.writer.path(),
        None => app.docs.files.current(),
    }
}

/// The note pane reads and has the keys of read mode: in read mode, and no theme picker beside it
/// takes them (ACTIVE-2, PANES-15).
pub(crate) fn reads(app: &App) -> bool {
    app.docs.writer.mode() == Mode::Read && !app.picker.open
}


