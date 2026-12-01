//! The link to the agent and the names of pasted images, joined with the app: the parent of the
//! link (`crate::app::AgentLink`) and of the image names (`crate::core::images`) sends the
//! questions and labels the chip of the image (COMP-7, CLAUDE-37 to CLAUDE-39).
use super::*;
use crate::agent::api::Question;
use crate::agent::{Attachment, Event};
use crate::app::{LinkMsg, LinkOut};
use crate::core::images::{IMAGE_PROMPT, Msg as ImagesMsg, Out as ImagesOut};
use std::path::Path;

impl App {
    /// A message of the link: the parent shows its flash, and asks for the names of pasted images
    /// and labels their chips (COMP-3).
    pub fn link_msg(&mut self, msg: LinkMsg) {
        for out in self.agent.link.update(msg) {
            match out {
                LinkOut::Flash(text) => self.flash(text),
                LinkOut::Images(ImagesOut::AskApi(path)) => {
                    self.link_msg(LinkMsg::AskApi { question: Question::Image(path.clone()), prompt: IMAGE_PROMPT.into(), image: Some(path) });
                }
                LinkOut::Images(ImagesOut::Ask { key, path }) => {
                    if let Some(model) = self.agent.link.name_model() {
                        self.link_msg(LinkMsg::Send(Cmd::Model { key: key.clone(), model }));
                    }
                    self.link_msg(LinkMsg::Send(Cmd::Prompt { key, known: None, text: IMAGE_PROMPT.into(), attach: vec![Attachment::Image(path)] }));
                }
                LinkOut::Images(ImagesOut::Forget(key)) => self.link_msg(LinkMsg::Send(Cmd::Forget { key })),
                LinkOut::Images(ImagesOut::Named { path, name }) => label_image(self, &path, &name),
            }
        }
    }
}

/// Ask the name model for a name of the pasted image at `path`: through the API of the agent,
/// else in a throwaway session where the agent takes images (CLAUDE-37, CLAUDE-39, NAMES-15).
pub(crate) fn name_image(app: &mut App, path: std::path::PathBuf) {
    let (api, sessions) = (app.agent.link.api().is_some(), app.agent.link.running() && app.agent.link.images());
    app.link_msg(LinkMsg::Images(ImagesMsg::Pasted { path, api, sessions }));
}

/// An event of a throwaway session that names an image.
pub(crate) fn on_image_event(app: &mut App, e: Event) {
    match e {
        Event::Text { key, text } => app.link_msg(LinkMsg::Images(ImagesMsg::Text { key, text })),
        Event::Permission { request, .. } => app.link_msg(crate::app::LinkMsg::Send(Cmd::Answer { request, option: None })),
        Event::TurnEnd { key, .. } => app.link_msg(LinkMsg::Images(ImagesMsg::Ended { key, ok: true })),
        Event::Error { key: Some(key), .. } => app.link_msg(LinkMsg::Images(ImagesMsg::Ended { key, ok: false })),
        _ => {}
    }
}

/// The name of the image at `path` labels its chip, while it is in the input (CLAUDE-38).
fn label_image(app: &mut App, path: &Path, name: &str) {
    let has = |c: &crate::app::Chip| matches!(&c.attach, Some(Attachment::Image(p)) if p == path);
    // The input of the session where the user pasted the image (CLAUDE-47).
    let Some(n) = app.agent.chat.session_with(has) else { return };
    let c = app.agent.chat.composer_mut(n);
    if let Some(old) = c.chips().iter().find(|c| has(c)).map(|c| c.label.clone()) {
        c.rename_chip(&old, &format!("Image: {name}"));
    }
}
