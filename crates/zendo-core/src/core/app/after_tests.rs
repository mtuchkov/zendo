//! The facts of the root for the rows after the items of the thread of the chat, from which the
//! agent group lays them: the name of Claude Code, the key that shows its session and the last
//! edit (VIEW-8, KEYMAP-11, SESSIONS-20).
use super::{App, Pass, facts};
use crate::core::app::new::tests;
use crate::core::app::{At, Msg, events, files_apply, step};
use crate::core::docs::editor;
use crate::core::{agent, docs};
use crate::keys;
use crate::keys::{KeyConfig, Pane};
use std::time::Duration;

// SESSIONS-20, VIEW-8 (review W54X-3): the row of the Claude Code session of the chat names it as
// the profile does, for the terminal of the agent session of the chat.
#[test]
fn the_facts_name_claude_code_for_the_session_of_the_chat() {
    let app: App = tests::app();
    let f = facts(&app, Pass::Front);
    assert_eq!((f.cli.as_str(), f.slot), ("the command line", 0));
}

// VIEW-8 (review W54X-3): while the agent starts, its spinner turns since the last key in the text:
// the facts hold the time of the last edit and the name of the agent, with no path and no version.
#[test]
fn the_facts_hold_the_last_edit_and_the_name_of_the_agent() {
    let mut app = tests::app();
    let edit = app.now.instant + Duration::from_secs(7);
    let start = agent::Msg::start_agent(
        "npx claude-code-acp".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    step::run(&mut app, |a, c| events::agent_msg(a, c, start));
    // The edit comes in a step at its time: the editor takes the time of the step (MSG-3).
    let at = At {
        instant: edit,
        ..app.now
    };
    step::update(&mut app, Msg::Tick, at);
    let touch = docs::Msg::Editor(editor::Msg::Touch);
    step::run(&mut app, |a, c| files_apply::docs_msg(a, c, touch));
    app.cfg.agent = "npx @zed-industries/claude-code-acp@1.2".into();
    let f = facts(&app, Pass::Front);
    assert_eq!(
        (f.last_edit, f.agent.as_str()),
        (Some(edit), "claude-code-acp")
    );
}

// SESSIONS-20, KEYMAP-11 (review W54X-2): the facts name the key that shows the session only when
// the keymap has a key for `handoff`.
#[test]
fn the_facts_name_no_key_that_the_keymap_lacks() {
    let mut app = tests::app();
    let key = facts(&app, Pass::Front).handoff_key;
    assert!(key.is_some(), "the default keymap has a key");
    assert_eq!(key, app.keys.key(Pane::Chat, "handoff"));
    let cfg: KeyConfig = toml::from_str("[chat]\nhandoff = []\n").expect("toml");
    app.keys = keys::Keymap::new(None, &cfg).0;
    assert_eq!(
        facts(&app, Pass::Front).handoff_key,
        None,
        "no key for handoff"
    );
}
