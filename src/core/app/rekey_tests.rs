//! The change of a key in the root: what the root adds to the commands of the component.
use super::{App, Cmd, KeyEvent, RekeyMsg};
use crate::core::app::msg::Msg;
use crate::core::rekey::{Cmd as RekeyCmd, KeyTarget};
use ratatui::crossterm::event::KeyCode;
use ratatui::crossterm::event::KeyModifiers;

fn key(code: KeyCode, mods: KeyModifiers) -> Msg {
    Msg::Key(KeyEvent::new(code, mods))
}

// REKEY-2, REKEY-3, REPO-1: a write of the keys carries the layers of the run, whose keymap it
// reads; a question to the light model carries none.
#[test]
fn only_a_write_of_the_keys_carries_the_layers() {
    let at = crate::testing::now();
    let mut app = App {
        keys: crate::keys::Keymap::defaults(),
        ..crate::core::app::new::tests::app()
    };
    let api = crate::agent::api::Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    crate::core::app::step::update(&mut app, Msg::Rekey(RekeyMsg::Api(Some(api))), at);
    let target = KeyTarget {
        pane: crate::keys::Pane::Global,
        action: "toggle_tree",
        key: crate::keys::KeySeq::parse("alt-b").expect("a key"),
    };
    let active = crate::core::app::fit::active(&app);
    for _ in 0..2 {
        crate::core::app::step::update(
            &mut app,
            Msg::Rekey(RekeyMsg::Click { target, active }),
            at,
        );
    }
    let cmds = crate::core::app::step::update(&mut app, key(KeyCode::Tab, KeyModifiers::NONE), at);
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
    let cmds =
        crate::core::app::step::update(&mut app, key(KeyCode::Char('t'), KeyModifiers::ALT), at);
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
