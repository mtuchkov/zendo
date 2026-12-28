//! The save of the edits of the owner of a large document (DOC-31, WRITE-7, WRITE-34): the save
//! off the loop, its answer, the save that waited for a scan, and why the edits are in no file.
use std::ops::Range;

use super::{Cmd, Large, Out, Saved, Writing};
use crate::core::shared;

/// What the save of the draft did, as the write mode takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// The file holds these bytes.
    Written(super::Written),
    /// The file changed: nothing is written.
    Changed,
    /// The file changed: it keeps its bytes, and the edits sent are in `name~~` (DOC-38, DOC-43).
    Kept,
    /// The file changed, and the edits merged with it: the file holds these bytes (DOC-38).
    Merged(super::Written),
    /// A backup waits for the choice of the user: nothing is written (WRITE-26).
    Waits,
    /// The save failed: nothing is written, and one more try may write (WRITE-7).
    Failed,
}

impl Large {
    /// The save of the edits, off the loop, unless one runs, none is there, or they are a conflict.
    pub(super) fn save(&mut self) -> Vec<Out> {
        let (doc, path) = (self.doc, self.path.clone());
        let Some(writing) = self.writing.as_mut() else {
            return Vec::new();
        };
        let Some((ticket, draft)) = writing.start_save() else {
            return Vec::new();
        };
        // A copy that failed or met other bytes is asked again first, in the ordered lane, so that
        // the save can merge over it; not for the save of a conflict, whose file changed (DOC-40).
        let retry = (!writing.conflict()).then(|| writing.copy().retry(doc));
        let keep = retry.flatten().map(|(ticket, key)| {
            let (path, base) = (path.clone(), Box::new(draft.base().clone()));
            Out::Do(Cmd::Keep {
                doc,
                ticket,
                path,
                base,
                key,
            })
        });
        // The core names what the save does with a changed file: a merge over the copy of the
        // base, or with no copy the append rule (DOC-38, DOC-43, ADR 0053).
        let copy = writing.copy().for_save();
        let save = Out::Do(Cmd::Save {
            doc,
            ticket,
            path,
            draft,
            copy,
        });
        keep.into_iter().chain([save]).collect()
    }

    /// The answer of a save; `view`: the lines of the document that the view shows. A save that
    /// wrote the file, or that met a change of it, scans the file again: the draft starts over the
    /// file that it wrote, keeping the lines of the view until they are read; or the view shows
    /// the file on the disk, and the edits are a conflict (A6W-102), or are in `name~~` (DOC-31).
    pub(super) fn saved(
        &mut self,
        ticket: shared::Ticket,
        answer: &Result<Saved, String>,
        view: Range<usize>,
    ) -> Vec<Out> {
        let told = match answer {
            Ok(Saved::Written(written)) => Told::Written(written.clone()),
            Ok(Saved::Changed) => Told::Changed,
            Ok(Saved::Kept(_)) => Told::Kept,
            Ok(Saved::Merged(written)) => Told::Merged(written.clone()),
            Ok(Saved::Waits(_)) => Told::Waits,
            Err(_) => Told::Failed,
        };
        let changed = matches!(told, Told::Changed | Told::Kept | Told::Merged(_));
        // A save that wrote but could not renew the copy of the base says so (DOC-40).
        let uncopied = match answer {
            Ok(Saved::Written(written) | Saved::Merged(written)) => written.copy_failed.clone(),
            _ => None,
        };
        let snapshot: Vec<String> = self
            .rows(view.clone())
            .into_iter()
            .map_while(|row| match row {
                super::Row::Text(text) | super::Row::Cut(text) => Some(text),
                _ => None,
            })
            .collect();
        let Some(writing) = self.writing.as_mut() else {
            return Vec::new();
        };
        if !writing.saved(ticket, told, (view.start, snapshot)) && !changed {
            return Vec::new();
        }
        let mut outs = self.scan();
        outs.extend(uncopied.map(|error| self.no_renewal(&error)));
        outs
    }

    /// Why the edits are in no file, when they are: they cannot be saved over the file on the
    /// disk, the scan after their save failed, or their last save did not write (WRITE-34,
    /// A6W-180, A6W-190).
    pub fn in_no_file(&self) -> Option<&'static str> {
        let writing = self.writing.as_ref()?;
        if writing.waits_for_scan() && !self.scanning() && writing.lost_on_close() {
            return Some("zendo could not read the saved file again");
        }
        let edited = !writing.saving() && writing.draft().edits().edited();
        match (edited, writing.conflict(), writing.refused()) {
            (true, true, _) => Some("the file changed on the disk"),
            (true, false, Some(_)) => Some("their last save did not write"),
            _ => None,
        }
    }

    /// The last save failed, and one more try may write the edits (WRITE-7, A6W-202); or the save
    /// of a conflict may go again: after a failure, after a backup that waits (WRITE-26), or for
    /// keys typed during a save that merged or kept the edits (WRITE-18).
    pub fn retries(&self) -> bool {
        self.writing.as_ref().is_some_and(|writing| {
            let failed = writing.refused() == Some(true) && !writing.conflict();
            let tries = failed || (writing.conflict() && writing.recovers());
            tries && !writing.saving() && writing.draft().edits().edited()
        })
    }

    /// The backup that a save met is chosen: that save goes again now (WRITE-26).
    pub(super) fn backup_chosen(&mut self) -> Vec<Out> {
        if !self.writing.as_mut().is_some_and(Writing::chosen) {
            return Vec::new();
        }
        self.save()
    }

    /// After a scan ended: a save that was asked while one ran goes now.
    pub(super) fn save_due(&mut self) -> Vec<Out> {
        let due = self.writing.as_mut().is_some_and(Writing::take_due);
        if due { self.save() } else { Vec::new() }
    }
}
