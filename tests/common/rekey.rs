//! The key float in a test: an app with its config and keymap file in the repository, frames,
//! clicks and keys (docs/zendo/panes/key-change.md).
use super::{PathBuf, Terminal, TestBackend, repo};
use crate::common::waits::wait_until;
pub use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use zendo::core::app;
use zendo::keys;
pub use zendo::runtime::platform::Driver as App;

/// An app with its config in the repository, a keymap file with a comment, and the music question
/// answered.
pub fn app_with(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-18-a.md", "# A\n\n- one\n")]);
    let keymap = root.join("keymap.toml");
    fs::write(
        &keymap,
        "# my keys\n[global]\ntoggle_tree = [\"alt-b\", \"ctrl-shift-b\"]  # file tree\n",
    )
    .unwrap();
    let config = root.join("config.toml");
    fs::write(
        &config,
        format!(
            "music = false\ntips = false\nkeymap = \"{}\"\n",
            keymap.display()
        ),
    )
    .unwrap();
    // The start reads the config, as zendo does: the keymap, the music answered, no tips.
    let a = App::new(app::Config {
        user_config: config,
        ..super::config(&root)
    })
    .unwrap();
    (root, a)
}

pub fn frame(a: &mut App) -> Buffer {
    let mut term = Terminal::new(TestBackend::new(170, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

/// The first cell of `text` on the row `y`, or on any row.
pub fn find(buf: &Buffer, text: &str, y: Option<u16>) -> Option<(u16, u16)> {
    let rows = y.map_or(0..buf.area.height, |y| y..y + 1);
    rows.into_iter().find_map(|y| {
        let row: String = (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect();
        row.find(text).map(|i| (row[..i].chars().count() as u16, y))
    })
}

pub fn screen(buf: &Buffer) -> String {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
                + "\n"
        })
        .collect()
}

pub fn click(a: &mut App, (column, row): (u16, u16)) {
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

pub fn press(a: &mut App, code: KeyCode, m: KeyModifiers) {
    a.on_key(KeyEvent::new(code, m));
}

pub fn status_row(buf: &Buffer) -> u16 {
    let row = |y: u16| {
        (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect::<String>()
    };
    (0..buf.area.height)
        .rev()
        .find(|y| row(*y).starts_with("────"))
        .expect("the rule")
        + 1
}

/// Two clicks on `alt-b` in the status bar: the key float of `toggle_tree`.
pub fn open_float(a: &mut App) -> Buffer {
    let buf = frame(a);
    let at = find(&buf, "alt-b", Some(status_row(&buf))).expect("alt-b in the status bar");
    click(a, at);
    frame(a);
    click(a, at);
    frame(a)
}

/// The keys of the event of `k`.
pub fn mods(k: keys::Key) -> KeyModifiers {
    let mut m = KeyModifiers::NONE;
    m.set(KeyModifiers::CONTROL, k.ctrl);
    m.set(KeyModifiers::ALT, k.alt);
    m.set(KeyModifiers::SHIFT, k.shift);
    m
}

/// Tick the app and take the messages of the runtime until `done` holds, at most `WITHIN`; the
/// failure names `what`.
pub fn take_until(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    wait_until(what, || {
        a.tick();
        // The answer of the light model is a message of the runtime.
        a.take_messages();
        done(a)
    });
}
