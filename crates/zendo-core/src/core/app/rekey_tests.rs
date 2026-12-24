//! The change of a key in the root: what the root adds to the commands of the component.
use super::{App, Cmd, KeyEvent, RekeyMsg};
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{fit, step};
use crate::core::screen::rekey::{Cmd as RekeyCmd, KeyTarget};
use crate::core::shared::agent::api::Api;
use crate::core::times;
use crate::keys;
use crate::keys::Pane;
use ratatui::crossterm::event::KeyCode;
use ratatui::crossterm::event::KeyModifiers;

fn key(code: KeyCode, mods: KeyModifiers) -> Msg {
    Msg::Key(KeyEvent::new(code, mods))
}

// REKEY-2, REKEY-3, REPO-1: a write of the keys carries the layers of the run, whose keymap it
// reads; a question to the light model carries none.
#[test]
fn only_a_write_of_the_keys_carries_the_layers() {
    let at = times::now();
    let mut app = App {
        keys: keys::Keymap::defaults(),
        ..tests::app()
    };
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    step::update(&mut app, Msg::Rekey(RekeyMsg::Api(Some(api))), at);
    let target = KeyTarget {
        pane: Pane::Global,
        action: "toggle_tree",
        key: keys::KeySeq::parse("alt-b").expect("a key"),
    };
    let active = fit::active(&app);
    for _ in 0..2 {
        step::update(&mut app, Msg::Rekey(RekeyMsg::Click { target, active }), at);
    }
    let cmds = step::update(&mut app, key(KeyCode::Tab, KeyModifiers::NONE), at);
    let asks: Vec<&Option<_>> = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::Rekey {
                ask: RekeyCmd::Ask { .. },
                layers,
            } = c
            {
                Some(layers)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(asks, [&None], "{cmds:?}");
    let cmds = step::update(&mut app, key(KeyCode::Char('t'), KeyModifiers::ALT), at);
    let writes: Vec<&Option<_>> = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::Rekey {
                ask: RekeyCmd::Write { .. },
                layers,
            } = c
            {
                Some(layers)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(writes, [&Some(app.cfg.agent_env.sources())], "{cmds:?}");
}
