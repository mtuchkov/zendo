//! The backups that wait, in the docs group (chapter 14 of the zendo book): a change from outside
//! that meets the text of zendo keeps both (WRITE-18, WRITE-19), the writes of a file whose backup
//! waits wait too (WRITE-26), and the choice of the user goes to the editors, the library and the
//! writes (WRITE-29).
use crate::core::large::Out as LargeOut;
use crate::core::shared::large_doc::{Sized, Waiting};
use super::loads::said;
use super::{Docs, Out};
use super::Cmd;
use crate::core::library::{Msg as LibraryMsg, Out as LibraryOut};
use crate::core::writes::{Msg as WritesMsg, News as WritesNews, Out as WritesOut};
use crate::core::conflicts::{Msg as ConflictsMsg, News as ConflictsNews, Out as ConflictsOut, Version, Versions};
use std::path::PathBuf;
use crate::core::{editor, shared as core_shared};
use crate::text::{merge3, shared as text_shared};

/// A message of the backups; what they tell goes on in the docs group. The parent calls these
/// functions of its own module; no code outside it reaches the children this way (COMP-11).
pub(super) fn conflicts_msg(docs: &mut Docs, msg: ConflictsMsg, at: core_shared::At) -> Vec<Out> {
    docs.conflicts_msg(msg, at)
}

/// What the runtime tells the backups goes to them as their own message (COMP-5).
pub(super) fn conflicts_news(docs: &mut Docs, news: ConflictsNews, at: core_shared::At) -> Vec<Out> {
    docs.conflicts_msg(ConflictsMsg::News(news), at)
}

/// What the writes tell of a new note or of a write that met a backup that waits: the group, the
/// nearest common parent, gives the backup to the backups (WRITE-26, COMP-7); a new note goes to
/// the root, which keeps the names of the new notes (NOTE-35, COMP-3).
pub(super) fn writes_told(docs: &mut Docs, news: WritesNews, at: core_shared::At) -> Vec<Out> {
    let outs = docs.writes_update(WritesMsg::News(news));
    let said = |docs: &mut Docs, out| match out {
        WritesOut::BackupWaits(path) => docs.conflicts_msg(ConflictsMsg::Look(path), at),
        out => vec![Out::Writes(out)],
    };
    outs.into_iter().flat_map(|out| said(docs, out)).collect()
}

/// What the large documents tell: a backup that waits goes to the backups, the group being their
/// nearest common parent (COMP-3, COMP-9, WRITE-26); the rest goes to the root as the group's own.
pub(super) fn large_said(docs: &mut Docs, out: LargeOut, at: core_shared::At) -> Vec<Out> {
    match out {
        LargeOut::Backup(waiting) => {
            let (path, versions) = (waiting.path.clone(), versions_of(&waiting));
            docs.conflicts_msg(ConflictsMsg::Waits { path, versions }, at)
        }
        // A command and a cancel go to the runtime after the commands of the root, as the group
        // sends the commands of its other children (COMP-3, TICKET-7).
        LargeOut::Do(cmd) => vec![Out::Do(Cmd::Large(cmd))],
        LargeOut::Cancel { doc, part, ticket } => vec![Out::large_cancel(doc, part, ticket)],
        LargeOut::Flash(words) => vec![Out::Flash(words)],
        LargeOut::Reached(line) => vec![Out::Reached(line)],
        LargeOut::Stays => vec![Out::Stays],
    }
}

/// The two files of a backup that stops the save of a large document, as the question of the
/// backup shows them: the bytes and the hash of each, not their text (A6W-110).
fn versions_of(waiting: &Waiting) -> Versions {
    let version = |sized: &Option<Sized>| sized.as_ref().map_or(Version::Missing, |sized| Version::Large { len: sized.len, hash: sized.hash.clone() });
    Versions { file: version(&waiting.file), backup: version(&waiting.kept) }
}

/// The newest load came: the editors take the changes, or keep both versions (WRITE-12, WRITE-18).
pub(super) fn loaded_into_editors(docs: &mut Docs, at: core_shared::At) -> Vec<Out> {
    docs.loaded_into_editors(at)
}

/// The text of zendo `own` meets the file `path` (WRITE-19).
pub(super) fn keep_both(docs: &mut Docs, path: PathBuf, own: String) -> Vec<Out> {
    docs.keep_both(path, own, false)
}

impl Docs {
    /// A message of the backups; what they tell goes on here.
    fn conflicts_msg(&mut self, msg: ConflictsMsg, at: core_shared::At) -> Vec<Out> {
        let outs = self.conflicts.update(msg);
        outs.into_iter().flat_map(|out| self.conflict_said(out, at)).collect()
    }

    fn conflict_said(&mut self, out: ConflictsOut, at: core_shared::At) -> Vec<Out> {
        match out {
            ConflictsOut::Ask(r) => vec![Out::Do(Cmd::Conflicts(r))],
            ConflictsOut::Hold(path) => {
                self.writes_update(WritesMsg::Hold { path: path.clone(), text: None, disk: None });
                // A text of zendo that waits and that no file holds is not saved (WRITE-3, S74-20).
                if self.writes.text_of(&path).is_some_and(|(_, latest)| self.conflicts.text_of_zendo(&path) != Some(latest)) {
                    editor::update(&mut self.writer, editor::Msg::NotWritten(path), at);
                }
                Vec::new()
            }
            ConflictsOut::Flash(text) => vec![Out::Library(LibraryOut::Flash(text))],
            // A command of the backup that failed goes to the root too, which keeps the words of a
            // quit (WRITE-7).
            ConflictsOut::Failed(path) => vec![Out::BackupFailed(path)],
            ConflictsOut::Unsaved(path) => {
                editor::update(&mut self.writer, editor::Msg::NotWritten(path), at);
                Vec::new()
            }
            ConflictsOut::Done { path, side, versions, apart: true, .. } => {
                let chosen = side.and_then(|side| versions.as_ref()?.of(side).text().map(str::to_string));
                self.apart(path, chosen, at)
            }
            ConflictsOut::Done { path, side: None, .. } => self.went(path, at),
            ConflictsOut::Done { path, side: Some(side), ours, versions, .. } => {
                let chosen = versions.as_ref().and_then(|v| v.of(side).text()).map(str::to_string);
                let zendo = versions.as_ref().and_then(|v| v.backup.text()).filter(|_| ours).map(str::to_string);
                self.chosen(path, chosen, zendo, at)
            }
        }
    }

    /// The choice of a backup that was there is on the disk (`chosen`: what the file holds); the
    /// text of zendo, which waited apart, goes into a new backup now, with its question, unless
    /// the file holds it (S74-14).
    fn apart(&mut self, path: PathBuf, chosen: Option<String>, at: core_shared::At) -> Vec<Out> {
        if let Some(chosen) = &chosen {
            self.library.update(LibraryMsg::HasText { path: path.clone(), body: chosen.as_str().into() }, at);
        }
        let latest = self.writes.text_of(&path).map(|(_, latest)| latest.to_string());
        match latest.filter(|latest| Some(latest) != chosen.as_ref()) {
            Some(latest) => {
                self.writes_update(WritesMsg::Hold { path: path.clone(), text: None, disk: chosen });
                self.keep_both(path, latest, true)
            }
            None => {
                self.writes_update(WritesMsg::Release { path, disk: None, write: false, text: None });
                Vec::new()
            }
        }
    }

    /// The backup of `path` went with no choice of this zendo: no choice of the text of zendo. The
    /// text that waits goes on no known base, so the runtime answers with the file, and a change
    /// that meets it is a new conflict (S74-2); with no text that waits, the file is read again.
    fn went(&mut self, path: PathBuf, at: core_shared::At) -> Vec<Out> {
        let outs = self.writes_update(WritesMsg::Unknown(path.clone()));
        match outs.into_iter().find_map(|out| if let WritesOut::Again { body, base } = out { Some((body, base)) } else { None }) {
            Some((body, base)) => vec![super::loads::write(self, path, body, (base, false, false))],
            None => self.library.update(LibraryMsg::Reload, at).into_iter().flat_map(|effect| said(self, effect)).collect(),
        }
    }

    /// No backup of `path` waits: the file holds the version that the user chose, `chosen`. The
    /// text that waits stays (S74-3): it goes on that file when it was made on it, or with its
    /// edits moved onto it; edits that meet the chosen version are a new conflict. `zendo`: the
    /// text of zendo in the backup, which the text that waits was made on; else the file.
    fn chosen(&mut self, path: PathBuf, chosen: Option<String>, zendo: Option<String>, at: core_shared::At) -> Vec<Out> {
        let waits = self.writes.text_of(&path).map(|(disk, latest)| (disk.map(str::to_string), latest.to_string()));
        // The words that the editor has and the autosave did not ask to write yet wait too (S74-17).
        let body = |text: &str| format!("{}\n", text.trim_end());
        let typed = self.writer.unsaved_of(&path).filter(|(saved, own)| saved != own).map(|(saved, own)| (body(&saved), body(&own)));
        let waits = match (waits, typed) {
            (Some((disk, latest)), Some((_, own))) if own != latest => Some((disk, own)),
            (None, Some((saved, own))) => Some((Some(saved), own)),
            (waits, _) => waits,
        };
        let Some(chosen) = chosen else { return self.no_text_chosen(path, waits.is_some(), at) };
        let Some((disk, latest)) = waits else { return self.take(path, chosen, at) };
        let base = zendo.or(disk);
        if latest == chosen || base.as_deref() == Some(latest.as_str()) {
            self.writes_update(WritesMsg::Release { path: path.clone(), disk: None, write: false, text: None });
            return self.take(path, chosen, at);
        }
        if base.as_deref() == Some(chosen.as_str()) {
            return self.write_on(path, latest, chosen, at);
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match base.and_then(|base| merge3::merge3(&base, &latest, &chosen)) {
            Some(merged) => {
                let mut said = self.take(path.clone(), merged.clone(), at);
                said.extend(self.write_on(path, merged, chosen, at));
                said.push(Out::Library(LibraryOut::Flash(format!("{name}: the edits since the question went onto the version that stays"))));
                said
            }
            None => {
                self.writes_update(WritesMsg::Hold { path: path.clone(), text: None, disk: Some(chosen) });
                let mut said = self.keep_both(path, latest, true);
                said.push(Out::Library(LibraryOut::Flash(format!("{name}: the edits since the question meet the version that stays: zendo keeps them in {name}~~ and asks again"))));
                said
            }
        }
    }

    /// The editors and the library take `text` as the text of the document.
    fn take(&mut self, path: PathBuf, text: String, at: core_shared::At) -> Vec<Out> {
        let own = text.trim_end_matches('\n').to_string();
        editor::update(&mut self.writer, editor::Msg::Take { path: path.clone(), text: own }, at);
        self.library.update(LibraryMsg::HasText { path, body: text.into() }, at);
        Vec::new()
    }

    /// Write `body` on the file that holds `base`.
    fn write_on(&mut self, path: PathBuf, body: String, base: String, at: core_shared::At) -> Vec<Out> {
        self.writes_update(WritesMsg::Release { path: path.clone(), disk: Some(base.clone()), write: true, text: Some(body.clone()) });
        let body = text_shared::Shared::from(body);
        self.library.update(LibraryMsg::HasText { path: path.clone(), body: body.clone() }, at);
        vec![super::loads::write(self, path, body, (Some(base.into()), false, false))]
    }

    /// The user kept a file with no text: the text that waits stays in the editor, not saved.
    fn no_text_chosen(&mut self, path: PathBuf, waited: bool, at: core_shared::At) -> Vec<Out> {
        self.writes_update(WritesMsg::Release { path: path.clone(), disk: None, write: false, text: None });
        let mut told: Vec<Out> = self.library.update(LibraryMsg::Reload, at).into_iter().flat_map(|effect| said(self, effect)).collect();
        if waited {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            editor::update(&mut self.writer, editor::Msg::NotWritten(path), at);
            told.push(Out::Library(LibraryOut::Flash(format!("{name}: the version that stays has no text: the text of zendo is only in the editor, not saved"))));
        }
        told
    }

    /// The newest load came: each editor that writes a document takes its change (WRITE-12), but
    /// where a write or a backup waits. A change that meets the text that the editor did not save
    /// keeps both: the text of zendo goes beside the file, and the writes wait (WRITE-18).
    fn loaded_into_editors(&mut self, at: core_shared::At) -> Vec<Out> {
        let docs = self.writer.written_docs().into_iter().filter(|path| !self.writes.waits(path) && !self.conflicts.holds(path));
        let changes: Vec<_> = docs.filter_map(|path| self.library.text_of(&path).map(|text| (path, text))).collect();
        let mut said = Vec::new();
        for (path, text) in changes {
            let meets = self.writer.unsaved_of(&path).filter(|(saved, own)| merge3::meet(saved, own, &text));
            match meets {
                Some((_, own)) => said.extend(self.keep_both(path, format!("{}\n", own.trim_end()), false)),
                None => drop(editor::update(&mut self.writer, editor::Msg::External { path, text }, at)),
            }
        }
        said
    }

    /// The text of zendo `own` meets the file `path`: it goes beside the file, and the writes of
    /// the file wait for the choice (WRITE-19, WRITE-26). `chosen`: the file holds the version
    /// that the user chose (S74-22).
    fn keep_both(&mut self, path: PathBuf, own: String, chosen: bool) -> Vec<Out> {
        let disk = self.library.body_of(&path).map(str::to_string);
        self.writes_update(WritesMsg::Hold { path: path.clone(), text: Some(own.clone()), disk });
        let outs = self.conflicts.update(ConflictsMsg::Keep { path, text: own, chosen });
        let said = |out| match out {
            ConflictsOut::Ask(r) => Some(Out::Do(Cmd::Conflicts(r))),
            // The `WritesMsg::Hold` above holds the writes of the file already, with the text of
            // zendo and what the disk has: the keep needs no second hold.
            ConflictsOut::Hold(_) => None,
            // A keep tells only the two above (`a_conflict_keeps_the_text_of_zendo_and_asks`).
            ConflictsOut::Done { .. }
            | ConflictsOut::Flash(_)
            | ConflictsOut::Unsaved(_)
            | ConflictsOut::Failed(_) => None,
        };
        outs.into_iter().filter_map(said).collect()
    }
}

#[cfg(test)]
#[path = "backups_tests.rs"]
mod tests;
