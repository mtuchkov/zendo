use super::*;
use crate::core::syntax_ask::SyntaxMsg;
use ratatui::crossterm::event::KeyModifiers;

/// An app as a start makes it.
fn app() -> App {
    crate::core::app::new::tests::app()
}

/// A key into the app; the commands of its step.
fn send(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    crate::core::app::step::update(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)), crate::testing::now())
}

/// The search that the start asked for found `exts`; the commands of its step.
fn found(app: &mut App, exts: &[&str]) -> Vec<Cmd> {
    crate::core::app::step::update(app, Msg::Syntax(SyntaxMsg::Asked), crate::testing::now());
    crate::core::app::step::update(app, Msg::Syntax(SyntaxMsg::Found { exts: exts.iter().map(|e| e.to_string()).collect(), file: Default::default() }), crate::testing::now())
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
    found(&mut app, &[]);
    assert!(app.syntaxes.asking().is_none(), "an empty list asks nothing");
    found(&mut app, &["proto", "tf"]);
    assert!(crate::core::app::overlays::open_now(&app).contains(&(crate::core::app::overlays::Overlay::SyntaxQuestion, true)));
    assert_eq!(question(app.syntaxes.asking().unwrap()), "No syntax colors for `.proto`, `.tf`. Ask the agent to find them?");
    let cmds = press(&mut app, "no");
    assert!(app.syntaxes.asking().is_none(), "the popup closes");
    let set: Vec<&Setting> = cmds.iter().filter_map(|c| if let Cmd::SetConfig { setting, config, .. } = c { assert_eq!(config, &app.cfg.user_config); Some(setting) } else { None }).collect();
    assert_eq!(set, [&Setting::Declined(vec!["proto".into(), "tf".into()])]);
    let mut user = crate::setup::config::UserConfig { music: Some(false), ..Default::default() };
    set[0].apply(&mut user);
    set[0].apply(&mut user);
    assert_eq!(user.highlight.as_ref().and_then(|h| h.declined.clone()), Some(vec!["proto".to_string(), "tf".to_string()]), "each once");
    assert_eq!((user.music, set[0].key()), (Some(false), "highlight"), "only the highlight setting changes");
    let mut cmds = Commands::default();
    at_start(&mut app, &mut cmds, &user);
    let declined: Vec<(&Vec<String>, &str)> = cmds.root.iter().filter_map(|c| if let Cmd::FindUncovered { declined, key, .. } = c { Some((declined, *key)) } else { None }).collect();
    // The search names the file of a decline by the key of the setting that the core gives (CORE-3).
    assert_eq!(declined, [(&vec!["proto".to_string(), "tf".to_string()], set[0].key())], "the next start does not ask about them");
}

// SYNTAX-13, SYNTAX-14: a key just before the list comes holds the popup back until a pause of the keys, at
// the wake of its timer: a key meant for the chat does not answer it. A long list names six
// extensions and the number of the others.
#[test]
fn the_question_waits_for_a_pause_of_the_keys() {
    let mut app = app();
    send(&mut app, KeyCode::Char('x'));
    found(&mut app, &["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert!(app.syntaxes.asking().is_none(), "the user types: the question waits");
    let due = crate::core::app::wake::timers(&app).into_iter().find(|(name, _)| *name == "syntaxes").and_then(|(_, at)| at).expect("a wake of the question");
    crate::core::app::step::update(&mut app, Msg::Tick, crate::testing::at(due));
    let asking = app.syntaxes.asking().expect("the question shows after the pause");
    assert!(question(asking).contains("`.f` and 2 more"), "{}", question(asking));
}

// SYNTAX-13, OVERLAY-1: while the key float shows, the question waits; it shows after the float
// closed and the keys paused.
#[test]
fn the_question_waits_while_the_key_float_shows() {
    let mut app = App { keys: crate::keys::Keymap::defaults(), ..app() };
    let target = crate::core::rekey::KeyTarget { pane: crate::keys::Pane::Read, action: "down", key: crate::keys::KeySeq::parse("j").expect("a key") };
    let active = crate::core::app::fit::active(&app);
    for _ in 0..2 {
        crate::core::app::step::update(&mut app, Msg::Rekey(crate::core::rekey::Msg::Click { target, active }), crate::testing::now());
    }
    found(&mut app, &["proto"]);
    assert!(app.syntaxes.asking().is_none(), "the key float shows: the question waits");
    send(&mut app, KeyCode::Esc);
    assert!(app.rekey.float().is_none(), "esc closed the float");
    let due = crate::core::app::wake::timers(&app).into_iter().find(|(name, _)| *name == "syntaxes").and_then(|(_, at)| at).expect("a wake of the question");
    crate::core::app::step::update(&mut app, Msg::Tick, crate::testing::at(due));
    assert!(app.syntaxes.asking().is_some(), "the question shows after the float");
}

// SYNTAX-2, SYNTAX-15: `esc` closes the popup with no answer: nothing is written, and the next start asks
// again.
#[test]
fn esc_closes_the_question_without_an_answer() {
    let mut app = app();
    found(&mut app, &["proto"]);
    let cmds = send(&mut app, KeyCode::Esc);
    assert!(app.syntaxes.asking().is_none());
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })), "{cmds:?}");
}

// SYNTAX-3: yes opens a new chat whose question names the extensions and takes the instructions
// with the plugin folder and the config of the user.
#[test]
fn yes_opens_a_chat_with_the_syntax_instructions() {
    let mut app = app();
    found(&mut app, &["proto"]);
    let cmds = press(&mut app, "yes");
    assert!(app.syntaxes.asking().is_none());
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
    // SYNTAX-4, REPO-3: the instructions name the file that a decline in zendo goes to, here the
    // overrides file under a repository file that sets `[highlight]`, and no other file.
    let text = instructions(&["proto".into()], Path::new("/home/u/.zendo/config.toml"), Some(Path::new("/home/u/.zendo/config.overrides.toml")));
    assert!(text.contains("`[highlight]` of /home/u/.zendo/config.overrides.toml"), "{text}");
    assert!(!text.contains("config.toml") && !text.contains("profiles"), "{text}");
}

// SYNTAX-3, FAIL-1: a yes whose chat cannot open, offline here, says so and writes nothing; the
// question comes again at the next start.
#[test]
fn a_yes_without_the_chat_says_so() {
    let mut app = app();
    app.cfg.offline = true;
    found(&mut app, &["proto"]);
    let cmds = press(&mut app, "yes");
    let flash = app.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert!(flash.contains("the question comes again at the next start"), "{flash}");
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })), "{cmds:?}");
}

// SYNTAX-1, SYNTAX-13: the start looks for the extensions only while the agent is on, and counts as
// the last input: the popup comes one second after the start at the earliest.
#[test]
fn the_start_looks_only_with_the_agent() {
    for connect in [false, true] {
        let (mut app, cmds) = crate::core::app::new::init(Config::default(), &crate::setup::config::UserConfig::default(), crate::core::app::Machine::default(), crate::testing::now(), crate::testing::identity(), connect);
        assert_eq!(cmds.iter().any(|c| matches!(c, Cmd::FindUncovered { .. })), connect, "connect: {connect}");
        let at = app.now;
        crate::core::app::step::update(&mut app, Msg::Syntax(SyntaxMsg::Found { exts: vec!["proto".into()], file: Default::default() }), at);
        assert!(app.syntaxes.asking().is_none(), "connect {connect}: no popup at once");
    }
}

// SYNTAX-5: the core listens to the plugin folder beside the config of the user, and a change
// there asks for a load of that folder.
#[test]
fn a_change_of_the_plugin_folder_asks_for_a_load() {
    let mut app = app();
    let dir = app.cfg.user_config.with_file_name("syntaxes");
    assert!(crate::core::app::sub::subscriptions(&app).contains(&crate::core::app::sub::Sub::Syntaxes(dir.clone())));
    let cmds = crate::core::app::step::update(&mut app, Msg::SyntaxesChanged, crate::testing::now());
    assert!(cmds.iter().any(|c| matches!(c, Cmd::LoadSyntaxes { dir: d } if *d == dir)), "{cmds:?}");
}
