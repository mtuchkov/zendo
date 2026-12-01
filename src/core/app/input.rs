//! Key input: the dispatch to the pane in focus.
use super::*;
use crate::keys::GlobalAct;

impl App {
    pub fn switch_base(&mut self) {
        self.work.switch_base();
    }

    /// The draw: the focus stays on a pane that is on the screen, left to right in `panes`.
    pub(crate) fn keep_focus_in(&mut self, panes: &[Focus]) {
        if !panes.contains(&self.focus) {
            self.focus = panes[0];
        }
    }

    pub fn toggle_layout(&mut self) {
        self.state.layout = if self.state.wide() { "standard".into() } else { "wide".into() };
        self.save_state();
        self.flash(if self.state.wide() { "wide screen: panes side by side" } else { "standard layout" });
    }

    /// Tab: the next pane on screen.
    pub(crate) fn next_pane(&mut self) {
        let visible = self.visible();
        if visible.len() < 2 {
            return;
        }
        let i = visible.iter().position(|f| *f == self.focus).unwrap_or(0);
        self.focus = visible[(i + 1) % visible.len()];
    }

    /// What any key ends: `m` or `u` held in read mode, a run of `alt-o` or `tab`, a mouse
    /// selection. True when the key went up: then it is done (FILES-45, FILES-47).
    fn key_comes(&mut self, k: &KeyEvent) -> bool {
        if self.peek_key(k) {
            return true;
        }
        self.track_recent();
        self.work.input_now(self.now.instant);
        self.tab_run.key();
        // Only `alt-o` right after `alt-o` takes the next terminal (TERM-28).
        if self.keys.get::<crate::keys::ChatAct>(k) != Some(crate::keys::ChatAct::InsertOutput) {
            self.composer_mut().drop_pick();
        }
        // Any key ends a mouse selection; the text is already copied.
        self.pointer.clear();
        false
    }

    /// A key, before the commit of the changes of the editors (`undo.rs`). The active panel takes
    /// it: the top overlay, else the screen of the panes (ACTIVE-1, OVERLAY-2, KEYMAP-2).
    pub(super) fn key_in(&mut self, k: KeyEvent) {
        if self.key_comes(&k) {
            return;
        }
        match overlays::active(self) {
            overlays::Panel::Overlay(top) => key_overlay(self, top, k),
            overlays::Panel::Pane(_) => self.key_screen(k),
        }
    }

    /// A key with no overlay open: a global key that opens a view, the waiting view, a session on
    /// the full screen or a terminal in the chat pane, the help, the theme picker, and the panes.
    fn key_screen(&mut self, k: KeyEvent) {
        use crate::keys::Pane;
        // The float and find open over every pane and view, also a session on the full screen
        // (FLOAT-14, FIND-15).
        if let Some(act @ (GlobalAct::NewNote | GlobalAct::Music | GlobalAct::Find)) = self.global_of(&k) {
            self.global_key(act, Pane::Global);
            return;
        }
        match (self.cli.view, self.pane_terminal()) {
            _ if self.hold.is_some() => return super::hold::key_hold(self, k),
            (Some(n), _) => return self.key_cli(n, k),
            (None, Some(n)) => return self.key_pane_terminal(n, k),
            (None, None) => {}
        }
        // f1 shows the keys of the pane or the mode, from everywhere.
        if self.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Help) {
            self.did(Pane::Global, "help");
            return self.open_help(self.help_pane_now());
        }
        if self.picker.open {
            // KEYMAP-3: a global key with ctrl or alt that the theme picker does not take.
            let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
            if let Some(act) = self.global_of(&k).filter(|_| modified && self.keys.act(Pane::Theme, &k).is_none()) {
                self.global_key(act, Pane::Global);
                return;
            }
            if self.keys.get::<crate::keys::GlobalAct>(&k) == Some(crate::keys::GlobalAct::Quit) {
                self.did(Pane::Global, "quit");
                self.quit = true;
                return;
            }
            return super::modes::key_theme(self, k);
        }
        if self.composer().at().is_some() && self.key_pane() == Pane::Chat && self.key_at(k) {
            return;
        }
        let (chat, take) = (self.keys.get_or_plain(&k, |a: &crate::keys::ChatAct| matches!(a, crate::keys::ChatAct::Up | crate::keys::ChatAct::Down)), self.keys.get(&k) == Some(GlobalAct::NextPane));
        if self.composer().slash().open && self.key_pane() == Pane::Chat && self.composer_mut().key_slash(&k, chat, take) {
            return;
        }
        if self.files.filtering() && self.key_pane() == Pane::Tree {
            return self.key_tree_find(k);
        }
        let pane = self.key_pane();
        if self.date_key(pane, &k) || self.selection_key(pane, &k) {
            return;
        }
        // The action of the panel comes first, then the global one (KEYMAP-2).
        let local = self.keys.act(pane, &k);
        if local.is_none()
            && let Some(act) = self.global_of(&k)
            && self.global_key(act, pane)
        {
            return;
        }
        self.did_some(pane, local.map(crate::keys::Act::name));
        let keys = &self.keys;
        match pane {
            Pane::Chat => self.key_panel(k, keys.get(&k)),
            Pane::Transcript => self.key_transcript(keys.get(&k)),
            Pane::Delta => self.key_delta(keys.get(&k)),
            Pane::Tree => self.key_tree(keys.get(&k)),
            Pane::Write => self.key_write(k, keys.get(&k)),
            _ => self.key_read(keys.get(&k)),
        }
    }

    /// The global action of a key; not `find` for a `/` that types (FIND-22, FIND-23).
    fn global_of(&self, k: &KeyEvent) -> Option<GlobalAct> {
        self.keys.get::<crate::keys::GlobalAct>(k).filter(|a| *a != GlobalAct::Find || !self.slash_types(k))
    }

    /// A `/` without alt where the focus takes text: write mode, the chat input, a session or a
    /// terminal, the float, a question field, the filter of the tree (FIND-23).
    fn slash_types(&self, k: &KeyEvent) -> bool {
        use crate::keys::Pane;
        let slash = crate::keys::typed(k) == Some('/') && !k.modifiers.contains(KeyModifiers::ALT);
        let field = self.files.prompt().is_some() || self.files.worktree.confirm.is_some() || self.writer.float().is_some() || self.hold.is_some();
        let pane = self.key_pane();
        let typing = matches!(pane, Pane::Write | Pane::Chat) || self.files.filtering() && pane == Pane::Tree;
        slash && (field || typing || self.music.asking || self.cli.view.is_some() || self.pane_terminal().is_some())
    }

    /// A key of no pane: quit, the tree, the text width, help, the next pane, the pane edges. True
    /// when it did something; then the action counts (USAGE-1).
    pub(super) fn global_key(&mut self, act: GlobalAct, pane: crate::keys::Pane) -> bool {
        let ran = self.run_global(act, pane);
        if ran {
            self.did(crate::keys::Pane::Global, act.name());
        }
        ran
    }

    fn run_global(&mut self, act: GlobalAct, pane: crate::keys::Pane) -> bool {
        match act {
            GlobalAct::Quit => {
                if self.writer.mode() == Mode::Write {
                    self.save();
                }
                self.quit = true;
            }
            GlobalAct::ToggleTree => self.toggle_tree(),
            GlobalAct::NewNote => self.open_float(),
            GlobalAct::Music => self.music_msg(crate::core::music::Msg::Toggle),
            GlobalAct::Find => self.open_find(),
            GlobalAct::NextSession | GlobalAct::PrevSession => self.terms_msg(crate::core::terms::Msg::StepInChat { forward: act == GlobalAct::NextSession, session: self.state.session }),
            GlobalAct::Terminal => self.terminal_key(false),
            GlobalAct::TerminalRun => self.terminal_key(true),
            GlobalAct::Session0 => self.switch_session(0),
            GlobalAct::Session1 => self.switch_session(1),
            GlobalAct::Session2 => self.switch_session(2),
            GlobalAct::Session3 => self.switch_session(3),
            GlobalAct::Session4 => self.switch_session(4),
            GlobalAct::Wider => self.change_width(4),
            GlobalAct::Narrower => self.change_width(-4),
            GlobalAct::Help => self.open_help(pane),
            GlobalAct::NextPane => self.tab(pane),
            e @ (GlobalAct::EdgeLeft | GlobalAct::EdgeRight) if matches!(self.focus, Focus::Tree | Focus::Claude | Focus::Delta) => {
                let left = e == GlobalAct::EdgeLeft;
                // The edge between this pane and the note moves; the tree's edge is on its right.
                let wider = if self.focus == Focus::Tree { !left } else { left };
                self.resize(self.focus, if wider { 4 } else { -4 });
            }
            _ => return false,
        }
        true
    }

    /// The pane whose keys the help shows: the pane in focus, or only the global keys.
    fn help_pane_now(&self) -> crate::keys::Pane {
        if self.overlays.has(Overlay::Find) || self.picker.open {
            return crate::keys::Pane::Global;
        }
        self.key_pane()
    }

    pub fn open_help(&mut self, pane: crate::keys::Pane) {
        self.key_help.update(crate::core::help::Msg::Show(pane));
        self.overlays.open(Overlay::Help);
    }

    /// The pane that gets the keys.
    pub fn key_pane(&self) -> crate::keys::Pane {
        use crate::keys::Pane;
        // The float is an editor in write mode over the panes (ACTIVE-2).
        if self.writer.float().is_some() {
            Pane::Write
        } else if self.threads.shown() && self.focus == Focus::Claude && self.threads.transcript().on() {
            Pane::Transcript
        } else if self.threads.shown() && self.focus == Focus::Claude {
            Pane::Chat
        } else if self.work.delta_open() && self.focus == Focus::Delta {
            Pane::Delta
        } else if self.state.tree && self.focus == Focus::Tree {
            Pane::Tree
        } else if self.writer.mode() == Mode::Write {
            Pane::Write
        } else {
            Pane::Read
        }
    }
}

/// A key for the top overlay, which takes every key (OVERLAY-2): the music question until it has
/// an answer (LOFI-12), the tips (TIPS-3), the key float with the next key as the new key (REKEY-2,
/// REKEY-14), the question before the undo of an external change (UNDO-12), the help (any key
/// closes it), the float (FLOAT-10), the chip window (CLAUDE-50), and the find panel and the
/// questions of a file action after a few global keys.
fn key_overlay(app: &mut App, top: Overlay, k: KeyEvent) {
    if global_over(app, top, &k) {
        return;
    }
    match top {
        Overlay::MusicQuestion => super::music::key_music(app, &k),
        Overlay::Tips => super::tips::key_tips(app, &k),
        Overlay::KeyFloat => app.key_key_float(k),
        Overlay::ExternalQuestion => app.key_external_question(k),
        Overlay::Help => app.overlays.close(Overlay::Help),
        Overlay::Float => app.key_float(k),
        Overlay::ChipView => super::composer::chip_view::key_chip_view(app, k),
        Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt => key_question(app, top, k),
    }
}

/// A key for the find panel or a question of a file action: the float, the music and the find
/// panel open over them, and the help shows the keys (FLOAT-14, FIND-15); `quit` quits from the
/// find panel; the other keys are theirs.
fn key_question(app: &mut App, top: Overlay, k: KeyEvent) {
    use crate::keys::Pane;
    let opens = |act: GlobalAct| matches!(act, GlobalAct::NewNote | GlobalAct::Music) || act == GlobalAct::Find && !app.overlays.has(Overlay::Find);
    if let Some(act) = app.global_of(&k).filter(|act| opens(*act)) {
        app.global_key(act, Pane::Global);
        return;
    }
    let global = app.keys.get::<GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        app.did(Pane::Global, "help");
        return app.open_help(app.help_pane_now());
    }
    match top {
        Overlay::WorktreeConfirm => app.key_confirm(k),
        Overlay::FilePrompt => app.key_file_prompt(k),
        _ if global == Some(GlobalAct::Quit) => {
            app.did(Pane::Global, "quit");
            app.quit = true;
        }
        _ => app.key_find(k),
    }
}

/// KEYMAP-3: a global action whose key has `ctrl` or `alt` works over an overlay that has no
/// action of its own for the key (KEYMAP-2); the key float (REKEY-2) and the float (FLOAT-10,
/// `key_float`) keep their keys. The help closes as with any key. True when it ran.
fn global_over(app: &mut App, top: Overlay, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    let own: &[Pane] = match top {
        Overlay::KeyFloat | Overlay::Float => return false,
        Overlay::Find => &[Pane::List, Pane::Field],
        Overlay::FilePrompt => &[Pane::Question, Pane::Field],
        Overlay::ChipView => &[Pane::List],
        _ => &[Pane::Question],
    };
    let modified = k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
    let Some(act) = app.global_of(k).filter(|_| modified && !own.iter().any(|pane| app.keys.act(*pane, k).is_some())) else { return false };
    if top == Overlay::Help {
        app.overlays.close(Overlay::Help);
        // The key of the help closes it, as any key does (PANES-47).
        if act == GlobalAct::Help {
            return true;
        }
    }
    let pane = app.help_pane_now();
    app.global_key(act, pane)
}
