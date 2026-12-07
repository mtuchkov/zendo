//! The backups that wait, in the docs group (chapter 14 of the zendo book): a change from outside
//! that meets the text of zendo keeps both (WRITE-18, WRITE-19), the writes of a file whose backup
//! waits wait too (WRITE-26), and the choice of the user goes to the editors, the library and the
//! writes (WRITE-29).
use super::{Docs, Out, files_said};
use crate::core::app::conflicts::{Msg as ConflictsMsg, Out as ConflictsOut, Side};
use crate::core::app::{Cmd, Effect, FilesMsg, WritesMsg, WritesOut};
use chrono::{DateTime, Local};
use std::path::PathBuf;

/// A message of the backups; what they tell goes on in the docs group. The parent calls these
/// functions of its own module; no code outside it reaches the children this way (COMP-11).
pub(super) fn conflicts_msg(docs: &mut Docs, msg: ConflictsMsg, at: DateTime<Local>) -> Vec<Out> {
    docs.conflicts_msg(msg, at)
}

/// The newest load came: the editors take the changes, or keep both versions (WRITE-12, WRITE-18).
pub(super) fn loaded_into_editors(docs: &mut Docs) -> Vec<Out> {
    docs.loaded_into_editors()
}

/// The text of zendo `own` meets the file `path` (WRITE-19).
pub(super) fn keep_both(docs: &mut Docs, path: PathBuf, own: String) -> Vec<Out> {
    docs.keep_both(path, own)
}

impl Docs {
    /// A message of the backups; what they tell goes on here.
    fn conflicts_msg(&mut self, msg: ConflictsMsg, at: DateTime<Local>) -> Vec<Out> {
        let outs = self.conflicts.update(msg);
        outs.into_iter().flat_map(|out| self.conflict_said(out, at)).collect()
    }

    fn conflict_said(&mut self, out: ConflictsOut, at: DateTime<Local>) -> Vec<Out> {
        match out {
            ConflictsOut::Ask(r) => vec![Out::Cmd(Cmd::Reconcile(r))],
            ConflictsOut::Hold(path) => {
                self.writes.update(WritesMsg::Hold { path, text: None, disk: None });
                Vec::new()
            }
            ConflictsOut::Flash(text) => vec![Out::Files(Effect::Flash(text))],
            ConflictsOut::Done { path, side, ours, text } => self.chosen(path, (side, ours), text, at),
        }
    }

    /// No backup of `path` waits. The text of zendo goes on when the user chose it, or when the
    /// backup went with no choice of zendo: on the file that holds it, or on the file as the model
    /// knew it, and a change from outside comes back (WRITE-10). Else the version that the user
    /// chose is the text of the document. A file with no text is read again.
    fn chosen(&mut self, path: PathBuf, (side, ours): (Option<Side>, bool), text: Option<String>, at: DateTime<Local>) -> Vec<Out> {
        let goes_on = side.is_none() || side == Some(Side::Backup) && ours;
        let outs = self.writes.update(WritesMsg::Release { path: path.clone(), disk: text.clone(), write: goes_on });
        let again = outs.into_iter().find_map(|out| if let WritesOut::Again { body, base } = out { Some((body, base)) } else { None });
        let mut said = Vec::new();
        match (again, text) {
            (Some((body, base)), _) => {
                self.files.update(FilesMsg::HasText { path: path.clone(), body: body.clone(), at });
                said.push(Out::Write { path, body, base, queued: false });
            }
            (None, Some(text)) => {
                if !goes_on {
                    let own = text.trim_end_matches('\n').to_string();
                    crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::Take { path: path.clone(), text: own });
                }
                self.files.update(FilesMsg::HasText { path, body: text, at });
            }
            (None, None) => said.extend(self.files.update(FilesMsg::Reload).into_iter().map(files_said)),
        }
        said
    }

    /// The newest load came: each editor that writes a document takes its change (WRITE-12), but
    /// where a write or a backup waits. A change that meets the text that the editor did not save
    /// keeps both: the text of zendo goes beside the file, and the writes wait (WRITE-18).
    fn loaded_into_editors(&mut self) -> Vec<Out> {
        let docs = self.writer.written_docs().into_iter().filter(|path| !self.writes.waits(path) && !self.conflicts.holds(path));
        let changes: Vec<_> = docs.filter_map(|path| self.files.text_of(&path).map(|text| (path, text))).collect();
        let mut said = Vec::new();
        for (path, text) in changes {
            let meets = self.writer.unsaved_of(&path).filter(|(saved, own)| crate::core::app::conflicts::meet(saved, own, &text));
            match meets {
                Some((_, own)) => said.extend(self.keep_both(path, format!("{}\n", own.trim_end()))),
                None => drop(crate::core::editor::update(&mut self.writer, crate::core::editor::Msg::External { path, text })),
            }
        }
        said
    }

    /// The text of zendo `own` meets the file `path`: it goes beside the file, and the writes of
    /// the file wait for the choice (WRITE-19, WRITE-26).
    fn keep_both(&mut self, path: PathBuf, own: String) -> Vec<Out> {
        let disk = self.files.body_of(&path).map(str::to_string);
        self.writes.update(WritesMsg::Hold { path: path.clone(), text: Some(own.clone()), disk });
        let outs = self.conflicts.update(ConflictsMsg::Keep { path, text: own });
        outs.into_iter().filter_map(|out| if let ConflictsOut::Ask(r) = out { Some(Out::Cmd(Cmd::Reconcile(r))) } else { None }).collect()
    }
}
