//! A model for the tests of the root: started from a saved state, as the runtime would start it.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};

use super::{Cmd, Config, Model, Msg, init, update};
use crate::tea_demo::core::board::{self, TileId, test_board};
use crate::tea_demo::core::file::{FileText, Hash, Stored};
use crate::tea_demo::core::keymap::{Action, Binding, Chord, Keymap, Panel};
use crate::tea_demo::core::store;

pub const BIG: Size = Size::new(200, 100);
pub const BACKUP: &str = "state.toml~";

fn binding(c: char, mods: KeyModifiers, action: Action, label: &str) -> Binding {
    Binding {
        chord: Chord {
            code: KeyCode::Char(c),
            mods,
        },
        action,
        label: label.to_owned(),
    }
}

/// The keys of these tests. They are data here as in the runtime: the core knows neither table.
pub fn keymap() -> Keymap {
    let plain = |c: char, action| binding(c, KeyModifiers::NONE, action, &c.to_string());
    Keymap {
        global: vec![binding('c', KeyModifiers::CONTROL, Action::Quit, "ctrl-c")],
        panels: vec![
            (Panel::Board, plain('q', Action::Quit)),
            (Panel::Board, plain('n', Action::NewSeed)),
            (Panel::Conflict, plain('k', Action::KeepMine)),
            (Panel::Conflict, plain('t', Action::TakeDisk)),
        ],
    }
}

pub fn key(c: char) -> Msg {
    Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

/// A click on the tile `id`, as the hit map would send it.
pub fn click(id: u8) -> Msg {
    Msg::Board(board::Msg::Tile {
        id: TileId(id),
        msg: board::tile::Msg::Clicked {
            at: Position::new(1, 1),
        },
    })
}

/// The state file with the saved state of `seed`.
pub fn file(seed: u64, hash: u8) -> FileText {
    FileText {
        text: test_board::text(&test_board::saved(seed)),
        hash: Hash([hash; 32]),
    }
}

/// A model after the start, with the saved state of `seed` loaded from a file with `hash`.
pub fn started(size: Size, seed: u64, hash: u8) -> Model {
    started_with(
        Config {
            size,
            keymap: keymap(),
            backup: BACKUP.to_owned(),
        },
        Some(file(seed, hash)),
    )
}

/// A model after the start with `config`, when the first read found `file` and no backup.
pub fn started_with(config: Config, file: Option<FileText>) -> Model {
    let (mut model, cmds) = init(config);
    let [Cmd::Store(store::Cmd::Read(ticket))] = cmds[..] else {
        panic!("the first command reads: {cmds:?}")
    };
    update(
        &mut model,
        Msg::Store(store::Msg::Read {
            ticket,
            result: Ok(Stored { file, backup: None }),
        }),
    );
    model
}

/// A model with the conflict dialog open: the write met version 7 from outside.
pub fn conflicted() -> Model {
    let mut model = started(BIG, 1, 1);
    update(
        &mut model,
        Msg::Store(store::Msg::Conflict {
            mine: file(1, 1).text,
            disk: file(7, 7),
        }),
    );
    model
}

/// The rows of the screen as text.
pub fn screen(model: &Model) -> String {
    let ui = super::view(model);
    let area = ui.buffer.area;
    let rows = (0..area.height).map(|y| {
        (0..area.width)
            .map(|x| ui.buffer[(x, y)].symbol())
            .collect::<String>()
    });
    rows.collect::<Vec<_>>().join("\n")
}
