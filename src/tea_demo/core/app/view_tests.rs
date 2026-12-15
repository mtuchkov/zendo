//! Screen tests: the view on a buffer, compared by its text (VIEW-2).

use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use ratatui::layout::{Position, Rect, Size};

use super::view;
use crate::tea_demo::core::app::test_model::{
    BIG, click, file, key, keymap, screen, started, started_with,
};
use crate::tea_demo::core::app::{Cmd, Config, Msg, update};
use crate::tea_demo::core::board::{self, TileId, test_board};
use crate::tea_demo::core::conflict_dialog;
use crate::tea_demo::core::file::{FileText, Hash};
use crate::tea_demo::core::keymap::{Action, Binding, Chord, Panel};
use crate::tea_demo::core::status_bar::{self, NOTICE_TIME};
use crate::tea_demo::core::store;

#[test]
fn a_small_screen_shows_only_the_notice() {
    // TEA-6: 100 x 40 is too small; nothing but the notice is drawn, and nothing takes a click.
    let model = started(Size::new(100, 40), 1, 1);
    let shown = screen(&model);
    assert!(shown.contains("100 × 40 now, the demo needs 80 × 41"));
    assert!(shown.contains("screen is too small"));
    assert!(!shown.contains("new seed"));
    assert!(view(&model).hits.is_empty());
}

#[test]
fn the_layers_draw_bottom_to_top() {
    // VIEW-2, LAYOUT-5, MOUSE-4, COMP-5: the hits come in the order of drawing; the last tile is
    // on top, and its click has the address of the board and of the tile.
    let model = started(BIG, 1, 1);
    let ui = view(&model);
    assert_eq!(ui.hits.len(), 5, "the button and four tiles");
    let top = ui.hits.last().unwrap();
    let at = Position::new(2, 3);
    assert_eq!(
        (top.click)(at),
        Msg::Board(board::Msg::Tile {
            id: TileId(3),
            msg: board::tile::Msg::Clicked { at }
        })
    );
    assert!(screen(&model).contains("new seed"));
}

#[test]
fn the_same_model_gives_the_same_frame() {
    // VIEW-1, VIEW-2
    let model = started(BIG, 1, 1);
    assert_eq!(view(&model).buffer, view(&model).buffer);
}

#[test]
fn the_conflict_dialog_is_modal() {
    // MOUSE-5, OVERLAY-2, VIEW-12: under the dialog, each element shows that it takes no click,
    // and a click there is a message of the dialog.
    let mut model = started(BIG, 1, 1);
    let tile = Position::new(21, 21);
    let plain = view(&model).buffer[tile].clone();
    let disk = FileText {
        text: "not toml".into(),
        hash: Hash([7; 32]),
    };
    update(
        &mut model,
        Msg::Store(store::Msg::Conflict {
            mine: file(1, 1).text,
            disk,
        }),
    );
    let ui = view(&model);
    assert_ne!(
        ui.buffer[tile], plain,
        "the tile under the veil looks as before"
    );
    let hit = ui
        .hits
        .iter()
        .rev()
        .find(|h| h.area.contains(tile))
        .unwrap();
    assert_eq!(
        (hit.click)(Position::ORIGIN),
        Msg::Dialog(conflict_dialog::Msg::ClickedOutside)
    );
    assert_eq!(
        update(
            &mut model,
            Msg::Dialog(conflict_dialog::Msg::ClickedOutside)
        ),
        vec![]
    );
    let shown = screen(&model);
    assert!(shown.contains("[k] keep mine"));
    assert!(shown.contains("[t] take disk (not valid)"));
    assert!(shown.contains("The demo keeps its version in state.toml~."));
}

#[test]
fn the_hints_follow_the_keymap() {
    // KEYMAP-5: the keys of the user show in the status row and in the dialog; an action with no
    // key has no hint.
    let mut keys = keymap();
    let rebind = |binding: &mut Binding, c: char, label: &str| {
        *binding = Binding {
            chord: Chord {
                code: KeyCode::Char(c),
                mods: KeyModifiers::NONE,
            },
            action: binding.action,
            label: label.to_owned(),
        };
    };
    for (panel, binding) in &mut keys.panels {
        match (*panel, binding.action) {
            (Panel::Board, Action::NewSeed) => rebind(binding, 's', "s"),
            (Panel::Conflict, Action::KeepMine) => rebind(binding, 'm', "m"),
            _ => {}
        }
    }
    keys.panels
        .retain(|(_, binding)| binding.action != Action::TakeDisk);
    let config = Config {
        size: BIG,
        keymap: keys,
        backup: "tiles.toml~".to_owned(),
    };
    let mut model = started_with(config, Some(file(1, 1)));
    let shown = screen(&model);
    assert!(
        shown.contains("[s] new seed · [q] quit") && !shown.contains("[n]"),
        "{}",
        shown.lines().last().unwrap()
    );
    assert_eq!(
        update(&mut model, key('n')),
        vec![],
        "the old key does nothing"
    );
    assert!(matches!(
        update(&mut model, key('s'))[..],
        [Cmd::Board(board::Cmd::NewSeed(_))]
    ));

    update(
        &mut model,
        Msg::Store(store::Msg::Conflict {
            mine: file(1, 1).text,
            disk: file(7, 7),
        }),
    );
    let shown = screen(&model);
    assert!(
        shown.contains("[m] keep mine") && !shown.contains("[k]"),
        "{shown}"
    );
    assert!(
        shown.contains("│take disk") && !shown.contains("] take disk"),
        "{shown}"
    );
    assert!(
        shown.contains("The demo keeps its version in tiles.toml~."),
        "{shown}"
    );
}

#[test]
fn the_status_row_shows_the_save() {
    // WRITE-4
    let mut model = started(BIG, 1, 1);
    assert!(screen(&model).contains("saved"));
    update(&mut model, click(0));
    assert!(screen(&model).contains("saving…"));
}

#[test]
fn a_failure_shows_as_a_notice_for_a_while() {
    // MSG-7, FAIL-1, WRITE-4, VIEW-11: the notice covers the line for its time, which the status
    // bar asks the runtime to wait for; then the line is back.
    let mut model = started(Size::new(80, 41), 1, 1);
    let cmds = update(
        &mut model,
        Msg::Store(store::Msg::WatchFailed("no events".into())),
    );
    assert_eq!(cmds, vec![Cmd::Status(status_bar::Cmd::Wait(NOTICE_TIME))]);
    assert!(screen(&model).contains("changes from outside are not seen: no events"));
    assert_eq!(
        update(&mut model, Msg::Status(status_bar::Msg::TimeOver)),
        vec![]
    );
    assert!(!screen(&model).contains("not seen"));
}

#[test]
fn a_failed_write_leaves_the_line_unsaved() {
    // WRITE-3: after the notice, the line still says that the state is not saved.
    let mut model = started(BIG, 1, 1);
    update(&mut model, click(0));
    update(
        &mut model,
        Msg::Store(store::Msg::WriteFailed {
            version: 1,
            error: "disk full".into(),
        }),
    );
    assert!(screen(&model).contains("save failed: disk full"));
    update(&mut model, Msg::Status(status_bar::Msg::TimeOver));
    assert!(screen(&model).contains("not saved · the next change tries again"));
}

#[test]
fn a_tile_hides_the_tiles_under_it() {
    // VIEW-12, TEA-4: the top tile covers the border of the tile below; nothing of it shows through.
    let state = test_board::moved(test_board::saved(1), 2, Rect::new(60, 30, 12, 6));
    let state = test_board::moved(state, 3, Rect::new(65, 32, 12, 6));
    let text = FileText {
        text: test_board::text(&state),
        hash: Hash([1; 32]),
    };
    let model = started_with(
        Config {
            size: BIG,
            keymap: keymap(),
            backup: String::new(),
        },
        Some(text),
    );
    let ui = view(&model);
    let inside: String = (66..76)
        .flat_map(|x| (33..37).map(move |y| (x, y)))
        .map(|cell| ui.buffer[cell].symbol().to_owned())
        .collect();
    assert_eq!(
        inside.trim(),
        "",
        "the border of tile 3 shows inside tile 4"
    );
}
