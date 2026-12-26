//! What the runtime found at a file and its backup, or did with them: the two files, a choice
//! on the disk, a failure (WRITE-23, WRITE-27, WRITE-29, S74-1, S74-14).
use super::{
    BaseHash, Cmd, Conflicts, Found, Out, PathBuf, Side, Versions, lost, name, no_text_failure,
};
use std::mem;

impl Conflicts {
    pub(super) fn found(&mut self, path: PathBuf, found: Found) -> Vec<Out> {
        if found != Found::Busy {
            self.asked.remove(&path);
        }
        match found {
            Found::Busy => Vec::new(),
            Found::None => self.done(path, None),
            Found::Chosen(side) => self.done(path, Some(side)),
            Found::Failed(why) => self.failed(path, &why),
            Found::Both(versions) => self.both(path, versions),
        }
    }

    /// The two files as they are: the question shows, also again after a choice that met other
    /// files (WRITE-29). With no text in either, a failure shows (WRITE-27); two equal files lose
    /// nothing, and the backup goes with no question.
    fn both(&mut self, path: PathBuf, versions: Versions) -> Vec<Out> {
        let name = name(&path);
        let waiting = self.waiting.entry(path.clone()).or_default();
        waiting.later &= waiting.chosen.is_none();
        // Other versions are a new question: what Claude said about the old ones goes (WRITE-20).
        if waiting.versions.as_ref() != Some(&versions) {
            waiting.explain = None;
        }
        waiting.chosen = None;
        (waiting.lost, waiting.scroll) = (
            lost(
                versions.file.text().unwrap_or(""),
                versions.backup.text().unwrap_or(""),
            ),
            0,
        );
        let mut outs = vec![Out::Hold {
            path: path.clone(),
            zendo: None,
        }];
        // A keep that met a backup that was there, or a backup of zendo that changed by hand
        // since: that backup is no text of zendo (S74-14, S74-22).
        let same = waiting
            .kept
            .as_ref()
            .is_some_and(|kept| versions.backup.hash().as_ref() == Some(kept));
        waiting.kept_seen |= waiting.ours && same;
        if waiting.ours && waiting.kept.is_some() && !same {
            (waiting.ours, waiting.apart, waiting.changed) = (false, true, waiting.kept_seen);
            let was = if waiting.changed {
                "changed since zendo wrote it"
            } else {
                "was there before"
            };
            let asks = if versions.file == versions.backup {
                String::new()
            } else {
                " zendo asks about it first;".to_string()
            };
            // The hold of the writes marks the text of zendo as not saved (`Docs`, S74-20).
            outs.push(Out::Flash(format!("{name}~~ {was}:{asks} the text of zendo stays in the editor, not saved, and goes into a new {name}~~ after the choice")));
        }
        if !versions.file.valid() && !versions.backup.valid() {
            outs.push(Out::Flash(no_text_failure(&name)));
        } else if versions.file == versions.backup {
            waiting.chosen = Some(Side::File);
            outs.push(Out::Ask(Cmd::Choose {
                path,
                keep: Side::File,
                file: versions.file.hash(),
                backup: versions.backup.hash(),
            }));
        }
        waiting.versions = Some(versions);
        outs
    }

    /// No backup of `path` waits: the choice `side` is on the disk, or the backup went.
    fn done(&mut self, path: PathBuf, side: Option<Side>) -> Vec<Out> {
        let Some(waiting) = self.waiting.remove(&path) else {
            return Vec::new();
        };
        vec![Out::Done {
            path,
            side,
            ours: waiting.ours,
            versions: waiting.versions,
            apart: waiting.apart,
        }]
    }

    /// The runtime failed. A keep that failed leaves the text of zendo in the editor alone: it is
    /// not saved, and the next write tries the keep again (S74-1). Else the question stays.
    fn failed(&mut self, path: PathBuf, why: &str) -> Vec<Out> {
        let mut outs = self.failure(&path, why);
        outs.push(Out::Failed { path, zendo: None });
        outs
    }

    fn failure(&mut self, path: &PathBuf, why: &str) -> Vec<Out> {
        let name = name(path);
        let Some(waiting) = self.waiting.get_mut(path) else {
            return vec![Out::Flash(format!("{name}: {why}"))];
        };
        waiting.chosen = None;
        if !(waiting.ours && waiting.versions.is_none()) {
            return vec![Out::Flash(format!("{name}: {why}"))];
        }
        waiting.failed = true;
        vec![
            Out::Flash(format!(
                "{name}: zendo could not keep its text in {name}~~ ({why}): the text is only in the editor, not saved; the next save tries again"
            )),
            Out::Unsaved(path.clone()),
        ]
    }

    /// A write of `text` waits for the choice: the question comes again, and `name~~` keeps its
    /// text (WRITE-26); a keep that failed goes again with `text` (S74-1); with no valid version,
    /// the failure shows again (S74-10).
    pub(super) fn again(&mut self, path: PathBuf, text: String) -> Vec<Out> {
        let Some(waiting) = self.waiting.get_mut(&path) else {
            return Vec::new();
        };
        waiting.later = false;
        if mem::take(&mut waiting.failed) {
            // The keep goes again with a later text: that text is the text of zendo (S74-21).
            waiting.kept = Some(BaseHash::of(&text));
            return vec![Out::Ask(Cmd::Keep { path, text })];
        }
        let no_text = waiting
            .versions
            .as_ref()
            .is_some_and(|v| !v.file.valid() && !v.backup.valid());
        if no_text {
            vec![Out::Flash(no_text_failure(&name(&path)))]
        } else {
            Vec::new()
        }
    }
}
