//! The names of pasted images, joined with the app: a pasted image becomes a message of the agent
//! group, which gives the events of its throwaway session to the image names (CLAUDE-37 to
//! CLAUDE-39).
use super::App;
use crate::core::agent;
use crate::core::app::{Commands, events};
use std::path::PathBuf;

/// Ask the name model for a name of the pasted image at `path`: through the API of the agent,
/// else in a throwaway session where the agent takes images (CLAUDE-37, CLAUDE-39, NAMES-15).
pub(crate) fn name_image(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    if app.agent.naming_off() {
        return;
    }
    let api = app.agent.light_ready();
    let sessions = app.agent.agent_running() && app.agent.takes_images();
    events::agent_msg(app, cmds, agent::Msg::image_pasted(path, api, sessions));
}
