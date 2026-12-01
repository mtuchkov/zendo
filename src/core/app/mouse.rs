//! The mouse: clicks, drags, the wheel, and pane widths.
use super::*;

impl App {
    /// Mouse: drag selects inside one panel, release copies, the wheel scrolls the panel under it.
    /// A program in a terminal that takes the mouse gets it first (TERM-43, TERM-44). The event
    /// names the elements under the pointer; the core gets no place of the screen (MOUSE-7).
    pub(super) fn mouse_in(&mut self, p: Pointed) {
        if self.agent.hold.is_some() {
            return;
        }
        if !matches!(p.kind, MouseEventKind::Moved) {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Input(self.now.instant))));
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
                Overlay::Float if off => return crate::app::float::close_float(self),
                // The chip window takes the mouse: the wheel scrolls it, clicks do nothing (CLAUDE-50).
                Overlay::ChipView => {
                    let by = match p.kind { MouseEventKind::ScrollUp => -1, MouseEventKind::ScrollDown => 1, _ => 0 };
                    return crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Scroll(by) });
                }
                Overlay::Help | Overlay::Find | Overlay::Float | Overlay::WorktreeConfirm | Overlay::FilePrompt => {}
                _ if !down => return,
                question => {
                    self.pointer.clear();
                    return match question {
                        Overlay::Tips => super::tips::click_tips(self, &p),
                        Overlay::KeyFloat => crate::app::rekey::click_key_float(self, &p),
                        Overlay::MusicQuestion => {
                            if let Some(keep) = p.find(|t| if let Target::MusicAnswer(keep) = t { Some(*keep) } else { None }) {
                                crate::app::music::music_msg(self, crate::core::music::Msg::Answer(keep));
                            }
                        }
                        _ => self.click_external_question(&p),
                    };
                }
            }
        }
        // The float takes the mouse: only what happens over it counts.
        if self.docs.writer.float().is_some() {
            if !p.on(&Target::Float) {
                return;
            }
        } else if crate::app::terminal_mouse::mouse_to_program(self, &p) {
            return;
        } else if let Some(n) = self.agent.cli.view {
            return crate::app::terminal_mouse::mouse_cli(self, n, &p);
        }
        match p.kind {
            MouseEventKind::Down(MouseButton::Left) if self.start_drag(&p) => {}
            MouseEventKind::Drag(MouseButton::Left) if self.pointer.grabbed().is_some() => self.drag_to(p.moved.0),
            MouseEventKind::Up(MouseButton::Left) if self.pointer.grabbed().is_some() => {
                self.pointer.let_go();
                crate::app::cmd::save_state(self);
            }
            MouseEventKind::Down(MouseButton::Left) => {
                click(self, &p);
                self.pointer.hold(p.mods);
            }
            MouseEventKind::Drag(MouseButton::Left) => self.drag_selection(&p),
            MouseEventKind::Up(MouseButton::Left) => self.end_selection(p.mods),
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => wheel(self, &p, p.kind == MouseEventKind::ScrollUp),
            _ => {}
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
        crate::app::cmd::save_state(self);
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

/// A click in the tree: a view letter (FILES-73), `[+]` or `[-]`, a row. True when it hit one.
fn click_tree(app: &mut App, p: &Pointed) -> bool {
    if let Some(v) = p.find(|t| if let Target::TreeView(v) = t { Some(*v) } else { None }) {
        app.focus = Focus::Tree;
        app.did_by_mouse(crate::keys::Pane::Tree, "view");
        app.show_tree_view(v);
    } else if let Some(open) = p.find(|t| if let Target::TreeFold(open) = t { Some(*open) } else { None }) {
        app.fold_all(open);
    } else if let Some(i) = p.find(|t| if let Target::TreeRow(i) = t { Some(*i) } else { None }) {
        super::tree::tree(app, crate::app::TreeMsg::SelectRow(i));
        app.did_by_mouse(crate::keys::Pane::Tree, "preview");
        app.tree_activate(false);
    } else {
        return false;
    }
    true
}

/// A click: a row of the tree opens, a click in a text starts a selection and moves the focus.
fn click(app: &mut App, p: &Pointed) {
    app.pointer.clear();
    if app.picker.open && app.font_tip.list.is_some() && app.click_font_list(p) {
        return;
    }
    if app.picker.open && p.on(&Target::FontButton) {
        return app.open_font_list();
    }
    if crate::app::rekey::click_key(app, p) {
        return;
    }
    focus_pane_at(app, p);
    if click_button(app, p) || click_panel_button(app, p) {
        return;
    }
    if let Some(label) = p.find(|t| if let Target::Chip(label) = t { Some(label.clone()) } else { None }) {
        app.focus = Focus::Claude;
        return app.chip_msg(app.state.session, crate::core::chip_window::Msg::ClickChip { label, at: app.now.instant });
    }
    if let Some(content) = p.find(|t| if let Target::MessageChip(content) = t { Some(content.clone()) } else { None }) {
        return app.chip_msg(app.state.session, crate::core::chip_window::Msg::ClickMessage { content, at: app.now.instant });
    }
    if p.on(&Target::DocLine) {
        return app.doc_msg(true);
    }
    if click_tree(app, p) {
        return;
    }
    let Some((region, at)) = p.region() else { return };
    // The selection is in the cells of its region, whose first cell is (0, 0) (MOUSE-2).
    app.pointer.press(Some(Selection::start(region, Rect::new(0, 0, at.width, at.height), at.x, at.y)));
    let (dx, dy) = (usize::from(at.x), usize::from(at.y));
    if region == Region::Note && crate::app::tasks::click_task(app, dy, dx) {
        app.pointer.clear();
        return app.interact(1);
    }
    match region {
        Region::Panel if app.focus == Focus::Claude && app.agent.cli.pane.is_none() => {
            crate::app::transcript_mouse::click_rows(app, dy, usize::from(at.height), dx);
            crate::app::steps::click_step(app);
        }
        Region::Panel => {}
        Region::Note if super::info::reads(app) => place_reader(app, dy, dx),
        _ => app.interact(1),
    }
}

/// A button of the top line, of the find panel or of the note. True when the click hit one.
fn click_button(app: &mut App, p: &Pointed) -> bool {
    if p.on(&Target::Music) {
        crate::app::music::music_msg(app, crate::core::music::Msg::Toggle);
    } else if p.on(&Target::FindRegex) {
        if app.overlays.has(Overlay::Find) { app.toggle_find_regex() } else { drop(super::tree::tree(app, crate::app::TreeMsg::FilterRegex)) }
    } else if p.on(&Target::Sound) {
        crate::app::attention::attention_msg(app, crate::core::attention::Msg::ToggleSound);
    } else if p.on(&Target::Spec) {
        app.did_by_mouse(crate::keys::Pane::Read, "to_spec");
        crate::app::spec::note_to_spec(app);
    } else if p.on(&Target::Upgrade) {
        app.did_by_mouse(crate::keys::Pane::Read, "upgrade");
        crate::app::upgrade::version_msg(app, crate::core::version::Msg::Upgrade);
    } else {
        return false;
    }
    true
}

/// A button of the chat panel: a session, a new terminal, the background line (BG-3, BG-8, BG-11), or
/// the play button of a shell block. True when the click hit one.
fn click_panel_button(app: &mut App, p: &Pointed) -> bool {
    if let Some(n) = p.find(|t| if let Target::Session(n) = t { Some(*n) } else { None }) {
        app.count_session_button(n);
        if n < SESSIONS { app.switch_session(n) } else { crate::app::terminal::open_terminal(app, n - SESSIONS) }
    } else if p.on(&Target::NewTerminal) {
        crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::New));
    } else if p.on(&Target::BgToggle) {
        crate::app::background::background_msg(app, crate::core::background::Msg::ToggleList);
    } else if let Some((pgid, stop)) = p.find(|t| if let Target::Bg(pgid, stop) = t { Some((*pgid, *stop)) } else { None }) {
        use crate::core::background::Msg as Bg;
        let at = app.now.instant;
        crate::app::background::background_msg(app, if stop { Bg::Stop { pgid, at } } else { Bg::Show { pgid, at } });
    } else if let Some(cmd) = p.find(|t| if let Target::Play(cmd) = t { Some(cmd.clone()) } else { None }) {
        app.did_by_mouse(crate::keys::Pane::Global, "terminal");
        crate::app::events::agent_msg(app, crate::core::agent::Msg::Terms(crate::core::terms::Msg::Put { command: cmd, run: false }));
    } else {
        return false;
    }
    true
}

/// A click in a pane moves the focus there, as `tab` does; in the chat pane the keys go to the
/// input, and to the transcript only for a click in it (PANES-46).
fn focus_pane_at(app: &mut App, p: &Pointed) {
    if app.picker.open {
        return;
    }
    if let Some(pane) = p.find(|t| if let Target::Pane(pane) = t { Some(*pane) } else { None }) {
        app.focus = pane;
        crate::app::events::agent_msg(app, crate::core::agent::Msg::View(crate::app::ViewMsg::Focus(false)));
    }
}

/// A click in the note in read mode: the cursor goes to the char under the pointer.
fn place_reader(app: &mut App, dy: usize, dx: usize) {
    app.interact(1);
    let at = app.docs.writer.view().scroll() + dy;
    let row = app.shown().text.get(at).cloned().unwrap_or_default();
    crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Place { row: at, col: crate::text::select::col_at(&row, dx) }));
    crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Unselect));
}

/// The wheel scrolls the pane under the pointer.
fn wheel(app: &mut App, p: &Pointed, up: bool) {
    app.pointer.clear();
    let n = app.pointer.scroll_step(app.now.instant);
    let ni = n as isize;
    if p.find(|t| matches!(t, Target::TreeRow(_)).then_some(())).is_some() {
        drop(super::tree::tree(app, crate::app::TreeMsg::Scroll { up, n }));
        return;
    }
    match p.region().map(|(r, _)| r) {
        // The wheel over a terminal in the chat pane scrolls through the lines that left it.
        Some(Region::Panel) if app.agent.cli.pane.is_some() => {
            let n = app.agent.cli.pane.unwrap_or_default();
            crate::app::events::agent_msg(app, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Scroll { n, up }));
        }
        Some(Region::Panel) => crate::app::events::agent_msg(app, crate::core::agent::Msg::View(crate::app::ViewMsg::Scroll { up, n })),
        Some(Region::Delta) => {
            crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Work(crate::app::WorkMsg::Scroll { up, n }));
            app.interact(1);
        }
        Some(Region::Note) if app.docs.writer.mode() == Mode::Write => {
            let width = app.text_width();
            crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Vertical { delta: if up { -ni } else { ni }, width }));
        }
        Some(Region::Note) => {
            crate::app::files_apply::docs_msg(app, crate::core::docs::Msg::Reader(crate::core::reader::Msg::Wheel { up, n }));
            app.interact(1);
        }
        None => {}
    }
}
