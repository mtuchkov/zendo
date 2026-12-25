//! What the docs group gives the editor and the store of the histories, and takes from them: a
//! change outside while a write waits, the history of the editor, and the history that the store
//! gives back (UNDO-4, UNDO-6, WRITE-12).
use super::out::editor_said;
use super::{Docs, Msg, Out, backups, editor, library, loads, logs, writes};
use crate::core::shared as core_shared;
use crate::core::shared::own_text::OwnText;
use crate::text::shared as text_shared;
use std::path::PathBuf;

impl Docs {
    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors take it, and the merged text is written (UNDO-6, WRITE-12).
    pub(super) fn outside(
        &mut self,
        path: PathBuf,
        disk: String,
        at: core_shared::At,
    ) -> Option<Vec<Out>> {
        use writes::{Msg as WritesMsg, Out as WritesOut};
        let outs = self.writes_update(WritesMsg::News(writes::News::Outside {
            path: path.clone(),
            disk: disk.clone(),
        }));
        if let Some(WritesOut::Meets(own)) = outs.first() {
            return Some(backups::keep_both(self, path, own.clone()));
        }
        let merged = text_shared::Shared::from(outs.into_iter().find_map(|o| {
            if let WritesOut::Merged(m) = o {
                Some(m)
            } else {
                None
            }
        })?);
        let text = merged.trim_end_matches('\n').to_string();
        editor::update(
            &mut self.writer,
            editor::Msg::External {
                path: path.clone(),
                text,
            },
            at,
        );
        self.library.update(
            library::Msg::HasText {
                path: path.clone(),
                body: merged.clone(),
            },
            at,
        );
        self.load_before
            .asked(&path, &merged, self.library.waiting_load());
        Some(vec![loads::write(
            self,
            path,
            merged,
            (Some(disk.into()), false, false),
        )])
    }

    /// What the editor tells: it asks for the stored history of its document, which the store gives
    /// back to the editor (UNDO-4, UNDO-6); the rest goes on as the editor said it.
    pub(super) fn editor_told(&mut self, out: editor::Out, at: core_shared::At) -> Vec<Out> {
        match out {
            editor::Out::ResumeLog { rel } => self.update(Msg::Logs(logs::Msg::Resume(rel)), at),
            out => vec![editor_said(out)],
        }
    }

    /// What the store of the histories tells: the history file is to be written again, or the
    /// history of a document goes on in the editor (UNDO-4).
    pub(super) fn logs_said(&mut self, out: logs::Out, at: core_shared::At) -> Vec<Out> {
        match out {
            // The text is taken when the history changes: `Out::Logs` stays the last out of an
            // update that changes the history, so the root writes the newest text last (UNDO-4).
            logs::Out::Changed => vec![Out::Logs(OwnText::Logs(Box::new(self.logs.view())))],
            logs::Out::Resume(logs::Kept { log, text }) => {
                self.update(Msg::Editor(editor::Msg::Resume { log, text }), at)
            }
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
        self.update(
            Msg::Logs(logs::Msg::Put {
                rel,
                kept: logs::Kept { log, text },
            }),
            at,
        )
    }
}
