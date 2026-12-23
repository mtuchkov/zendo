//! The suggestions of the light model in the key float (docs/zendo/panes/key-hints.md, ADR 0013):
//! `haiku` with low effort through a mock `claude -p`, without a wait for the user.
use crate::common;
use common::claude::{mock_claude, mock_claude_thinking};
use common::rekey::{App, app_with, open_float, press, take_until};
use common::waits::WITHIN;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::time::Instant;
use zendo::core::agent::link;
use zendo::core::app::query;
use zendo::core::app::{Cmd, Msg};
use zendo::core::screen::rekey;
use zendo::keys::{KeySeq, Pane};

/// The light model of the key hints at the mock: `haiku` with low effort (REKEY-6).
fn key(s: &str) -> KeySeq {
    KeySeq::parse(s).unwrap()
}

/// REKEY-6, REKEY-10, REKEY-11: a clash asks `haiku` with low effort and the keymap in effect; its
/// checked keys take the place of the keys of the rules.
#[test]
fn a_clash_asks_the_model_with_low_effort_and_the_keymap() {
    let (root, mut a) = app_with("hints-ask");
    let cli = mock_claude(&root.join(".claude-mock"), "alt-y\nalt-u");
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: Some(cli.api("haiku")),
    }));
    open_float(&mut a);
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert!(
        !query::rekey(&a).float().unwrap().from_model(),
        "the rules first"
    );
    take_until(&mut a, "the model answers", |a| {
        query::rekey(a).float().is_some_and(|f| f.from_model())
    });
    assert_eq!(
        query::rekey(&a).float().unwrap().suggestions(),
        &[key("alt-y"), key("alt-u")]
    );
    let asked = cli.asked();
    assert_eq!(asked.len(), 1);
    assert!(
        asked[0].args.contains("--model claude-haiku-5-5")
            && asked[0].args.contains("--effort low"),
        "{}",
        asked[0].args
    );
    let prompt = asked[0].prompt();
    assert!(
        prompt.contains("toggle_tree")
            && prompt.contains("[read]")
            && prompt.contains("next_pane = tab"),
        "{prompt}"
    );
}

/// REKEY-4: the user sets a key while the model thinks, without a wait. The model answers only
/// after the test, and the keys take less than `WITHIN` on any machine: a wait for the model would
/// show.
#[test]
fn the_user_presses_keys_while_the_model_thinks() {
    let (root, mut a) = app_with("hints-wait");
    let cli = mock_claude_thinking(&root.join(".claude-mock"), "alt-y");
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: Some(cli.api("haiku")),
    }));
    open_float(&mut a);
    let start = Instant::now();
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('t'), KeyModifiers::ALT);
    assert!(start.elapsed() < WITHIN, "{:?}", start.elapsed());
    assert!(query::rekey(&a).float().is_none());
    assert_eq!(a.keys.first(Pane::Global, "toggle_tree"), "alt-t");
    // The mock answers and ends when its folder is gone.
    let _ = fs::remove_dir_all(&root);
}

/// `tab` in the float asks the model; the test keeps the question and gives its answer itself:
/// the generation of the question.
fn tab_asks(a: &mut App) -> u64 {
    let asked = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        a.now(),
    );
    asked
        .iter()
        .find_map(|c| {
            if let Cmd::Rekey {
                ask: rekey::Cmd::Ask { generation, .. },
                ..
            } = c
            {
                Some(*generation)
            } else {
                None
            }
        })
        .expect("a question to the model")
}

/// The answer of the model to the question of generation `g`, as the runtime gives it: no text
/// after an error.
fn answer(a: &mut App, g: u64, result: Result<&str, &str>) {
    a.send(Msg::Rekey(rekey::Msg::Answer {
        generation: g,
        text: result.ok().map(str::to_string),
    }));
}

/// REKEY-5: an answer that comes after the float closed changes nothing, also in the next float.
#[test]
fn a_late_answer_does_not_change_the_float() {
    let (root, mut a) = app_with("hints-late");
    let cli = mock_claude(&root.join(".claude-mock"), "alt-y");
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: Some(cli.api("haiku")),
    }));
    open_float(&mut a);
    let g = tab_asks(&mut a);
    // While the float is open, the answer of its question shows.
    answer(&mut a, g, Ok("alt-u"));
    assert!(
        query::rekey(&a).float().unwrap().from_model(),
        "the answer of the open float shows"
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    open_float(&mut a);
    answer(&mut a, g, Ok("alt-y"));
    assert!(
        !query::rekey(&a).float().unwrap().from_model(),
        "the old answer went"
    );
    assert!(query::rekey(&a).float().unwrap().suggestions().is_empty());
}

/// REKEY-7: a key of the model that clashes is not shown.
#[test]
fn a_suggestion_that_clashes_is_not_shown() {
    let (root, mut a) = app_with("hints-check");
    let cli = mock_claude(&root.join(".claude-mock"), "x, tab, `alt-y`");
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: Some(cli.api("haiku")),
    }));
    open_float(&mut a);
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    take_until(&mut a, "the model answers", |a| {
        query::rekey(a).float().is_some_and(|f| f.from_model())
    });
    assert_eq!(
        query::rekey(&a).float().unwrap().suggestions(),
        &[key("alt-y")]
    );
}

/// REKEY-13: without the model, or when it fails, the keys of the rules stay and no error shows.
#[test]
fn without_the_model_the_rules_stay() {
    let (root, mut a) = app_with("hints-down");
    let cli = mock_claude(&root.join(".claude-mock"), "alt-y");
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: Some(cli.api("haiku")),
    }));
    open_float(&mut a);
    let g = tab_asks(&mut a);
    let rules = query::rekey(&a).float().unwrap().suggestions().to_vec();
    assert!(!rules.is_empty());
    answer(&mut a, g, Err("down"));
    assert_eq!(
        query::rekey(&a).float().unwrap().suggestions(),
        rules.as_slice()
    );
    assert!(
        query::status(&a).view().said.is_none(),
        "{:?}",
        query::status(&a).view().said
    );
    a.send(Msg::agent(link::News::ApiFound {
        names: None,
        hints: None,
    }));
    press(&mut a, KeyCode::Char('j'), KeyModifiers::NONE);
    assert!(
        !query::rekey(&a).float().unwrap().suggestions().is_empty(),
        "the rules without an API"
    );
}
