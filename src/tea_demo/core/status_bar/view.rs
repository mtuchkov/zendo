//! The status bar on the screen: a notice while one shows, else the line of the parent.

use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line as Text, Span};
use ratatui::widgets::Widget;

use super::{Msg, Notice, StatusBar};
use crate::tea_demo::core::rng::Seed;
use crate::tea_demo::core::ui::Ui;

/// What the parent knows for the line: the state of the save from the store, the seed from the
/// board, the names of the keys from the keymap (KEYMAP-5), and the name of the backup from the
/// config. The bar copies none of it into its model.
pub struct Line<'a> {
    pub save: SaveState,
    pub seeding: bool,
    pub seed: Option<Seed>,
    pub new_seed_key: Option<&'a str>,
    pub quit_key: Option<&'a str>,
    pub backup: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    Loading,
    Saved,
    Saving,
    /// The last write failed (WRITE-3).
    Unsaved,
    Invalid,
    /// A backup waits, and no version is valid: no key writes over the two files (WRITE-27).
    Blocked,
    /// The first read failed: nothing is written until a read succeeds (WRITE-33).
    Unread,
    Conflict,
}

pub fn view(bar: &StatusBar, line: &Line, area: Rect, ui: &mut Ui<Msg>) {
    let (text, color) = bar.notice().map_or_else(|| line_text(line), notice_text);
    Text::from(Span::styled(text, Style::new().fg(color))).render(area, &mut ui.buffer);
}

fn notice_text(notice: &Notice) -> (String, Color) {
    match notice {
        Notice::WriteFailed(error) => (format!("save failed: {error}"), Color::Red),
        Notice::ReadFailed(error) => (format!("the state cannot be read: {error}"), Color::Red),
        Notice::Invalid(error) => (format!("the state file is not valid: {error}"), Color::Red),
        Notice::WatchFailed(error) => (
            format!("changes from outside are not seen: {error}"),
            Color::Yellow,
        ),
        Notice::Reloaded => (
            "the state file changed outside; the demo loaded it".to_owned(),
            Color::Gray,
        ),
    }
}

fn line_text(line: &Line) -> (String, Color) {
    match line.save {
        SaveState::Loading => ("loading…".to_owned(), Color::Gray),
        SaveState::Invalid => (
            format!(
                "the state file is not valid{}",
                hint(line.new_seed_key, "writes a new one")
            ),
            Color::Red,
        ),
        // FAIL-6: the failure names the backup and the next step, which only the user can do.
        SaveState::Blocked => (
            format!(
                "no valid state file or backup · repair or remove {}, then restart",
                line.backup
            ),
            Color::Red,
        ),
        SaveState::Unread => (
            "the state was not read · nothing is saved · restart to try again".to_owned(),
            Color::Red,
        ),
        SaveState::Unsaved => (
            "not saved · the next change tries again".to_owned(),
            Color::Red,
        ),
        SaveState::Conflict => ("the state file changed outside".to_owned(), Color::Yellow),
        SaveState::Saving | SaveState::Saved => (ready_text(line), Color::Gray),
    }
}

fn ready_text(line: &Line) -> String {
    let save = if line.seeding {
        "new seed…"
    } else if line.save == SaveState::Saving {
        "saving…"
    } else {
        "saved"
    };
    let (new_seed, quit) = (
        hint(line.new_seed_key, "new seed"),
        hint(line.quit_key, "quit"),
    );
    match line.seed {
        Some(seed) => format!(
            "seed {:016x} · {save} · click a rectangle{new_seed}{quit}",
            seed.0
        ),
        None => save.to_owned(),
    }
}

/// One more part of the line for an action, when the keymap has a key for it.
fn hint(key: Option<&str>, action: &str) -> String {
    key.map(|key| format!(" · [{key}] {action}"))
        .unwrap_or_default()
}
