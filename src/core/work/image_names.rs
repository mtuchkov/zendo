//! The names of pasted images, joined with the app: the parent of the image names component
//! (`crate::core::images`) sends the questions and labels the chip of the image (COMP-7,
//! CLAUDE-37 to CLAUDE-39).
use super::*;
use crate::agent::api::Question;
use crate::agent::{Attachment, Event};
use crate::core::images::{IMAGE_PROMPT, Msg as ImagesMsg, Out as ImagesOut};
use std::path::Path;

impl App {
    /// A message of the image names: the parent asks the API or a throwaway session, and labels
    /// the chip (COMP-3).
    pub(crate) fn images_msg(&mut self, msg: ImagesMsg) {
        for out in self.link.images_msg(msg) {
            match out {
                ImagesOut::AskApi(path) => self.link.ask_api(Question::Image(path.clone()), IMAGE_PROMPT.into(), Some(path)),
                ImagesOut::Ask { key, path } => {
                    if let Some(model) = self.link.name_model() {
                        self.link.send(Cmd::Model { key: key.clone(), model });
                    }
                    self.link.send(Cmd::Prompt { key, known: None, text: IMAGE_PROMPT.into(), attach: vec![Attachment::Image(path)] });
                }
                ImagesOut::Forget(key) => self.link.send(Cmd::Forget { key }),
                ImagesOut::Named { path, name } => label_image(self, &path, &name),
            }
        }
    }
}

/// Ask the name model for a name of the pasted image at `path`: through the API of the agent,
/// else in a throwaway session where the agent takes images (CLAUDE-37, CLAUDE-39, NAMES-15).
pub(crate) fn name_image(app: &mut App, path: std::path::PathBuf) {
    let (api, sessions) = (app.link.api().is_some(), app.link.running() && app.link.images());
    app.images_msg(ImagesMsg::Pasted { path, api, sessions });
}

/// An event of a throwaway session that names an image.
pub(crate) fn on_image_event(app: &mut App, e: Event) {
    match e {
        Event::Text { key, text } => app.images_msg(ImagesMsg::Text { key, text }),
        Event::Permission { request, .. } => app.link.send(Cmd::Answer { request, option: None }),
        Event::TurnEnd { key, .. } => app.images_msg(ImagesMsg::Ended { key, ok: true }),
        Event::Error { key: Some(key), .. } => app.images_msg(ImagesMsg::Ended { key, ok: false }),
        _ => {}
    }
}

/// The name of the image at `path` labels its chip, while it is in the input (CLAUDE-38).
fn label_image(app: &mut App, path: &Path, name: &str) {
    let has = |c: &crate::app::Chip| matches!(&c.attach, Some(Attachment::Image(p)) if p == path);
    // The input of the session where the user pasted the image (CLAUDE-47).
    let Some(n) = app.chat.session_with(has) else { return };
    let c = app.chat.composer_mut(n);
    if let Some(old) = c.chips().iter().find(|c| has(c)).map(|c| c.label.clone()) {
        c.rename_chip(&old, &format!("Image: {name}"));
    }
}
