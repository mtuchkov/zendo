//! The buttons that a click on the screen hits: of the top line, of the find panel, of the note,
//! and of the chat panel.
use super::{App, Commands, Pointed, SESSIONS, Target};
use crate::core::agent;
use crate::core::agent::terms_io;
use crate::core::app::leaving_group;
use crate::core::app::{
    chat, count, events, find, leaving, side_chat, sound as app_sound, spec, terminal, upgrade,
};
use crate::core::machine::version;
use crate::core::media;
use crate::keys::Pane;

/// A button of the top line, of the find panel or of the note. True when the click hit one.
pub(super) fn click_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if p.on(&Target::Music) {
        app_sound::sound_msg(app, cmds, media::Msg::toggle_music());
    } else if p.on(&Target::FindRegex) || p.on(&Target::FindOrder) {
        find::click_find_button(app, cmds, p.on(&Target::FindOrder));
    } else if p.on(&Target::FindDeps) {
        find::toggle_find_deps(app, cmds);
    } else if let Some(i) = p.find(|t| {
        if let Target::FindRow(i) = t {
            Some(*i)
        } else {
            None
        }
    }) {
        find::click_find_row(app, cmds, i);
    } else if p.on(&Target::Sound) {
        app_sound::sound_msg(app, cmds, media::Msg::toggle_sound());
    } else if p.on(&Target::Spec) {
        count::did_by_mouse(app, cmds, Pane::Read, "to_spec");
        spec::note_to_spec(app, cmds);
    } else if p.on(&Target::Upgrade) {
        count::did_by_mouse(app, cmds, Pane::Read, "upgrade");
        upgrade::version_msg(app, cmds, version::Msg::Upgrade);
    } else {
        return false;
    }
    true
}

/// A button of the chat panel: a session, a new terminal, the background line (BG-3, BG-8, BG-11), or
/// the play button of a shell block. True when the click hit one.
pub(super) fn click_panel_button(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    if let Some(n) = p.find(|t| {
        if let Target::Session(n) = t {
            Some(*n)
        } else {
            None
        }
    }) {
        count::count_session_button(app, cmds, n);
        if n < SESSIONS {
            chat::switch_session(app, cmds, n)
        } else {
            terminal::open_terminal(app, cmds, n - SESSIONS)
        }
    } else if let Some((key, close)) = p.find(|t| {
        if let Target::SideTab(key, close) = t {
            Some((key.clone(), *close))
        } else {
            None
        }
    }) {
        side_chat::click_side_tab(app, cmds, key, close);
    } else if p.on(&Target::NewTerminal) {
        events::agent_msg(app, cmds, agent::Msg::Terms(terms_io::Msg::New));
    } else if p.on(&Target::BgToggle) {
        leaving::leaving_msg(app, cmds, leaving_group::Msg::toggle_list());
    } else if let Some((pgid, stop)) = p.find(|t| {
        if let Target::Bg(pgid, stop) = t {
            Some((*pgid, *stop))
        } else {
            None
        }
    }) {
        let msg = if stop {
            leaving_group::Msg::stop(pgid)
        } else {
            leaving_group::Msg::show(pgid)
        };
        leaving::leaving_msg(app, cmds, msg);
    } else if let Some(cmd) = p.find(|t| {
        if let Target::Play(cmd) = t {
            Some(cmd.clone())
        } else {
            None
        }
    }) {
        count::did_by_mouse(app, cmds, Pane::Global, "terminal");
        events::agent_msg(
            app,
            cmds,
            agent::Msg::Terms(terms_io::Msg::Put {
                command: cmd,
                run: false,
            }),
        );
    } else {
        return false;
    }
    true
}
