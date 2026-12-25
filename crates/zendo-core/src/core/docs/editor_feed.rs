//! What the docs group gives the editor and the store of the histories, and takes from them: the
//! history of the editor, and the history that the store gives back (UNDO-4, UNDO-6).
use super::out::editor_said;
use super::{Docs, Out, editor, storage};
use crate::core::shared as core_shared;
use crate::core::shared::own_text::Kept;

impl Docs {
    /// What the editor tells: it asks for the stored history of its document, which the store gives
    /// back to the editor (UNDO-4, UNDO-6); the rest goes on as the editor said it.
    pub(super) fn editor_told(&mut self, out: editor::Out, at: core_shared::At) -> Vec<Out> {
        match out {
            editor::Out::ResumeLog { rel } => {
                self.storage_update(storage::Msg::log_resume(rel), at)
            }
            out => vec![editor_said(out)],
        }
    }

    /// The history of the editor goes to the store of the histories.
    pub(super) fn keep_log(&mut self, rel: String, at: core_shared::At) -> Vec<Out> {
        let outs = editor::update(&mut self.writer, editor::Msg::History, at);
        let Some((log, text)) = outs.into_iter().find_map(|o| {
            if let editor::Out::History { log, text } = o {
                Some((log, text))
            } else {
                None
            }
        }) else {
            return vec![];
        };
        self.storage_update(storage::Msg::log_put(rel, Kept { log, text }), at)
    }
}
