//! The choice of a version of a backup: the file holds the version that the user chose, and the
//! text that waits goes on it, moves its edits onto it, or meets it (S74-3).
use super::writes::Msg as WritesMsg;
use super::writes::Writes;
use super::{Out, Storage};
use crate::text::shared as text_shared;
use std::path::PathBuf;

impl Storage {
    /// No backup of `path` waits: the file holds the version that the user chose, `chosen`. The
    /// text that waits stays (S74-3): it goes on that file when it was made on it, or with its
    /// edits moved onto it; edits that meet the chosen version are a new conflict. `zendo`: the
    /// text of zendo in the backup, which the text that waits was made on; else the file. `typed`:
    /// the text that the editors saved and their own text of `path`.
    fn chosen(
        &mut self,
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        typed: Option<(String, String)>,
    ) -> Vec<Out> {
        let waits = self
            .writes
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
            self.release(path.clone());
            return vec![Out::Take { path, text: chosen }];
        }
        if base.as_deref() == Some(chosen.as_str()) {
            return self.write_on(path, latest, chosen);
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match base.and_then(|base| Writes::onto(&base, &latest, &chosen)) {
            Some(merged) => {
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
            None => {
                self.writes_update(WritesMsg::Hold {
                    path: path.clone(),
                    text: None,
                    disk: Some(chosen),
                });
                vec![
                    Out::KeepBoth {
                        path,
                        own: latest,
                        chosen: true,
                    },
                    Out::Flash(format!(
                        "{name}: the edits since the question meet the version that stays: zendo keeps them in {name}~~ and asks again"
                    )),
                ]
            }
        }
    }

    /// The writes of `path` wait for no choice any more, and write nothing.
    fn release(&mut self, path: PathBuf) {
        self.writes_update(WritesMsg::Release {
            path,
            disk: None,
            write: false,
            text: None,
        });
    }

    /// The user kept a file `path` with no text: the documents load again; `waited`: a text of
    /// zendo waited for it, which stays in the editor, not saved.
    fn no_text_chosen(&mut self, path: PathBuf, waited: bool) -> Vec<Out> {
        self.release(path.clone());
        let mut told = vec![Out::Reload];
        if waited {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            told.push(Out::NotWritten(path));
            told.push(Out::Flash(format!("{name}: the version that stays has no text: the text of zendo is only in the editor, not saved")));
        }
        told
    }

    /// Write `body` on the file that holds `base`; the library takes it.
    fn write_on(&mut self, path: PathBuf, body: String, base: String) -> Vec<Out> {
        self.writes_update(WritesMsg::Release {
            path: path.clone(),
            disk: Some(base.clone()),
            write: true,
            text: Some(body.clone()),
        });
        let body = text_shared::Shared::from(body);
        vec![
            Out::HasText {
                path: path.clone(),
                body: body.clone(),
            },
            self.write(path, body, (Some(base.into()), false, false)),
        ]
    }
}

/// The file `path` holds the version that the user chose (S74-3).
pub(super) fn chosen(
    storage: &mut Storage,
    path: PathBuf,
    chosen: Option<String>,
    zendo: Option<String>,
    typed: Option<(String, String)>,
) -> Vec<Out> {
    storage.chosen(path, chosen, zendo, typed)
}
