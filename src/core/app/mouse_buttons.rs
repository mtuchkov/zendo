//! The buttons that a click on the screen hits: of the top line, of the find panel, of the note,
//! and of the chat panel.
use super::*;

/// A button of the top line, of the find panel or of the note. True when the click hit one.
pub(super) fn click_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if p.on(&Target::Music) {
        crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Toggle);
    } else if p.on(&Target::FindRegex) {
        if app.overlays.has(Overlay::Find) { crate::core::app::find::toggle_find_regex(app, cmds) } else { drop(crate::core::app::tree::tree(app, cmds, crate::core::app::TreeMsg::FilterRegex)) }
    } else if p.on(&Target::FindDeps) {
        crate::core::app::find::toggle_find_deps(app, cmds);
    } else if let Some(i) = p.find(|t| if let Target::FindRow(i) = t { Some(*i) } else { None }) {
        crate::core::app::find::click_find_row(app, cmds, i);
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
pub(super) fn click_panel_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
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
