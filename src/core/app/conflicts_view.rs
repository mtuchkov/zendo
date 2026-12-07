//! What the question of a backup shows: its words, and the list of the changes of the backup that
//! the file loses, with the first row that shows (WRITE-20).
use super::{Conflicts, Out, Row, Waiting, name, question, rows};
use std::path::Path;

impl Conflicts {
    /// The backup whose question shows.
    fn asking(&self) -> Option<(&std::path::PathBuf, &Waiting)> {
        let asks = |w: &&Waiting| !w.later && w.chosen.is_none() && w.versions.as_ref().is_some_and(|v| v.file.text().is_some() || v.backup.text().is_some());
        self.waiting.iter().find(|(_, waiting)| asks(waiting))
    }

    /// The file whose question shows, and the words of the question: none while no backup waits
    /// for a choice of the user.
    pub fn shown(&self) -> Option<(&Path, String)> {
        let (path, waiting) = self.asking()?;
        Some((path, question(&name(path), waiting)))
    }

    /// The text of zendo that the backup of `path` holds: none for a backup that is not of zendo
    /// or not there yet (S74-20).
    pub fn text_of_zendo(&self, path: &Path) -> Option<&str> {
        let waiting = self.waiting.get(path).filter(|w| w.ours && !w.apart)?;
        waiting.versions.as_ref()?.backup.text()
    }

    /// The rows of the list of the changes of the question that shows (WRITE-20).
    pub fn lost_rows(&self) -> Option<Vec<(Row, String)>> {
        self.asking().map(|(_, waiting)| rows(&waiting.lost))
    }

    /// The first row of the list that shows.
    pub fn lost_scroll(&self) -> usize {
        self.asking().map_or(0, |(_, waiting)| waiting.scroll)
    }

    /// The list moves by `by` rows, within its rows.
    pub(super) fn scroll(&mut self, by: isize) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else { return Vec::new() };
        let waiting = self.waiting.get_mut(&path).expect("the question that shows");
        let last = rows(&waiting.lost).len().saturating_sub(1);
        waiting.scroll = waiting.scroll.saturating_add_signed(by).min(last);
        Vec::new()
    }
}
