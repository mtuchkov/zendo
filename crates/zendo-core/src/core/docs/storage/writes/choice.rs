//! The choice of a version of a backup, in the writes (S74-3): the file holds the version that the
//! user chose, and the text that waits goes on it, moves its edits onto it, or meets it. The
//! writes decide with the text that waits; the editors and the library take what they tell.
use super::{Out, Writes};
use crate::text::shared::Shared;
use std::path::{Path, PathBuf};

impl Writes {
    /// No backup of `path` waits: the file holds the version that the user chose, `chosen`. The
    /// text that waits stays (S74-3): it goes on that file when it was made on it, or with its
    /// edits moved onto it; edits that meet the chosen version are a new conflict. `zendo`: the
    /// text of zendo in the backup, which the text that waits was made on; else the file. `typed`:
    /// the text that the editors saved and their own text of `path`.
    pub(super) fn chosen(
        &mut self,
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        typed: Option<(String, String)>,
    ) -> Vec<Out> {
        let waits = self
            .text_of(&path)
            .map(|(disk, latest)| (disk.map(str::to_string), latest.to_string()));
        // The words that the editor has and the autosave did not ask to write yet wait too (S74-17).
        let body = |text: &str| format!("{}\n", text.trim_end());
        let typed = typed
            .filter(|(saved, own)| saved != own)
            .map(|(saved, own)| (body(&saved), body(&own)));
        let waits = match (waits, typed) {
            (Some((disk, latest)), Some((_, own))) if own != latest => Some((disk, own)),
            (None, Some((saved, own))) => Some((Some(saved), own)),
            (waits, _) => waits,
        };
        let Some(chosen) = chosen else {
            return self.no_text_chosen(path, waits.is_some());
        };
        let Some((disk, latest)) = waits else {
            return vec![Out::Take { path, text: chosen }];
        };
        let base = zendo.or(disk);
        if latest == chosen || base.as_deref() == Some(latest.as_str()) {
            drop(self.release(&path, None, false, None));
            return vec![Out::Take { path, text: chosen }];
        }
        if base.as_deref() == Some(chosen.as_str()) {
            return self.write_on(path, latest, chosen);
        }
        match base.and_then(|base| Writes::onto(&base, &latest, &chosen)) {
            Some(merged) => self.merged(path, merged, chosen),
            None => self.meets_chosen(path, latest, chosen),
        }
    }

    /// The edits since the question went onto the chosen version `chosen`, as `merged`: the
    /// editors take it, and it goes on the chosen file.
    fn merged(&mut self, path: PathBuf, merged: String, chosen: String) -> Vec<Out> {
        let name = Self::name_of(&path);
        let mut said = vec![Out::Take {
            path: path.clone(),
            text: merged.clone(),
        }];
        said.extend(self.write_on(path, merged, chosen));
        said.push(Out::Flash(format!(
            "{name}: the edits since the question went onto the version that stays"
        )));
        said
    }

    /// The edits `latest` meet the chosen version `chosen`: they wait, held on the chosen file,
    /// for a new backup and its question.
    fn meets_chosen(&mut self, path: PathBuf, latest: String, chosen: String) -> Vec<Out> {
        let name = Self::name_of(&path);
        self.hold(path.clone(), None, Some(chosen));
        vec![
            Out::KeepBoth { path, own: latest },
            Out::Flash(format!(
                "{name}: the edits since the question meet the version that stays: zendo keeps them in {name}~~ and asks again"
            )),
        ]
    }

    /// The user kept a file `path` with no text: the documents load again; `waited`: a text of
    /// zendo waited for it, which stays in the editor, not saved.
    fn no_text_chosen(&mut self, path: PathBuf, waited: bool) -> Vec<Out> {
        drop(self.release(&path, None, false, None));
        let mut told = vec![Out::Reload];
        if waited {
            let name = Self::name_of(&path);
            told.push(Out::NotWritten(path));
            told.push(Out::Flash(format!("{name}: the version that stays has no text: the text of zendo is only in the editor, not saved")));
        }
        told
    }

    /// Write `body` on the file that holds `base`; the library takes it. The parent sends the
    /// write as each write, which the writes count (S76-25).
    fn write_on(&mut self, path: PathBuf, body: String, base: String) -> Vec<Out> {
        drop(self.release(&path, Some(base.clone()), true, Some(body.clone())));
        let body = Shared::from(body);
        vec![
            Out::HasText {
                path,
                body: body.clone(),
            },
            Out::Again {
                body,
                base: Some(base.into()),
            },
        ]
    }

    /// The name of the file `path`, for the words of the status line.
    fn name_of(path: &Path) -> String {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}
