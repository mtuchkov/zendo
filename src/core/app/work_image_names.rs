//! The names of pasted images, joined with the app: a pasted image and the events of its
//! throwaway session become messages of the agent group (CLAUDE-37 to CLAUDE-39).
use super::{App, Cmd};
use crate::agent::Event;
use crate::core::agent;
use crate::core::app::{Commands, LinkMsg, events};
use crate::core::images::Msg as ImagesMsg;
use std::path::PathBuf;

/// Ask the name model for a name of the pasted image at `path`: through the API of the agent,
/// else in a throwaway session where the agent takes images (CLAUDE-37, CLAUDE-39, NAMES-15).
pub(crate) fn name_image(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    if app.agent.link().naming_off() {
        return;
    }
    let (api, sessions) = (
        app.agent.link().api().is_some(),
        app.agent.link().running() && app.agent.link().images(),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Link(LinkMsg::Images(ImagesMsg::Pasted {
            path,
            api,
            sessions,
        })),
    );
}

/// An event of a throwaway session that names an image.
pub(crate) fn on_image_event(app: &mut App, cmds: &mut Commands, e: Event) {
    match e {
        Event::Text { key, text } => events::agent_msg(
            app,
            cmds,
            agent::Msg::Link(LinkMsg::Images(ImagesMsg::Text { key, text })),
        ),
        Event::Permission { request, .. } => events::agent_msg(
            app,
            cmds,
            agent::Msg::Link(LinkMsg::Send(Cmd::Answer {
                request,
                option: None,
            })),
        ),
        Event::TurnEnd { key, .. } => events::agent_msg(
            app,
            cmds,
            agent::Msg::Link(LinkMsg::Images(ImagesMsg::Ended { key, ok: true })),
        ),
        Event::Error { key: Some(key), .. } => events::agent_msg(
            app,
            cmds,
            agent::Msg::Link(LinkMsg::Images(ImagesMsg::Ended { key, ok: false })),
        ),
        _ => {}
    }
}
