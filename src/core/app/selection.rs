//! The selection in read mode, and what it gives the chat.
use super::*;
use crate::docs::search::NEW_LINE;

impl App {
    /// The selection in read mode, start before end, both ends in it: ((row, col), (row, col)).
    pub fn read_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.docs.writer.view().selection()
    }

    /// The selected rows; without a selection, the paragraph under the cursor.
    pub fn selection_rows(&self) -> (usize, usize) {
        self.docs.writer.view().selection_rows(&crate::app::fit::shown(self).text)
    }

    pub(crate) fn selection_text(&self) -> String {
        self.docs.writer.view().selection_text(&crate::app::fit::shown(self).text)
    }

    /// The selection as a query of the find panel: each new line of the source as `⏎`; in read
    /// mode, a row that wraps the line before joins with a space (FIND-19).
    pub(crate) fn find_seed(&self) -> String {
        let text = match self.docs.writer.mode() {
            _ if self.picker.open => String::new(),
            Mode::Write => self.docs.writer.editor().selected_text().unwrap_or_default(),
            Mode::Read if self.docs.writer.view().table(&crate::app::fit::shown(self).text).is_some() => self.selection_text(),
            Mode::Read => read_seed(self),
        };
        text.trim().replace('\n', &NEW_LINE.to_string())
    }

    /// The selection, or the paragraph under the cursor, quoted with its file and source lines.
    pub(crate) fn selection_context(&self) -> Option<String> {
        let text = self.selection_text();
        if text.is_empty() {
            return None;
        }
        let (a, b) = self.selection_rows();
        Some(read_context(self, &text, a, b))
    }

    /// A drag moves the end of the selection, until the button is up.
    pub(crate) fn drag_selection(&mut self, p: &Pointed) {
        self.pointer.drag_by(p.moved, p.mods);
        crate::app::transcript_mouse::drag_rows(self);
    }

    /// The button is up: the selection is final and goes to the clipboard, or with alt to the chat;
    /// an empty one goes away.
    pub(crate) fn end_selection(&mut self, m: KeyModifiers) {
        let Some((region, to_chat)) = self.pointer.release(m) else { return };
        crate::app::count::count_selection(self, region, to_chat);
        // A selection in the transcript is of its rows, which the model has (PANES-50); the
        // text of each other selection is what the last frame shows in its cells.
        match self.pointer.sel() {
            Some(_) if self.pointer.rows() => {
                let text = self.agent.view.transcript().text();
                self.selected(text, to_chat, true);
            }
            Some(selection) => self.out.push(Cmd::ReadScreen(selection)),
            None => {}
        }
        if region != Region::Panel {
            crate::agent::work::interact(self, 2);
        }
    }

    /// The text of a mouse selection came: with alt it goes to the chat input as a chip
    /// (PANES-44), else to the clipboard. `rows`: the selection is of rows of the transcript.
    pub(crate) fn selected(&mut self, text: String, chat: bool, rows: bool) {
        if chat {
            self.mouse_to_chat(text);
        } else if rows || !text.is_empty() {
            self.pointer.copy(text);
        }
    }

    /// The text that a step put on the clipboard goes to the runtime as a command, and the
    /// status bar says so.
    pub(crate) fn clip_out(&mut self) {
        let Some(text) = self.pointer.take_clip() else { return };
        self.out.push(Cmd::Copy(text.clone()));
        let n = text.chars().count();
        self.pointer.copied(text);
        self.flash(format!("copied {n} character{}", if n == 1 { "" } else { "s" }));
    }

    /// Alt and a drag of the mouse: the text goes to the chat input as a chip, with where it comes
    /// from, and the focus goes to the input (PANES-44).
    pub fn mouse_to_chat(&mut self, text: String) {
        let Some(s) = self.pointer.take() else { return };
        if text.trim().is_empty() {
            return self.flash("nothing to add here");
        }
        let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
        let rel = |a: &Self, p: Option<&std::path::PathBuf>| p.map(|p| a.rel(p)).unwrap_or_default();
        let ctx = match s.region {
            Region::Note if super::info::reads(self) => {
                let row = |y: u16| self.docs.writer.view().scroll() + y.saturating_sub(s.rect.y) as usize;
                read_context(self, &text, row(s.anchor.1.min(s.head.1)), row(s.anchor.1.max(s.head.1)))
            }
            Region::Note => format!("Selected text from {}:\n{quoted}", rel(self, self.docs.writer.path())),
            Region::Delta => format!("Selected text from the delta:\n{quoted}"),
            Region::Panel if self.agent.cli.pane.is_some() => format!("Text from the terminal:\n{quoted}"),
            Region::Panel => format!("Text from this chat:\n{quoted}"),
        };
        let label = super::chat::label_of(super::chat::input(self, crate::app::ComposerMsg::AddChip { base: chips::text_label(&text), context: Some(ctx), attach: None, at_end: true }));
        self.open_panel();
        if self.agent.view.shown() && self.docs.writer.float().is_none() {
            self.focus = Focus::Claude;
            crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Focus(false)));
        }
        self.flash(format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
    }

    /// `a`: ask Claude about the selection, or the paragraph under the cursor.
    pub fn ask_about_selection(&mut self) {
        let Some(ctx) = self.selection_context() else {
            self.flash("nothing to ask about here");
            return;
        };
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Context(ctx) });
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Default { question: "Look at the selected text: what is unclear, missing or wrong?".into(), about: "the selection" } });
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect));
        self.open_panel();
    }

    /// `+`: add the selection to the chat input as a `[selection]` chip; the focus stays here.
    pub fn add_to_chat(&mut self) {
        let Some(ctx) = self.selection_context() else {
            self.flash("nothing to add here");
            return;
        };
        let base = chips::text_label(&self.selection_text());
        let label = super::chat::label_of(super::chat::input(self, crate::app::ComposerMsg::AddChip { base, context: Some(ctx), attach: None, at_end: true }));
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect));
        let back = self.focus;
        self.open_panel();
        if self.agent.view.shown() {
            self.focus = back;
            self.flash(format!("{label} is in the chat"));
        }
    }

    pub fn copy_selection(&mut self) {
        let text = self.selection_text();
        if !text.is_empty() {
            self.pointer.copy(text);
            crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect));
        }
    }

    /// Write mode: the selection, or the line of the cursor, goes to the chat as a chip.
    pub(crate) fn add_line_to_chat(&mut self) {
        let e = self.docs.writer.editor();
        let ((lo, _), (hi, _)) = e.selection().unwrap_or(((e.row, 0), (e.row, 0)));
        let text = e.selected_text().unwrap_or_else(|| e.lines[e.row].clone());
        if text.trim().is_empty() {
            return self.flash("nothing to add here");
        }
        let rel = self.docs.writer.path().map(|p| self.rel(p)).unwrap_or_default();
        let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
        let ctx = format!("Selected text from {rel} (about lines {}–{}):\n{quoted}", lo + 1, hi + 1);
        let label = super::chat::label_of(super::chat::input(self, crate::app::ComposerMsg::AddChip { base: chips::text_label(&text), context: Some(ctx), attach: None, at_end: true }));
        let back = self.focus;
        self.open_panel();
        if self.agent.view.shown() {
            self.focus = back;
            self.flash(format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
        }
    }

    /// While text is selected in the note in write mode or in the chat input, the keys of
    /// `[selection]` come first: `c` copies and `x` cuts (PANES-37). True when the key did that.
    pub(crate) fn selection_key(&mut self, pane: crate::keys::Pane, k: &KeyEvent) -> bool {
        use crate::keys::Pane;
        use crate::keys::SelectedAct;
        let Some(act) = self.keys.get::<SelectedAct>(k) else { return false };
        let cut = act == SelectedAct::Cut;
        let text = match pane {
            Pane::Write => {
                let outs = self.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Selected { cut }));
                outs.into_iter().find_map(|o| if let crate::core::docs::Out::Editor(crate::core::editor::Out::Copy(t)) = o { Some(t) } else { None })
            }
            Pane::Chat => super::chat::input(self, crate::app::ComposerMsg::Selected { cut }).into_iter().find_map(|o| if let crate::app::ComposerOut::Copied(t) = o { Some(t) } else { None }),
            _ => None,
        };
        let Some(text) = text else { return false };
        self.pointer.copy(text);
        if pane == Pane::Write && cut {
            crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(self.now.instant)));
        }
        crate::app::count::did(self, Pane::Selected, act.name());
        true
    }
}

/// The selected rows of read mode: a new line before a row that starts a source line.
fn read_seed(app: &App) -> String {
    let Some((r1, parts)) = app.docs.writer.view().selected_rows(&crate::app::fit::shown(app).text) else { return String::new() };
    let starts: std::collections::HashSet<usize> = crate::app::fit::shown(app).rows.iter().copied().collect();
    let sep = |r: usize| if starts.contains(&r) { "\n" } else { " " };
    parts.iter().enumerate().fold(String::new(), |s, (i, p)| if i == 0 { p.clone() } else { s + sep(r1 + i) + p })
}

/// `text` from rows `a` to `b` of read mode, quoted with its file and source lines.
fn read_context(app: &App, text: &str, a: usize, b: usize) -> String {
    // Source lines of the selection, 1-based, for Claude to find them in the file.
    // Lines that share a row (a paragraph, or a skipped title and blank line): take the first
    // line with text that is not the title.
    let src: Vec<String> = crate::agent::work::note_text(app).unwrap_or_default().lines().map(str::to_string).collect();
    let text_at = |i: usize| src.get(i).is_some_and(|l| !(l.trim().is_empty() || (i == 0 && l.starts_with("# "))));
    let shown = crate::app::fit::shown(app);
    let lo = shown.rows.iter().rposition(|r| *r <= a).unwrap_or(0);
    let row = shown.rows.get(lo).copied().unwrap_or(0);
    let lo = (0..shown.rows.len()).find(|i| shown.rows[*i] == row && text_at(*i)).unwrap_or(lo);
    let hi = shown.rows.iter().rposition(|r| *r <= b).unwrap_or(lo);
    let rel = app.docs.files.current().map(|p| app.rel(p)).unwrap_or_default();
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    format!("Selected text from {rel} (about lines {}–{}):\n{quoted}", lo + 1, hi + 1)
}
