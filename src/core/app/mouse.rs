//! The mouse: clicks, drags, the wheel, and pane widths.
use super::*;

/// Mouse: drag selects inside one panel, release copies, the wheel scrolls the panel under it.
/// A program in a terminal that takes the mouse gets it first (TERM-43, TERM-44). The event
/// names the elements under the pointer; the core gets no place of the screen (MOUSE-7).
pub(super) fn mouse_in(app: &mut App, cmds: &mut Commands, p: Pointed) {
    if app.agent.hold().is_some() {
        return;
    }
    if !matches!(p.kind, MouseEventKind::Moved) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Input(app.now.instant))));
        app.tab_run.update(TabMsg::End);
    }
    // The top overlay takes the mouse: only its buttons count, also where they lie outside the
    // float (OVERLAY-2; TIPS-3, REKEY-12, REKEY-25, REKEY-29, LOFI-12, UNDO-12, FILES-91,
    // CODEXCLI-6, CMD-31). A click on its background, off its layer, is a click off it (MOUSE-5,
    // PANES-47).
    let down = p.kind == MouseEventKind::Down(MouseButton::Left);
    if let Some(top) = app.overlays.top() {
        let off = down && p.on(&Target::Backdrop(top)) && !p.on(&Target::Layer(top));
        match top {
            Overlay::Help if off => return app.overlays.update(overlays::Msg::Close(Overlay::Help)),
            Overlay::Find if off => return crate::core::app::find::close_find(app, cmds),
            // A click off the float closes it, as `esc` does (PANES-47).
            Overlay::Float if off => return crate::core::app::float::close_float(app, cmds),
            // The chip window takes the mouse: the wheel scrolls it, clicks do nothing (CLAUDE-50).
            Overlay::ChipView => return wheel_rows(&p).into_iter().for_each(|by| crate::core::app::chip_keys::scroll_chip_view(app, cmds, crate::core::app::ChipMove::Rows(by))),
            // The wheel moves the list of the changes of the question of a backup (S77-3).
            Overlay::Conflict if !down => return wheel_rows(&p).into_iter().for_each(|by| super::conflict::scroll_conflict(app, cmds, by)),
            Overlay::Help | Overlay::Find | Overlay::Float | Overlay::WorktreeConfirm | Overlay::FilePrompt => {}
            _ if !down => return,
            question => {
                app.pointer.update(PointerMsg::Clear);
                return match question {
                    Overlay::Tips => super::tips::click_tips(app, cmds, &p),
                    Overlay::KeyFloat => crate::core::app::rekey::click_key_float(app, cmds, &p),
                    Overlay::MusicQuestion => crate::core::app::music::click_music(app, cmds, &p),
                    Overlay::WatchLimit => super::watch_limit::click_watch_limit(app, cmds, &p),
                    Overlay::BasePick => super::base_pick::click_window(app, cmds, &p),
                    Overlay::Conflict => super::conflict::click_conflict(app, cmds, &p),
                    Overlay::CodexTrust | Overlay::RecipeQuestion | Overlay::SyntaxQuestion => crate::core::app::cli::codex_keys::click(app, cmds, question, &p),
                    _ => crate::core::app::undo::click_external_question(app, cmds, &p),
                };
            }
        }
    }
    // The float takes the mouse: only what happens over it counts.
    if app.docs.writer().float().is_some() {
        if !p.on(&Target::Float) {
            return;
        }
    } else if crate::core::app::terminal_mouse::mouse_to_program(app, cmds, &p) {
        return;
    } else if let Some(n) = app.agent.cli().view() {
        return crate::core::app::terminal_mouse::mouse_cli(app, cmds, n, &p);
    }
    match p.kind {
        MouseEventKind::Down(MouseButton::Left) if crate::core::app::jumps::click_back(app, cmds, &p) || start_drag(app, &p) => {}
        MouseEventKind::Drag(MouseButton::Left) if app.pointer.grabbed().is_some() => drag_to(app, p.moved.0),
        MouseEventKind::Up(MouseButton::Left) if app.pointer.grabbed().is_some() => {
            app.pointer.update(PointerMsg::LetGo);
            crate::core::app::cmd::save_state(app, cmds);
        }
        MouseEventKind::Down(MouseButton::Left) => {
            click(app, cmds, &p);
            app.pointer.update(PointerMsg::Hold(p.mods));
        }
        MouseEventKind::Drag(MouseButton::Left) => crate::core::app::selection::drag_selection(app, cmds, &p),
        MouseEventKind::Up(MouseButton::Left) => crate::core::app::link_open::release_left(app, cmds, p.mods),
        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => wheel(app, cmds, &p, p.kind == MouseEventKind::ScrollUp),
        _ => {}
    }
}

/// The rows that a turn of the wheel moves a window: one, up or down; none for another event.
fn wheel_rows(p: &Pointed) -> Option<isize> {
    [(MouseEventKind::ScrollUp, -1), (MouseEventKind::ScrollDown, 1)].into_iter().find_map(|(kind, by)| (p.kind == kind).then_some(by))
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
pub fn resize(app: &mut App, cmds: &mut Commands, pane: Focus, by: i32) {
    let Some(key) = pane_key(pane) else { return };
    let now = crate::core::ui::layout(app, Pass::Front).pane(pane).map_or(40, |area| area.width);
    let w = (now as i32 + by).clamp(20, max_width(app, pane) as i32) as u16;
    app.state.widths.insert(key.into(), w);
    crate::core::app::cmd::save_state(app, cmds);
}

/// The widest a pane can get: the note keeps 50 columns, the other panes keep theirs.
fn max_width(app: &App, pane: Focus) -> u16 {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let total: u16 = lay.panes().iter().map(|(_, r)| r.width).sum();
    let others: u16 = lay.panes().iter().filter(|(p, _)| *p != pane && *p != Focus::Note).map(|(_, r)| r.width).sum();
    let note = if lay.pane(Focus::Note).is_some() { 50 } else { 0 };
    total.saturating_sub(others + note).max(20)
}

/// A press on the edge between two panes, or one column beside it, starts a drag; returns true
/// when it did (PANES-10). The drag changes the width that the pane has now.
fn start_drag(app: &mut App, p: &Pointed) -> bool {
    let Some(right) = p.find(|t| if let Target::Edge(pane) = t { Some(*pane) } else { None }) else { return false };
    let lay = crate::core::ui::layout(app, Pass::Front);
    let Some(&[(left, lr), (_, rr)]) = lay.panes().windows(2).find(|w| w[1].0 == right) else { return false };
    // The note fills the rest: resize the other pane of the edge.
    app.pointer.update(PointerMsg::Grab(if right == Focus::Note { (left, lr.width, true) } else { (right, rr.width, false) }));
    true
}

/// The pointer is `dx` columns right of the press on the edge.
pub(crate) fn drag_to(app: &mut App, dx: i32) {
    let Some((pane, width, grows_right)) = app.pointer.grabbed() else { return };
    let Some(key) = pane_key(pane) else { return };
    let w = i32::from(width) + if grows_right { dx } else { -dx };
    let max = max_width(app, pane);
    app.state.widths.insert(key.into(), (w.max(0) as u16).clamp(20, max));
}

/// A click in the tree: a view letter (FILES-73), `[+]` or `[-]`, a row. True when it hit one.
fn click_tree(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if let Some(v) = p.find(|t| if let Target::TreeView(v) = t { Some(*v) } else { None }) {
        app.focus = Focus::Tree;
        crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Tree, "view");
        crate::core::app::tree::show_tree_view(app, cmds, v);
    } else if let Some(open) = p.find(|t| if let Target::TreeFold(open) = t { Some(*open) } else { None }) {
        crate::core::app::tree::fold_all(app, cmds, open);
    } else if let Some(to) = p.find(|t| if let Target::TreeMove(to) = t { Some(to.clone()) } else { None }) {
        // FILES-86: `[→]` selects and opens the new place of a move; `[←]` selects the old one.
        let opens = !app.docs.files().tree().deleted.contains(&to);
        super::tree::tree(app, cmds, crate::core::app::TreeMsg::Reveal(to));
        if opens {
            crate::core::app::tree::tree_activate(app, cmds, false);
        }
    } else if let Some(i) = p.find(|t| if let Target::TreeRow(i) = t { Some(*i) } else { None }) {
        super::tree::tree(app, cmds, crate::core::app::TreeMsg::SelectRow(i));
        crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Tree, "preview");
        crate::core::app::tree::tree_activate(app, cmds, false);
    } else {
        return false;
    }
    true
}

/// A click: a row of the tree opens, a click in a text starts a selection and moves the focus.
fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    app.pointer.update(PointerMsg::Clear);
    crate::core::app::chip_keys::tools::click(app, cmds, p.on(&Target::DocLine));
    if app.picker.open() && app.font_tip.list().is_some() && crate::core::app::fonts::click_font_list(app, cmds, p) {
        return;
    }
    if app.picker.open() && p.on(&Target::FontButton) {
        return crate::core::app::fonts::open_font_list(app);
    }
    if super::base_pick::click(app, cmds, p) || crate::core::app::rekey::click_key(app, p) || crate::core::app::note_tabs::click_tab(app, cmds, p) {
        return;
    }
    focus_pane_at(app, cmds, p);
    if click_button(app, cmds, p) || click_panel_button(app, cmds, p) {
        return;
    }
    if let Some(label) = p.find(|t| if let Target::Chip(label) = t { Some(label.clone()) } else { None }) {
        app.focus = Focus::Claude;
        return crate::core::app::chip_keys::chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), crate::core::chat_input::window::Msg::ClickChip { label, at: app.now.instant });
    }
    if let Some(content) = p.find(|t| if let Target::MessageChip(content) = t { Some(content.clone()) } else { None }) {
        return crate::core::app::chip_keys::chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), crate::core::chat_input::window::Msg::ClickMessage { content, at: app.now.instant });
    }
    if p.on(&Target::DocLine) {
        return crate::core::app::chip_keys::tools::doc_msg(app, cmds, true);
    }
    if click_tree(app, cmds, p) {
        return;
    }
    let Some((region, at)) = p.region() else { return };
    // The selection is in the cells of its region, whose first cell is (0, 0) (MOUSE-2).
    app.pointer.update(PointerMsg::Press(Some(Selection::start(region, Rect::new(0, 0, at.width, at.height), at.x, at.y))));
    let (dx, dy) = (usize::from(at.x), usize::from(at.y));
    if region == Region::Note && crate::core::app::tasks::click_task(app, cmds, dy, dx) {
        app.pointer.update(PointerMsg::Clear);
        return crate::core::work::interact(app, cmds, 1);
    }
    match region {
        Region::Panel if app.focus == Focus::Claude && app.agent.cli().pane().is_none() => {
            crate::core::app::transcript_mouse::click_rows(app, cmds, dy, usize::from(at.height), dx);
            crate::core::app::steps::click_step(app, cmds);
        }
        Region::Panel => {}
        Region::Note if super::info::reads(app, Pass::Front) => place_reader(app, cmds, dy, dx),
        _ => crate::core::work::interact(app, cmds, 1),
    }
}

/// A button of the top line, of the find panel or of the note. True when the click hit one.
fn click_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if p.on(&Target::Music) {
        crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Toggle);
    } else if p.on(&Target::FindRegex) {
        if app.overlays.has(Overlay::Find) { crate::core::app::find::toggle_find_regex(app, cmds) } else { drop(super::tree::tree(app, cmds, crate::core::app::TreeMsg::FilterRegex)) }
    } else if p.on(&Target::Sound) {
        crate::core::app::attention::attention_msg(app, cmds, crate::core::attention::Msg::ToggleSound);
    } else if p.on(&Target::Spec) {
        crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Read, "to_spec");
        crate::core::app::spec::note_to_spec(app, cmds);
    } else if p.on(&Target::Upgrade) {
        crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Read, "upgrade");
        crate::core::app::upgrade::version_msg(app, cmds, crate::core::version::Msg::Upgrade);
    } else {
        return false;
    }
    true
}

/// A button of the chat panel: a session, a new terminal, the background line (BG-3, BG-8, BG-11), or
/// the play button of a shell block. True when the click hit one.
fn click_panel_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if let Some(n) = p.find(|t| if let Target::Session(n) = t { Some(*n) } else { None }) {
        crate::core::app::count::count_session_button(app, cmds, n);
        if n < SESSIONS { crate::core::app::chat::switch_session(app, cmds, n) } else { crate::core::app::terminal::open_terminal(app, cmds, n - SESSIONS) }
    } else if let Some((key, close)) = p.find(|t| if let Target::SideTab(key, close) = t { Some((key.clone(), *close)) } else { None }) {
        crate::core::app::side_chat::click_side_tab(app, cmds, key, close);
    } else if p.on(&Target::NewTerminal) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::New));
    } else if p.on(&Target::BgToggle) {
        crate::core::app::background::background_msg(app, cmds, crate::core::background::Msg::ToggleList);
    } else if let Some((pgid, stop)) = p.find(|t| if let Target::Bg(pgid, stop) = t { Some((*pgid, *stop)) } else { None }) {
        use crate::core::background::Msg as Bg;
        let at = app.now.instant;
        crate::core::app::background::background_msg(app, cmds, if stop { Bg::Stop { pgid, at } } else { Bg::Show { pgid, at } });
    } else if let Some(cmd) = p.find(|t| if let Target::Play(cmd) = t { Some(cmd.clone()) } else { None }) {
        crate::core::app::count::did_by_mouse(app, cmds, crate::keys::Pane::Global, "terminal");
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Put { command: cmd, run: false }));
    } else {
        return false;
    }
    true
}

/// A click in a pane moves the focus there, as `tab` does; in the chat pane the keys go to the
/// input, and to the transcript only for a click in it (PANES-46).
fn focus_pane_at(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if app.picker.open() {
        return;
    }
    if let Some(pane) = p.find(|t| if let Target::Pane(pane) = t { Some(*pane) } else { None }) {
        crate::core::app::input::focus_on(app, cmds, pane);
    }
}

/// A click in the note in read mode: the cursor goes to the char under the pointer.
fn place_reader(app: &mut App, cmds: &mut Commands, dy: usize, dx: usize) {
    crate::core::work::interact(app, cmds, 1);
    let at = app.docs.writer().view().scroll() + dy;
    if crate::core::app::read::click_annotation(app, cmds, at) {
        return;
    }
    let row = crate::core::app::fit::shown(app, Pass::Front).text.get(at).cloned().unwrap_or_default();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Place { row: at, col: crate::text::select::col_at(&row, dx) }));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect));
}

/// The wheel scrolls the pane under the pointer; a drag in the transcript keeps its selection.
fn wheel(app: &mut App, cmds: &mut Commands, p: &Pointed, up: bool) {
    let n = app.pointer.scroll_step(app.now.instant);
    app.pointer.update(PointerMsg::Scrolled(app.now.instant));
    if crate::core::app::transcript_mouse::wheel_drag(app, cmds, up, n) {
        return;
    }
    app.pointer.update(PointerMsg::Clear);
    if p.find(|t| matches!(t, Target::TreeRow(_)).then_some(())).is_some() {
        drop(super::tree::tree(app, cmds, crate::core::app::TreeMsg::Scroll { up, n }));
        return;
    }
    match p.region().map(|(r, _)| r) {
        // The wheel over a terminal in the chat pane scrolls through the lines that left it.
        Some(Region::Panel) if app.agent.cli().pane().is_some() => {
            let n = app.agent.cli().pane().unwrap_or_default();
            crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Scroll { n, up }));
        }
        Some(Region::Panel) => crate::core::app::transcript_mouse::wheel_rows(app, cmds, up, n),
        Some(Region::Delta) => {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Scroll { up, n }));
            crate::core::work::interact(app, cmds, 1);
        }
        Some(Region::Note) if app.docs.writer().mode() == Mode::Write => {
            let width = crate::core::app::fit::text_width(app);
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Vertical { delta: if up { -(n as isize) } else { n as isize }, width }));
        }
        Some(Region::Note) => crate::core::app::read::wheel(app, cmds, up, n),
        None => {}
    }
}
