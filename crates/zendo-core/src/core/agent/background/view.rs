//! The view of the background processes (VIEW-1): the background line above the chat input, with
//! a `×` to stop each process, and under `⏷` the list of all of them above the line
//! (docs/zendo/background.md: BG-1, BG-3; docs/zendo/background-line.md: BG-8, BG-11, BG-12).
use super::{Background, Bg};
use crate::core::shared::procs;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use std::time::{Duration, Instant};

/// The time since `from`, at `at`.
pub(super) fn since(at: Instant, from: Instant) -> Duration {
    at.saturating_duration_since(from)
}

/// How long a process ran, as a line says it: `40 s`, `14 min`.
pub fn ran(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 {
        format!("{s} s")
    } else {
        format!("{} min", s / 60)
    }
}

/// For each process: the column of its name, of its `×`, after its `×`, and its process group.
type Spots = Vec<(usize, usize, usize, u32)>;

/// A place of the mouse that the draw leaves: the area of a name or of its `×`, the process
/// group, and whether it is the `×`.
type Button = (Rect, u32, bool);

/// The most rows of the open list (BG-11).
const LIST_ROWS: usize = 8;
/// A name after the first one shows only with room for this many characters.
const MIN_NAME: usize = 8;

impl Background {
    pub fn list(&self) -> &Vec<Bg> {
        &self.list
    }

    pub fn open(&self) -> bool {
        self.open
    }

    /// The background processes of the thread `key`.
    pub fn of<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Bg> + 'a {
        self.list.iter().filter(move |b| b.key == key)
    }

    /// The process groups of the list, which the scans look for (BG-1, BG-13).
    pub fn pgids(&self) -> Vec<u32> {
        self.list.iter().map(|b| b.pgid).collect()
    }

    /// The count of the background processes of the thread `key` (BG-6).
    pub fn count(&self, key: &str) -> usize {
        self.of(key).count()
    }

    /// The rows of the background area of the thread `key`: the line, and the list while it is
    /// open.
    pub fn height(&self, key: &str) -> u16 {
        match self.of(key).count() {
            0 => 0,
            n if self.open => 1 + n.min(LIST_ROWS) as u16,
            _ => 1,
        }
    }

    /// Draw the line of the thread `key` in the last row of `area`, and the open list above it, at
    /// `now`. It gives the places for the mouse: the mark, which opens or closes the list, and the
    /// names and the `×`.
    pub fn draw(
        &self,
        f: &mut Frame,
        area: Rect,
        style: Style,
        key: &str,
        now: Instant,
    ) -> (Option<Rect>, Vec<Button>) {
        let w = area.width as usize;
        let Some(first) = self.line(key, w, now).filter(|_| area.height > 0) else {
            return (None, Vec::new());
        };
        let head = head(self.open, self.of(key).count()).chars().count();
        let toggle = Rect {
            y: area.bottom() - 1,
            width: head as u16,
            height: 1,
            ..area
        };
        // The list above the line: the area grows upward, so the line, and its mark, stay in
        // their place under the pointer (BG-11).
        let list = if self.open {
            self.rows(key, w, now)
        } else {
            Vec::new()
        };
        let all: Vec<(String, Spots)> = list.into_iter().chain([first]).collect();
        let skip = all.len().saturating_sub(area.height as usize);
        let top = area.bottom() - (all.len() - skip) as u16;
        let mut buttons = Vec::new();
        for (y, (text, spots)) in all.into_iter().skip(skip).enumerate() {
            let row = Rect {
                y: top + y as u16,
                height: 1,
                ..area
            };
            f.render_widget(Paragraph::new(Line::styled(text, style)), row);
            let at = |a: usize, b: usize| Rect {
                x: row.x + a as u16,
                width: (b - a) as u16,
                ..row
            };
            for (name, x, end, pgid) in spots {
                buttons.extend([(at(name, x), pgid, false), (at(x, end), pgid, true)]);
            }
        }
        (Some(toggle), buttons)
    }

    /// The text of the line and the places of its processes; the processes without room show as
    /// `+N` at the end (BG-1, BG-12). While the list is open, the line shows only its head.
    fn line(&self, key: &str, w: usize, now: Instant) -> Option<(String, Spots)> {
        let list: Vec<&Bg> = self.of(key).collect();
        if list.is_empty() {
            return None;
        }
        let n = list.len();
        let mut s = head(self.open, n);
        let mut spots = Vec::new();
        if self.open {
            return Some((s, spots));
        }
        // Each name gets an equal share while all fit; else the first names take the room.
        let share = w.saturating_sub(s.chars().count()) / n;
        for (i, b) in list.iter().enumerate() {
            let time = ran(since(now, b.started));
            let more = if i + 1 < n {
                format!(" · +{}", n - i - 1).chars().count()
            } else {
                0
            };
            // ` · `, the spaces around the time, and `×`.
            let fixed = 3 + 1 + time.len() + 1 + 1;
            let full = procs::short(&b.label);
            let room = w.saturating_sub(s.chars().count() + fixed + more);
            // The first process shows also in a narrow line, cut short; the next ones only with
            // room.
            let least = if i == 0 { 4 } else { MIN_NAME };
            if room < least.min(full.chars().count()).max(1) {
                s.push_str(&format!(" · +{}", n - i));
                break;
            }
            let cap = if share >= fixed + MIN_NAME {
                share - fixed
            } else {
                room
            };
            s.push_str(" · ");
            push_item(
                &mut s,
                &mut spots,
                &cut(&full, room.min(cap)),
                &time,
                b.pgid,
            );
        }
        Some((s, spots))
    }

    /// The rows of the open list: for each process its whole command, its time and `×` (BG-11).
    fn rows(&self, key: &str, w: usize, now: Instant) -> Vec<(String, Spots)> {
        let row = |b: &Bg| {
            let time = ran(since(now, b.started));
            let name = cut(&b.label, w.saturating_sub(2 + 1 + time.len() + 2).max(1));
            let (mut s, mut spots) = ("  ".to_string(), Vec::new());
            push_item(&mut s, &mut spots, &name, &time, b.pgid);
            (s, spots)
        };
        self.of(key).take(LIST_ROWS).map(row).collect()
    }
}

fn cut(s: &str, room: usize) -> String {
    if s.chars().count() > room {
        s.chars()
            .take(room.saturating_sub(1))
            .chain(['…'])
            .collect()
    } else {
        s.to_string()
    }
}

/// Add `name time ×` to `s`, and its places to `spots`.
fn push_item(s: &mut String, spots: &mut Spots, name: &str, time: &str, pgid: u32) {
    let at = s.chars().count();
    s.push_str(&format!("{name} {time} "));
    let x = s.chars().count();
    s.push('×');
    spots.push((at, x, x + 1, pgid));
}

/// The head of the line: the mark, which opens or closes the list, and the number.
fn head(open: bool, n: usize) -> String {
    format!("{} {n} running", if open { '⏷' } else { '⏵' })
}
