//! The backups that wait, in the storage group (chapter 14 of the zendo book): a change from
//! outside that meets the text of zendo keeps both (WRITE-18, WRITE-19), the writes of a file whose
//! backup waits wait too (WRITE-26), and the choice of the user goes to the writes, and through the
//! docs group to the editors and the library (WRITE-29).
use super::conflicts::{Msg as ConflictsMsg, Out as ConflictsOut};
use super::msg::Loaded;
use super::writes::{Msg as WritesMsg, Out as WritesOut, Writes};
use super::{Out, Storage};
use std::path::PathBuf;

impl Storage {
    /// A message of the backups; what they tell goes on here.
    fn conflicts_msg(&mut self, msg: ConflictsMsg) -> Vec<Out> {
        let outs = self.conflicts.update(msg);
        outs.into_iter()
            .flat_map(|out| self.conflict_said(out))
            .collect()
    }

    fn conflict_said(&mut self, out: ConflictsOut) -> Vec<Out> {
        match out {
            ConflictsOut::Ask(r) => vec![Out::Ask(r)],
            ConflictsOut::Hold(path) => self.hold(path),
            ConflictsOut::Flash(text) => vec![Out::Flash(text)],
            // A command of the backup failed for a text in no file that kept a quit once: the root
            // keeps the words of the quit (WRITE-7, S74-26).
            ConflictsOut::Failed(path) => (self.writes.stopped_for(&path)
                && self.texts_in_no_file().contains(&path))
            .then_some(Out::BackupFailed(path))
            .into_iter()
            .collect(),
            ConflictsOut::Unsaved(path) => vec![Out::NotWritten(path)],
            ConflictsOut::Done {
                path,
                side,
                versions,
                apart: true,
                ..
            } => {
                let chosen =
                    side.and_then(|side| versions.as_ref()?.of(side).text().map(str::to_string));
                self.apart(path, chosen)
            }
            ConflictsOut::Done {
                path, side: None, ..
            } => self.went(path),
            ConflictsOut::Done {
                path,
                side: Some(side),
                ours,
                versions,
                ..
            } => {
                let chosen = versions
                    .as_ref()
                    .and_then(|v| v.of(side).text())
                    .map(str::to_string);
                let zendo = versions
                    .as_ref()
                    .and_then(|v| v.backup.text())
                    .filter(|_| ours)
                    .map(str::to_string);
                vec![Out::Chose {
                    path,
                    chosen,
                    zendo,
                }]
            }
        }
    }

    /// A backup of `path` holds its writes. A text of zendo that waits and that no file holds is
    /// not saved (WRITE-3, S74-20).
    fn hold(&mut self, path: PathBuf) -> Vec<Out> {
        self.writes_update(WritesMsg::Hold {
            path: path.clone(),
            text: None,
            disk: None,
        });
        let lost = self
            .writes
            .text_of(&path)
            .is_some_and(|(_, latest)| self.conflicts.text_of_zendo(&path) != Some(latest));
        lost.then_some(Out::NotWritten(path)).into_iter().collect()
    }

    /// The choice of a backup that was there is on the disk (`chosen`: what the file holds, which
    /// the library takes); the text of zendo, which waited apart, goes into a new backup now, with
    /// its question, unless the file holds it (S74-14).
    fn apart(&mut self, path: PathBuf, chosen: Option<String>) -> Vec<Out> {
        let mut said: Vec<Out> = chosen
            .iter()
            .map(|chosen| Out::HasText {
                path: path.clone(),
                body: chosen.as_str().into(),
            })
            .collect();
        let latest = self
            .writes
            .text_of(&path)
            .map(|(_, latest)| latest.to_string());
        match latest.filter(|latest| Some(latest) != chosen.as_ref()) {
            Some(latest) => {
                self.writes_update(WritesMsg::Hold {
                    path: path.clone(),
                    text: None,
                    disk: chosen,
                });
                said.push(Out::KeepBoth {
                    path,
                    own: latest,
                    chosen: true,
                });
            }
            None => drop(self.writes_update(WritesMsg::Release {
                path,
                disk: None,
                write: false,
                text: None,
            })),
        }
        said
    }

    /// The backup of `path` went with no choice of this zendo: no choice of the text of zendo. The
    /// text that waits goes on no known base, so the runtime answers with the file, and a change
    /// that meets it is a new conflict (S74-2); with no text that waits, the file is read again.
    fn went(&mut self, path: PathBuf) -> Vec<Out> {
        let outs = self.writes_update(WritesMsg::Unknown(path.clone()));
        match outs.into_iter().find_map(|out| {
            if let WritesOut::Again { body, base } = out {
                Some((body, base))
            } else {
                None
            }
        }) {
            Some((body, base)) => vec![self.write(path, body, (base, false, false))],
            None => vec![Out::Reload],
        }
    }

    /// The newest load came: each editor that writes a document takes its change (WRITE-12), but
    /// where a write or a backup waits. A change that meets the text that the editor did not save
    /// keeps both: the text of zendo goes beside the file, and the writes wait (WRITE-18).
    fn loaded(&mut self, docs: Vec<Loaded>) -> Vec<Out> {
        let docs: Vec<Loaded> = docs
            .into_iter()
            .filter(|doc| self.settled(&doc.path))
            .collect();
        let mut said = Vec::new();
        for doc in docs {
            let Loaded {
                path,
                text,
                unsaved,
                disk,
            } = doc;
            match unsaved.filter(|(saved, own)| Writes::meets(saved, own, &text)) {
                Some((_, own)) => {
                    let own = format!("{}\n", own.trim_end());
                    said.extend(self.keep(path, own, false, disk));
                }
                None => said.push(Out::External { path, text }),
            }
        }
        said
    }

    /// The text of zendo `own` meets the file `path`, whose text is `disk`: it goes beside the
    /// file, and the writes of the file wait for the choice (WRITE-19, WRITE-26). `chosen`: the
    /// file holds the version that the user chose (S74-22).
    fn keep(&mut self, path: PathBuf, own: String, chosen: bool, disk: Option<String>) -> Vec<Out> {
        self.writes_update(WritesMsg::Hold {
            path: path.clone(),
            text: Some(own.clone()),
            disk,
        });
        let outs = self.conflicts.update(ConflictsMsg::Keep {
            path,
            text: own,
            chosen,
        });
        let said = |out| match out {
            ConflictsOut::Ask(r) => Some(Out::Ask(r)),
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

/// A message of the backups; what they tell goes on (WRITE-23).
pub(super) fn conflicts_msg(storage: &mut Storage, msg: ConflictsMsg) -> Vec<Out> {
    storage.conflicts_msg(msg)
}

/// The text of zendo `own` goes beside the file `path` (WRITE-19).
pub(super) fn keep(
    storage: &mut Storage,
    path: PathBuf,
    own: String,
    chosen: bool,
    disk: Option<String>,
) -> Vec<Out> {
    storage.keep(path, own, chosen, disk)
}

/// The newest load came: the editors take the changes, or keep both versions (WRITE-12, WRITE-18).
pub(super) fn loaded(storage: &mut Storage, docs: Vec<Loaded>) -> Vec<Out> {
    storage.loaded(docs)
}
