//! Key input: the dispatch to the pane in focus.
use super::*;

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
        if self.keys.local(crate::keys::Pane::Chat, k) != Some("insert_output") {
            self.composer_mut().drop_pick();
        }
        // Any key ends a mouse selection; the text is already copied.
        self.pointer.clear();
        false
    }

    /// The views that take a key before the panes: the music question, the chip window, the float, the waiting view, a
    /// session on the full screen, a terminal in the chat pane. True when one of them took it.
    fn key_to_view(&mut self, k: KeyEvent) -> bool {
        // The float and find open over every pane and view, also a session on the full screen
        // (FLOAT-14, FIND-15).
        // The top overlay is the active panel and takes every key (OVERLAY-2): the music question
        // until it has an answer (LOFI-12), the tips (TIPS-3), the key float with the next key as
        // the new key (REKEY-2, REKEY-14), the question before the undo of an external change
        // (UNDO-12).
        // The find panel takes its keys below: the float and some global keys open over it
        // (FLOAT-14, FIND-15).
        // The questions of a file action take their keys in `key_in`, after the global keys.
        let later = |top: &Overlay| matches!(top, Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt);
        if let Some(top) = self.overlays.top().filter(|top| !later(top)) {
            match top {
                Overlay::MusicQuestion => self.key_music_question(k),
                Overlay::Tips => self.key_tips(k),
                Overlay::KeyFloat => self.key_key_float(k),
                Overlay::ExternalQuestion => self.key_external_question(k),
                Overlay::Help => self.overlays.close(Overlay::Help),
                Overlay::Float => self.key_float(k),
                // The chip window takes every key (CLAUDE-50).
                Overlay::ChipView => self.key_chip_view(k),
                Overlay::Find | Overlay::WorktreeConfirm | Overlay::FilePrompt => {}
            }
            return true;
        }
        let (global, find) = (self.global_of(&k), self.overlays.has(Overlay::Find));
        match (self.cli.view, self.pane_terminal()) {
            _ if global == Some("new_note") => drop(self.global_key("new_note", crate::keys::Pane::Global)),
            _ if global == Some("music") => drop(self.global_key("music", crate::keys::Pane::Global)),
            _ if global == Some("find") && !find => drop(self.global_key("find", crate::keys::Pane::Global)),
            _ if find => return false,
            _ if self.hold.is_some() => self.key_hold(k),
            (Some(n), _) => self.key_cli(n, k),
            (None, Some(n)) => self.key_pane_terminal(n, k),
            (None, None) => return false,
        }
        true
    }

    /// A key, before the commit of the changes of the editors (`undo.rs`).
    pub(super) fn key_in(&mut self, k: KeyEvent) {
        use crate::keys::Pane;
        if self.key_comes(&k) || self.key_to_view(k) {
            return;
        }
        // f1 shows the keys of the pane or the mode, from everywhere.
        if self.keys.local(Pane::Global, &k) == Some("help") {
            self.did(Pane::Global, "help");
            return self.open_help(self.help_pane_now());
        }
        if self.files.worktree.confirm.is_some() {
            return self.key_confirm(k);
        }
        if self.files.prompt().is_some() {
            return self.key_file_prompt(k);
        }
        let find = self.overlays.has(Overlay::Find);
        if find || self.writer.mode() == Mode::Theme {
            if self.keys.local(Pane::Global, &k) == Some("quit") {
                self.did(Pane::Global, "quit");
                self.quit = true;
                return;
            }
            return if find { self.key_find(k) } else { self.key_theme(k) };
        }
        if self.composer().at().is_some() && self.key_pane() == Pane::Chat && self.key_at(k) {
            return;
        }
        if self.composer().slash().open && self.key_pane() == Pane::Chat && self.composer_mut().key_slash(k) {
            return;
        }
        if self.files.filtering() && self.key_pane() == Pane::Tree {
            return self.key_tree_find(k);
        }
        let pane = self.key_pane();
        if self.date_key(pane, &k) || self.selection_key(pane, &k) {
            return;
        }
        let local = self.keys.local(pane, &k);
        if local.is_none()
            && let Some(act) = self.global_of(&k)
            && self.global_key(act, pane)
        {
            return;
        }
        self.did_some(pane, local);
        match pane {
            Pane::Chat => self.key_panel(k, local),
            Pane::Transcript => self.key_transcript(local),
            Pane::Delta => self.key_delta(local),
            Pane::Tree => self.key_tree(local),
            Pane::Write => self.key_write(k, local),
            _ => self.key_read(local),
        }
    }

    /// The global action of a key; not `find` for a `/` that types (FIND-22, FIND-23).
    fn global_of(&self, k: &KeyEvent) -> Option<&'static str> {
        self.keys.local(crate::keys::Pane::Global, k).filter(|a| *a != "find" || !self.slash_types(k))
    }

    /// A `/` without alt where the focus takes text: write mode, the chat input, a session or a
    /// terminal, the float, a question field, the filter of the tree (FIND-23).
    fn slash_types(&self, k: &KeyEvent) -> bool {
        use crate::keys::Pane;
        let slash = k.code == KeyCode::Char('/') && !k.modifiers.contains(KeyModifiers::ALT);
        let field = self.files.prompt().is_some() || self.files.worktree.confirm.is_some() || self.writer.float().is_some() || self.hold.is_some();
        let pane = self.key_pane();
        let typing = matches!(pane, Pane::Write | Pane::Chat) || self.files.filtering() && pane == Pane::Tree;
        slash && (field || typing || self.music.asking || self.cli.view.is_some() || self.pane_terminal().is_some())
    }

    /// A key of no pane: quit, the tree, the text width, help, the next pane, the pane edges. True
    /// when it did something; then the action counts (USAGE-1).
    pub(super) fn global_key(&mut self, act: &str, pane: crate::keys::Pane) -> bool {
        let ran = self.run_global(act, pane);
        if ran {
            self.did(crate::keys::Pane::Global, act);
        }
        ran
    }

    fn run_global(&mut self, act: &str, pane: crate::keys::Pane) -> bool {
        match act {
            "quit" => {
                if self.writer.mode() == Mode::Write {
                    self.save();
                }
                self.quit = true;
            }
            "toggle_tree" => self.toggle_tree(),
            "new_note" => self.open_float(),
            "music" => self.toggle_music(),
            "find" => self.open_find(),
            "next_session" => self.step_in_chat(true),
            "prev_session" => self.step_in_chat(false),
            "terminal" => self.terminal_key(false),
            "terminal_run" => self.terminal_key(true),
            s if s.starts_with("session_") => self.switch_session(s[8..].parse::<usize>().unwrap_or(0)),
            "wider" => self.change_width(4),
            "narrower" => self.change_width(-4),
            "help" => self.open_help(pane),
            "next_pane" => self.tab(pane),
            e @ ("edge_left" | "edge_right") if matches!(self.focus, Focus::Tree | Focus::Claude | Focus::Delta) => {
                let left = e == "edge_left";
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
        match self.writer.mode() {
            _ if self.overlays.has(Overlay::Find) => crate::keys::Pane::Global,
            Mode::Read | Mode::Write => self.key_pane(),
            Mode::Theme => crate::keys::Pane::Global,
        }
    }

    pub fn open_help(&mut self, pane: crate::keys::Pane) {
        self.key_help.show(pane);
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
