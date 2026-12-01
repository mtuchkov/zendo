//! The mouse: clicks, drags, the wheel, and pane widths.
use super::*;

impl App {
    /// Mouse: drag selects inside one panel, release copies, the wheel scrolls the panel under it.
    /// A program in a terminal that takes the mouse gets it first (TERM-43, TERM-44). The event
    /// names the elements under the pointer; the core gets no place of the screen (MOUSE-7).
    pub(super) fn mouse_in(&mut self, p: Pointed) {
        if self.hold.is_some() {
            return;
        }
        if !matches!(p.kind, MouseEventKind::Moved) {
            self.work.input_now(self.now.instant);
            self.tab_run.end();
        }
        // The top overlay takes the mouse: only its buttons count, also where they lie outside the
        // float (OVERLAY-2; TIPS-3, REKEY-12, REKEY-25, REKEY-29, LOFI-12, UNDO-12). A click on
        // its background, off its layer, is a click off it (MOUSE-5, PANES-47).
        let down = p.kind == MouseEventKind::Down(MouseButton::Left);
        if let Some(top) = self.overlays.top() {
            let off = down && p.on(&Target::Backdrop(top)) && !p.on(&Target::Layer(top));
            match top {
                Overlay::Help if off => return self.overlays.close(Overlay::Help),
                Overlay::Find if off => return self.close_find(),
                // A click off the float closes it, as `esc` does (PANES-47).
                Overlay::Float if off => return self.close_float(),
                // The chip window takes the mouse: the wheel scrolls it, clicks do nothing (CLAUDE-50).
                Overlay::ChipView => {
                    let by = match p.kind { MouseEventKind::ScrollUp => -1, MouseEventKind::ScrollDown => 1, _ => 0 };
                    return self.composer_mut().scroll_view(by);
                }
                Overlay::Help | Overlay::Find | Overlay::Float | Overlay::WorktreeConfirm | Overlay::FilePrompt => {}
                _ if !down => return,
                question => {
                    self.pointer.clear();
                    return match question {
                        Overlay::Tips => super::tips::click_tips(self, &p),
                        Overlay::KeyFloat => self.click_key_float(&p),
                        Overlay::MusicQuestion => {
                            if let Some(keep) = p.find(|t| if let Target::MusicAnswer(keep) = t { Some(*keep) } else { None }) {
                                self.music_msg(crate::core::music::Msg::Answer(keep));
                            }
                        }
                        _ => self.click_external_question(&p),
                    };
                }
            }
        }
        // The float takes the mouse: only what happens over it counts.
        if self.writer.float().is_some() {
            if !p.on(&Target::Float) {
                return;
            }
        } else if self.mouse_to_program(&p) {
            return;
        } else if let Some(n) = self.cli.view {
            return self.mouse_cli(n, &p);
        }
        match p.kind {
            MouseEventKind::Down(MouseButton::Left) if self.start_drag(&p) => {}
            MouseEventKind::Drag(MouseButton::Left) if self.pointer.grabbed().is_some() => self.drag_to(p.moved.0),
            MouseEventKind::Up(MouseButton::Left) if self.pointer.grabbed().is_some() => {
                self.pointer.let_go();
                self.save_state();
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.click(&p);
                self.pointer.hold(p.mods);
            }
            MouseEventKind::Drag(MouseButton::Left) => self.drag_selection(&p),
            MouseEventKind::Up(MouseButton::Left) => self.end_selection(p.mods),
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => self.wheel(&p, p.kind == MouseEventKind::ScrollUp),
            _ => {}
        }
    }

    /// A click in the tree: a view letter (FILES-73), `[+]` or `[-]`, a row. True when it hit one.
    fn click_tree(&mut self, p: &Pointed) -> bool {
        if let Some(v) = p.find(|t| if let Target::TreeView(v) = t { Some(*v) } else { None }) {
            self.focus = Focus::Tree;
            self.did_by_mouse(crate::keys::Pane::Tree, "view");
            self.show_tree_view(v);
        } else if let Some(open) = p.find(|t| if let Target::TreeFold(open) = t { Some(*open) } else { None }) {
            self.fold_all(open);
        } else if let Some(i) = p.find(|t| if let Target::TreeRow(i) = t { Some(*i) } else { None }) {
            self.files.select_row(i);
            self.did_by_mouse(crate::keys::Pane::Tree, "preview");
            self.tree_activate(false);
        } else {
            return false;
        }
        true
    }

    /// A click: a row of the tree opens, a click in a text starts a selection and moves the focus.
    fn click(&mut self, p: &Pointed) {
        self.pointer.clear();
        if self.picker.open && self.font_tip.list.is_some() && self.click_font_list(p) {
            return;
        }
        if self.picker.open && p.on(&Target::FontButton) {
            return self.open_font_list();
        }
        if self.click_key(p) {
            return;
        }
        self.focus_pane_at(p);
        if self.click_button(p) || self.click_panel_button(p) {
            return;
        }
        if let Some(label) = p.find(|t| if let Target::Chip(label) = t { Some(label.clone()) } else { None }) {
            self.focus = Focus::Claude;
            return self.chip_msg(self.state.session, crate::core::chip_window::Msg::ClickChip { label, at: self.now.instant });
        }
        if let Some(content) = p.find(|t| if let Target::MessageChip(content) = t { Some(content.clone()) } else { None }) {
            return self.chip_msg(self.state.session, crate::core::chip_window::Msg::ClickMessage { content, at: self.now.instant });
        }
        if p.on(&Target::DocLine) {
            return self.doc_msg(true);
        }
        if self.click_tree(p) {
            return;
        }
        let Some((region, at)) = p.region() else { return };
        // The selection is in the cells of its region, whose first cell is (0, 0) (MOUSE-2).
        self.pointer.press(Some(Selection::start(region, Rect::new(0, 0, at.width, at.height), at.x, at.y)));
        let (dx, dy) = (usize::from(at.x), usize::from(at.y));
        if region == Region::Note && self.click_task(dy, dx) {
            self.pointer.clear();
            return self.interact(1);
        }
        match region {
            Region::Panel if self.focus == Focus::Claude && self.cli.pane.is_none() => {
                self.click_rows(dy, usize::from(at.height), dx);
                self.click_step();
            }
            Region::Panel => {}
            Region::Note if super::info::reads(self) => self.place_reader(dy, dx),
            _ => self.interact(1),
        }
    }

    /// A button of the top line, of the find panel or of the note. True when the click hit one.
    fn click_button(&mut self, p: &Pointed) -> bool {
        if p.on(&Target::Music) {
            self.music_msg(crate::core::music::Msg::Toggle);
        } else if p.on(&Target::FindRegex) {
            if self.overlays.has(Overlay::Find) { self.toggle_find_regex() } else { self.files.toggle_filter_regex() }
        } else if p.on(&Target::Sound) {
            self.attention_msg(crate::core::attention::Msg::ToggleSound);
        } else if p.on(&Target::Spec) {
            self.did_by_mouse(crate::keys::Pane::Read, "to_spec");
            self.note_to_spec();
        } else if p.on(&Target::Upgrade) {
            self.did_by_mouse(crate::keys::Pane::Read, "upgrade");
            self.version_msg(crate::core::version::Msg::Upgrade);
        } else {
            return false;
        }
        true
    }

    /// A button of the chat panel: a session, a new terminal, the background line (BG-3, BG-8, BG-11), or
    /// the play button of a shell block. True when the click hit one.
    fn click_panel_button(&mut self, p: &Pointed) -> bool {
        if let Some(n) = p.find(|t| if let Target::Session(n) = t { Some(*n) } else { None }) {
            self.count_session_button(n);
            if n < SESSIONS { self.switch_session(n) } else { self.open_terminal(n - SESSIONS) }
        } else if p.on(&Target::NewTerminal) {
            self.terms_msg(crate::core::terms::Msg::New);
        } else if p.on(&Target::BgToggle) {
            self.background_msg(crate::core::background::Msg::ToggleList);
        } else if let Some((pgid, stop)) = p.find(|t| if let Target::Bg(pgid, stop) = t { Some((*pgid, *stop)) } else { None }) {
            use crate::core::background::Msg as Bg;
            let at = self.now.instant;
            self.background_msg(if stop { Bg::Stop { pgid, at } } else { Bg::Show { pgid, at } });
        } else if let Some(cmd) = p.find(|t| if let Target::Play(cmd) = t { Some(cmd.clone()) } else { None }) {
            self.did_by_mouse(crate::keys::Pane::Global, "terminal");
            self.terms_msg(crate::core::terms::Msg::Put { command: cmd, run: false });
        } else {
            return false;
        }
        true
    }

    /// A click in a pane moves the focus there, as `tab` does; in the chat pane the keys go to the
    /// input, and to the transcript only for a click in it (PANES-46).
    fn focus_pane_at(&mut self, p: &Pointed) {
        if self.picker.open {
            return;
        }
        if let Some(pane) = p.find(|t| if let Target::Pane(pane) = t { Some(*pane) } else { None }) {
            self.focus = pane;
            self.threads.transcript_mut().focus(false);
        }
    }

    /// A click in the note in read mode: the cursor goes to the char under the pointer.
    fn place_reader(&mut self, dy: usize, dx: usize) {
        self.interact(1);
        let at = self.writer.view().scroll() + dy;
        let row = self.shown().text.get(at).cloned().unwrap_or_default();
        self.writer.view_mut().place(at, crate::text::select::col_at(&row, dx));
        self.writer.view_mut().unselect();
    }

    /// The wheel scrolls the pane under the pointer.
    fn wheel(&mut self, p: &Pointed, up: bool) {
        self.pointer.clear();
        let n = self.pointer.scroll_step(self.now.instant);
        let ni = n as isize;
        if p.find(|t| matches!(t, Target::TreeRow(_)).then_some(())).is_some() {
            self.files.scroll_tree(up, n);
            return;
        }
        match p.region().map(|(r, _)| r) {
            // The wheel over a terminal in the chat pane scrolls through the lines that left it.
            Some(Region::Panel) if self.cli.pane.is_some() => self.cli.scroll(self.cli.pane.unwrap_or_default(), up),
            Some(Region::Panel) => self.threads.scroll_by(up, n),
            Some(Region::Delta) => {
                self.work.scroll_delta(up, n);
                self.interact(1);
            }
            Some(Region::Note) if self.writer.mode() == Mode::Write => {
                let width = self.text_width();
                self.writer.editor_mut().vertical(if up { -ni } else { ni }, width)
            }
            Some(Region::Note) => {
                self.writer.view_mut().wheel(up, n);
                self.interact(1);
            }
            None => {}
        }
    }

    pub fn pane_key(f: Focus) -> Option<&'static str> {
        match f {
            Focus::Tree => Some("tree"),
            Focus::Claude => Some("chat"),
            Focus::Delta => Some("delta"),
            Focus::Note => None,
        }
    }

    /// Change a pane width by `by` columns, from its width on the screen.
    pub fn resize(&mut self, pane: Focus, by: i32) {
        let Some(key) = App::pane_key(pane) else { return };
        let now = crate::ui::layout(self).pane(pane).map_or(40, |area| area.width);
        let w = (now as i32 + by).clamp(20, self.max_width(pane) as i32) as u16;
        self.state.widths.insert(key.into(), w);
        self.save_state();
    }

    /// The widest a pane can get: the note keeps 50 columns, the other panes keep theirs.
    pub(crate) fn max_width(&self, pane: Focus) -> u16 {
        let lay = crate::ui::layout(self);
        let total: u16 = lay.panes().iter().map(|(_, r)| r.width).sum();
        let others: u16 = lay.panes().iter().filter(|(p, _)| *p != pane && *p != Focus::Note).map(|(_, r)| r.width).sum();
        let note = if lay.pane(Focus::Note).is_some() { 50 } else { 0 };
        total.saturating_sub(others + note).max(20)
    }

    /// A press on the edge between two panes, or one column beside it, starts a drag; returns true
    /// when it did (PANES-10). The drag changes the width that the pane has now.
    pub(crate) fn start_drag(&mut self, p: &Pointed) -> bool {
        let Some(right) = p.find(|t| if let Target::Edge(pane) = t { Some(*pane) } else { None }) else { return false };
        let lay = crate::ui::layout(self);
        let Some(&[(left, lr), (_, rr)]) = lay.panes().windows(2).find(|w| w[1].0 == right) else { return false };
        // The note fills the rest: resize the other pane of the edge.
        self.pointer.grab(if right == Focus::Note { (left, lr.width, true) } else { (right, rr.width, false) });
        true
    }

    /// The pointer is `dx` columns right of the press on the edge.
    pub(crate) fn drag_to(&mut self, dx: i32) {
        let Some((pane, width, grows_right)) = self.pointer.grabbed() else { return };
        let Some(key) = App::pane_key(pane) else { return };
        let w = i32::from(width) + if grows_right { dx } else { -dx };
        let max = self.max_width(pane);
        self.state.widths.insert(key.into(), (w.max(0) as u16).clamp(20, max));
    }
}
