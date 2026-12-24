//! Code navigation without a server: the keys of the layer `code` and the words of the flash line.
use super::{
    Commands, KeyCode, KeyEvent, Kind, Pane, applies, ask, code_key, layer_takes, no_place,
    writes_code,
};
use crate::core::app::new::tests;
use ratatui::crossterm::event::KeyModifiers;

fn ev(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

// NAV-18, NAV-27, NAV-9: in read mode the layer `code` takes each of its keys; in write mode only a key
// with ctrl or alt, or a function key such as `F12`, so that a letter types, and only a key that
// no action of `write`, `selection` or `global` has, so that write mode keeps its keys.
#[test]
fn in_write_mode_only_a_free_key_that_types_nothing_is_of_code() {
    let app = tests::app();
    let (letter, shifted) = (
        ev(KeyCode::Char('g'), KeyModifiers::NONE),
        ev(KeyCode::Char('K'), KeyModifiers::SHIFT),
    );
    let (f12, alt, ctrl) = (
        ev(KeyCode::F(12), KeyModifiers::NONE),
        ev(KeyCode::Char('y'), KeyModifiers::ALT),
        ev(KeyCode::Char('d'), KeyModifiers::CONTROL),
    );
    let (redo, help) = (
        ev(KeyCode::Char('y'), KeyModifiers::CONTROL),
        ev(KeyCode::F(1), KeyModifiers::NONE),
    );
    for k in [letter, shifted, f12, alt, ctrl, redo, help] {
        assert!(layer_takes(&app, Pane::Read, &k), "{k:?}");
    }
    assert!(
        !layer_takes(&app, Pane::Write, &letter) && !layer_takes(&app, Pane::Write, &shifted),
        "a key that types"
    );
    assert!(layer_takes(&app, Pane::Write, &f12) && layer_takes(&app, Pane::Write, &alt));
    assert!(
        !layer_takes(&app, Pane::Write, &ctrl) && !layer_takes(&app, Pane::Write, &redo),
        "keys of write mode"
    );
    assert!(!layer_takes(&app, Pane::Write, &help), "a global key");
}

// NAV-8: the flash line names what the server does not know, for each kind of request.
#[test]
fn no_place_names_the_kind_of_the_request() {
    assert_eq!(
        no_place(Kind::Definition),
        "the language server knows no definition of the name under the cursor"
    );
    assert!(no_place(Kind::TypeDefinition).contains("no type definition"));
    assert!(no_place(Kind::Implementation).contains("no implementation"));
    assert!(no_place(Kind::References).contains("no use"));
}

// NAV-1, LSP-3: with no server, the layer does not apply, a key of `code` does nothing, and no
// request waits.
#[test]
fn without_a_server_the_layer_does_not_apply() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    assert!(!applies(&app) && !writes_code(&app));
    assert!(!code_key(
        &mut app,
        &mut cmds,
        Pane::Read,
        &ev(KeyCode::F(12), KeyModifiers::NONE)
    ));
    assert!(!ask(&mut app, &mut cmds, Kind::Definition, 0, 0));
    assert_eq!(app.codenav.waits(), None);
}
