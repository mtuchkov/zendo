use super::*;
use ratatui::crossterm::event::KeyModifiers;

/// An app as a start makes it.
fn app() -> App {
    crate::core::app::new::tests::app()
}

/// A key into the app; the commands of its step.
fn send(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    crate::core::app::step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), crate::testing::now())
}

/// The search at the start found `exts`; the commands of its step.
fn found(app: &mut App, exts: &[&str]) -> Vec<Cmd> {
    crate::core::app::step::update(app, Msg::Uncovered(exts.iter().map(|e| e.to_string()).collect()), crate::testing::now())
}

/// The key of the answer `action` of a question, from the keymap; the commands of its step.
fn press(app: &mut App, action: &str) -> Vec<Cmd> {
    let key = app.keys.key(crate::keys::Pane::Question, action).expect("a key of the question");
    send(app, KeyCode::Char(key.chars().next().unwrap()))
}

// SYNTAX-2, SYNTAX-4, SYNTAX-10: the list of the search opens the popup, which names its
// extensions; no writes them to `[highlight] declined` of the config of the user, and only
// that setting; an empty list asks nothing.
#[test]
fn start_asks_once_about_uncovered_extensions() {
    let mut app = app();
    crate::core::app::step::update(&mut app, Msg::Uncovered(Vec::new()), crate::testing::now());
    assert!(app.machine.syntaxes.asking().is_none(), "an empty list asks nothing");
    crate::core::app::step::update(&mut app, Msg::Uncovered(vec!["proto".into(), "tf".into()]), crate::testing::now());
    assert!(crate::core::app::overlays::open_now(&app).contains(&(crate::core::app::overlays::Overlay::SyntaxQuestion, true)));
    assert_eq!(question(app.machine.syntaxes.asking().unwrap()), "No syntax colors for `.proto`, `.tf`. Ask the agent to find them?");
    let cmds = press(&mut app, "no");
    assert!(app.machine.syntaxes.asking().is_none(), "the popup closes");
    let set: Vec<&Setting> = cmds.iter().filter_map(|c| if let Cmd::SetConfig { setting, config, .. } = c { assert_eq!(config, &app.cfg.user_config); Some(setting) } else { None }).collect();
    assert_eq!(set, [&Setting::Declined(vec!["proto".into(), "tf".into()])]);
    let mut user = crate::setup::config::UserConfig { music: Some(false), ..Default::default() };
    set[0].apply(&mut user);
    set[0].apply(&mut user);
    assert_eq!(user.highlight.as_ref().and_then(|h| h.declined.clone()), Some(vec!["proto".to_string(), "tf".to_string()]), "each once");
    assert_eq!((user.music, set[0].key()), (Some(false), "highlight"), "only the highlight setting changes");
    let mut cmds = Commands::default();
    at_start(&app, &mut cmds, &user);
    let declined: Vec<&Vec<String>> = cmds.root.iter().filter_map(|c| if let Cmd::FindUncovered { declined, .. } = c { Some(declined) } else { None }).collect();
    assert_eq!(declined, [&vec!["proto".to_string(), "tf".to_string()]], "the next start does not ask about them");
}

// SYNTAX-2: a key just before the list comes holds the popup back until a pause of the keys, at
// the wake of its timer: a key meant for the chat does not answer it. A long list names six
// extensions and the number of the others.
#[test]
fn the_question_waits_for_a_pause_of_the_keys() {
    let mut app = app();
    send(&mut app, KeyCode::Char('x'));
    found(&mut app, &["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert!(app.machine.syntaxes.asking().is_none(), "the user types: the question waits");
    let due = crate::core::app::wake::timers(&app).into_iter().find(|(name, _)| *name == "syntaxes").and_then(|(_, at)| at).expect("a wake of the question");
    crate::core::app::step::update(&mut app, Msg::Tick, crate::testing::at(due));
    let asking = app.machine.syntaxes.asking().expect("the question shows after the pause");
    assert!(question(asking).contains("`.f` and 2 more"), "{}", question(asking));
}

// SYNTAX-2: `esc` closes the popup with no answer: nothing is written, and the next start asks
// again.
#[test]
fn esc_closes_the_question_without_an_answer() {
    let mut app = app();
    found(&mut app, &["proto"]);
    let cmds = send(&mut app, KeyCode::Esc);
    assert!(app.machine.syntaxes.asking().is_none());
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })), "{cmds:?}");
}

// SYNTAX-3: yes opens a new chat whose question names the extensions and takes the instructions
// with the plugin folder and the config of the user.
#[test]
fn yes_opens_a_chat_with_the_syntax_instructions() {
    let mut app = app();
    found(&mut app, &["proto"]);
    let cmds = press(&mut app, "yes");
    assert!(app.machine.syntaxes.asking().is_none());
    assert!(app.agent.view().shown(), "the chat shows");
    let all = format!("{cmds:?}");
    assert!(all.contains("Find syntax colors for `.proto`"), "{all}");
    assert!(all.contains("Give zendo a syntax for each of them"), "the instructions go with the question");
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })));
}

// SYNTAX-6, SYNTAX-7, SYNTAX-8: the instructions name each step: the syntaxes that a syntax refers
// to, the check with doctor, the syntax that the agent writes from the files of the repository,
// the question with guesses, and the extension that the user declines.
#[test]
fn the_syntax_instructions_name_each_step() {
    let text = instructions(&["proto".into()], Path::new("/home/u/.zendo/config.toml"), None);
    for part in ["`.proto`", "/home/u/.zendo/syntaxes", "each syntax that it refers to", "zendo doctor", "Remove a file that does not load", "read the files of the repository with that extension", "write the syntax yourself", "Name your guesses", "declined", "/home/u/.zendo/config.toml"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!text.contains("{{"), "each placeholder is filled");
    let text = instructions(&["proto".into()], Path::new("/home/u/.zendo/config.toml"), Some("work"));
    assert!(text.contains("/home/u/.zendo/profiles/work.toml"), "a profile can set `[highlight]` over the config: {text}");
}

// SYNTAX-2: behind another popup, the list that waits asks for no wake: the loop does not wake
// again and again while that popup stays open; the step that closes it shows the list.
#[test]
fn the_question_behind_another_popup_asks_for_no_wake() {
    let mut app = app();
    send(&mut app, KeyCode::Char('x'));
    found(&mut app, &["proto"]);
    let timer = |app: &App| crate::core::app::wake::timers(app).into_iter().find(|(name, _)| *name == "syntaxes").and_then(|(_, at)| at);
    assert!(timer(&app).is_some());
    app.music.asking = true;
    assert!(timer(&app).is_none(), "another popup shows: no wake");
    app.music.asking = false;
    let later = app.now.instant + crate::core::syntax_ask::QUIET + std::time::Duration::from_millis(5);
    crate::core::app::step::update(&mut app, Msg::Tick, crate::testing::at(later));
    assert!(app.machine.syntaxes.asking().is_some(), "the next step shows the list");
    assert!(timer(&app).is_none(), "a shown list asks for no wake");
}
