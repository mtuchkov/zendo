//! What the docs group gives the store of the histories from the editor: the history of the editor
//! (UNDO-4). The history that the store gives back goes to the editor (`editing_feed.rs`).
use super::{Docs, Out, editing, storage};
use crate::core::shared as core_shared;
use crate::core::shared::editor_io::Out as EditorOut;
use crate::core::shared::own_text::Kept;

impl Docs {
    /// The history of the editor goes to the store of the histories.
    pub(super) fn keep_log(&mut self, rel: String, ws: usize, at: core_shared::At) -> Vec<Out> {
        let outs = self.give_editing(editing::Msg::editor_history(), at);
        let Some((log, text)) = outs.into_iter().find_map(|o| {
            if let editing::Out::Editor(EditorOut::History { log, text }) = o {
                Some((log, text))
            } else {
                None
            }
        }) else {
            return vec![];
        };
        self.storage_update(storage::Msg::log_put(rel, Kept { log, text }, ws), at)
    }
}
