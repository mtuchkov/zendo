//! What the question of a backup shows: its words, and the list of the changes of the backup that
//! the file loses, with the first row that shows (WRITE-20).
use super::{Conflicts, Out, Row, Waiting, name, question, rows};
use std::path::{Path, PathBuf};

/// What the question of a backup that waits shows on the screen (VIEW-1): the name of its file,
/// its words, the list of the changes that the file loses with the first row that shows, what the
/// agent says about them, and whether its button asks (WRITE-18 to WRITE-20). It is empty while no
/// question shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub shows: bool,
    pub name: String,
    pub words: String,
    pub rows: Vec<(Row, String)>,
    pub scroll: usize,
    pub explanation: Option<String>,
    pub can_explain: bool,
}

impl Conflicts {
    /// What the question that shows draws.
    pub fn view(&self) -> View {
        let Some((path, words)) = self.shown() else {
            return View::default();
        };
        let (rows, scroll) = (self.lost_rows().unwrap_or_default(), self.lost_scroll());
        View {
            shows: true,
            name: name(path),
            words,
            rows,
            scroll,
            explanation: self.explanation(),
            can_explain: self.can_explain(),
        }
    }

    /// The backup whose question shows.
    pub(super) fn asking(&self) -> Option<(&PathBuf, &Waiting)> {
        let asks = |w: &&Waiting| {
            !w.later
                && w.chosen.is_none()
                && w.versions
                    .as_ref()
                    .is_some_and(|v| v.file.valid() || v.backup.valid())
        };
        self.waiting.iter().find(|(_, waiting)| asks(waiting))
    }

    /// The file whose question shows, and the words of the question: none while no backup waits
    /// for a choice of the user.
    pub(super) fn shown(&self) -> Option<(&Path, String)> {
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
    pub(super) fn lost_rows(&self) -> Option<Vec<(Row, String)>> {
        self.asking().map(|(_, waiting)| rows(&waiting.lost))
    }

    /// The first row of the list that shows.
    pub(super) fn lost_scroll(&self) -> usize {
        self.asking().map_or(0, |(_, waiting)| waiting.scroll)
    }

    /// The list moves by `by` rows, no further than its last window in `room` rows (S77-1).
    pub(super) fn scroll(&mut self, by: isize, room: usize) -> Vec<Out> {
        let Some(path) = self.asking().map(|(path, _)| path.clone()) else {
            return Vec::new();
        };
        let waiting = self
            .waiting
            .get_mut(&path)
            .expect("the question that shows");
        let last = last_scroll(rows(&waiting.lost).len(), room);
        waiting.scroll = waiting.scroll.min(last).saturating_add_signed(by).min(last);
        Vec::new()
    }

    /// The list moves by a page: down, by the rows of the list that show now; up, by the rows of
    /// the window that it reaches, which has a row of more above and below, so that it ends right
    /// above the first row that showed (S77-9).
    pub(super) fn page(&mut self, up: bool, room: usize) -> Vec<Out> {
        let shown = self.asking().map_or(0, |(_, waiting)| {
            window(rows(&waiting.lost).len(), room, waiting.scroll).len
        });
        let page = (if up { room.saturating_sub(2) } else { shown }).max(1) as isize;
        self.scroll(if up { -page } else { page }, room)
    }
}

/// The part of a list that shows in its rows: the first row and the number of rows that show,
/// and whether a row of more shows above them and below them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub start: usize,
    pub len: usize,
    pub above: bool,
    pub below: bool,
}

/// The part of a list of `n` rows that shows in `room` rows from the scroll `scroll` (S77-2): the
/// rows of more take rows of their own, and a row of the list shows in each room of a row or more.
pub fn window(n: usize, room: usize, scroll: usize) -> Window {
    if n <= room {
        return Window {
            start: 0,
            len: n,
            above: false,
            below: false,
        };
    }
    let start = scroll.min(last_scroll(n, room));
    let above = start > 0 && room >= 2;
    let rest = room - usize::from(above);
    let below = start + rest < n && rest >= 2;
    Window {
        start,
        len: rest - usize::from(below),
        above,
        below,
    }
}

/// The last scroll of a list of `n` rows in `room` rows: its last row shows, under the row of
/// more above (S77-1).
pub fn last_scroll(n: usize, room: usize) -> usize {
    if n <= room {
        0
    } else {
        n - room.saturating_sub(1).max(1)
    }
}
