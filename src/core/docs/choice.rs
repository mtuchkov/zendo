//! The choice of a version of a backup: the file holds the version that the user chose, and the
//! text that waits goes on it, moves its edits onto it, or meets it (S74-3).
use super::{Docs, Out};
use crate::core::docs::editor;
use crate::core::docs::library::{Msg as LibraryMsg, Out as LibraryOut};
use crate::core::docs::writes::Msg as WritesMsg;
use crate::core::shared as core_shared;
use crate::text::{merge3, shared as text_shared};
use std::path::PathBuf;

/// No backup of `path` waits: the file holds the version that the user chose, `chosen`, and
/// `zendo` is the text of zendo in the backup (S74-3).
pub(super) fn chosen(
    docs: &mut Docs,
    path: PathBuf,
    chosen: Option<String>,
    zendo: Option<String>,
    at: core_shared::At,
) -> Vec<Out> {
    docs.chosen(path, chosen, zendo, at)
}

impl Docs {
    /// No backup of `path` waits: the file holds the version that the user chose, `chosen`. The
    /// text that waits stays (S74-3): it goes on that file when it was made on it, or with its
    /// edits moved onto it; edits that meet the chosen version are a new conflict. `zendo`: the
    /// text of zendo in the backup, which the text that waits was made on; else the file.
    fn chosen(
        &mut self,
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        at: core_shared::At,
    ) -> Vec<Out> {
        let waits = self
            .writes
            .text_of(&path)
            .map(|(disk, latest)| (disk.map(str::to_string), latest.to_string()));
        // The words that the editor has and the autosave did not ask to write yet wait too (S74-17).
        let body = |text: &str| format!("{}\n", text.trim_end());
        let typed = self
            .writer
            .unsaved_of(&path)
            .filter(|(saved, own)| saved != own)
            .map(|(saved, own)| (body(&saved), body(&own)));
        let waits = match (waits, typed) {
            (Some((disk, latest)), Some((_, own))) if own != latest => Some((disk, own)),
            (None, Some((saved, own))) => Some((Some(saved), own)),
            (waits, _) => waits,
        };
        let Some(chosen) = chosen else {
            return super::backups::no_text_chosen(self, path, waits.is_some(), at);
        };
        let Some((disk, latest)) = waits else {
            return self.take(path, chosen, at);
        };
        let base = zendo.or(disk);
        if latest == chosen || base.as_deref() == Some(latest.as_str()) {
            self.writes_update(WritesMsg::Release {
                path: path.clone(),
                disk: None,
                write: false,
                text: None,
            });
            return self.take(path, chosen, at);
        }
        if base.as_deref() == Some(chosen.as_str()) {
            return self.write_on(path, latest, chosen, at);
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match base.and_then(|base| merge3::merge3(&base, &latest, &chosen)) {
            Some(merged) => {
                let mut said = self.take(path.clone(), merged.clone(), at);
                said.extend(self.write_on(path, merged, chosen, at));
                said.push(Out::Library(LibraryOut::Flash(format!(
                    "{name}: the edits since the question went onto the version that stays"
                ))));
                said
            }
            None => {
                self.writes_update(WritesMsg::Hold {
                    path: path.clone(),
                    text: None,
                    disk: Some(chosen),
                });
                let mut said = super::backups::keep_chosen(self, path, latest);
                said.push(Out::Library(LibraryOut::Flash(format!("{name}: the edits since the question meet the version that stays: zendo keeps them in {name}~~ and asks again"))));
                said
            }
        }
    }

    /// The editors and the library take `text` as the text of the document.
    fn take(&mut self, path: PathBuf, text: String, at: core_shared::At) -> Vec<Out> {
        let own = text.trim_end_matches('\n').to_string();
        editor::update(
            &mut self.writer,
            editor::Msg::Take {
                path: path.clone(),
                text: own,
            },
            at,
        );
        self.library.update(
            LibraryMsg::HasText {
                path,
                body: text.into(),
            },
            at,
        );
        Vec::new()
    }

    /// Write `body` on the file that holds `base`.
    fn write_on(
        &mut self,
        path: PathBuf,
        body: String,
        base: String,
        at: core_shared::At,
    ) -> Vec<Out> {
        self.writes_update(WritesMsg::Release {
            path: path.clone(),
            disk: Some(base.clone()),
            write: true,
            text: Some(body.clone()),
        });
        let body = text_shared::Shared::from(body);
        self.library.update(
            LibraryMsg::HasText {
                path: path.clone(),
                body: body.clone(),
            },
            at,
        );
        vec![super::loads::write(
            self,
            path,
            body,
            (Some(base.into()), false, false),
        )]
    }
}
