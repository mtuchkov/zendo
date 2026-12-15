use super::{App, Cmd, Commands, Instant, KeyCode, KeyEvent, Setting, at_start, shown_question};
use crate::core::app::app_config::Config;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{fit, new, overlays, step, sub, wake};
use crate::core::rekey::KeyTarget;
use crate::core::syntax_ask::{Cmd as SyntaxCmd, Msg as SyntaxMsg, QUIET};
use crate::core::transcript::session_key;
use crate::core::{agent, app as core_app, rekey};
use crate::keys::Pane;
use crate::setup::config::UserConfig;
use crate::{keys, testing};
use ratatui::crossterm::event::KeyModifiers;

/// An app as a start makes it.
fn app() -> App {
    tests::app()
}

/// A key into the app; the commands of its step.
fn send(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    step::update(
        app,
        Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        testing::now(),
    )
}

/// The start asks for the search, a pause of the keys before now; the commands of its step.
fn start(app: &mut App) -> Vec<Cmd> {
    let (root, config) = (app.cfg.root.clone(), app.cfg.user_config.clone());
    let msg = SyntaxMsg::Start {
        root,
        config,
        declined: Vec::new(),
        key: "highlight",
    };
    step::update(app, Msg::Syntax(msg), testing::at(Instant::now() - QUIET))
}

/// The search that the start asked for found `exts`; the commands of its step.
fn list(app: &mut App, exts: &[&str]) -> Vec<Cmd> {
    step::update(
        app,
        Msg::Syntax(SyntaxMsg::Found {
            exts: exts.iter().map(|e| e.to_string()).collect(),
            file: Default::default(),
        }),
        testing::now(),
    )
}

/// The search that a start asked for found `exts`; the commands of its step.
fn found(app: &mut App, exts: &[&str]) -> Vec<Cmd> {
    start(app);
    list(app, exts)
}

/// The question that shows.
fn shown(app: &App) -> Option<String> {
    app.syntaxes.view().question
}

/// The key of the answer `action` of a question, from the keymap; the commands of its step.
fn press(app: &mut App, action: &str) -> Vec<Cmd> {
    let key = app
        .keys
        .key(Pane::Question, action)
        .expect("a key of the question");
    send(app, KeyCode::Char(key.chars().next().unwrap()))
}

// SYNTAX-2, SYNTAX-4, SYNTAX-10: the list of the search opens the popup, which names its
// extensions; no writes them to `[highlight] declined` of the config of the user, and only
// that setting; an empty list asks nothing.
#[test]
fn start_asks_once_about_uncovered_extensions() {
    let mut app = app();
    found(&mut app, &[]);
    assert!(!app.syntaxes.asking(), "an empty list asks nothing");
    found(&mut app, &["proto", "tf"]);
    assert!(overlays::open_now(&app).contains(&(overlays::Overlay::SyntaxQuestion, true)));
    assert_eq!(
        shown(&app).as_deref(),
        Some("No syntax colors for `.proto`, `.tf`. Ask the agent to find them?")
    );
    assert_eq!(
        shown_question(&app),
        shown(&app),
        "the layer of the popup draws the view of the question"
    );
    let cmds = press(&mut app, "no");
    assert!(!app.syntaxes.asking(), "the popup closes");
    let set: Vec<&Setting> = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::SetConfig {
                setting, config, ..
            } = c
            {
                assert_eq!(config, &app.cfg.user_config);
                Some(setting)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(set, [&Setting::Declined(vec!["proto".into(), "tf".into()])]);
    let mut user = UserConfig {
        music: Some(false),
        ..Default::default()
    };
    set[0].apply(&mut user);
    set[0].apply(&mut user);
    assert_eq!(
        user.highlight.as_ref().and_then(|h| h.declined.clone()),
        Some(vec!["proto".to_string(), "tf".to_string()]),
        "each once"
    );
    assert_eq!(
        (user.music, set[0].key()),
        (Some(false), "highlight"),
        "only the highlight setting changes"
    );
    let mut cmds = Commands::default();
    at_start(&mut app, &mut cmds, &user);
    let declined: Vec<(&Vec<String>, &str)> = cmds
        .root
        .iter()
        .filter_map(|c| {
            if let Cmd::Syntax {
                ask: SyntaxCmd::FindUncovered { declined, key, .. },
                ..
            } = c
            {
                Some((declined, *key))
            } else {
                None
            }
        })
        .collect();
    // The search names the file of a decline by the key of the setting that the core gives (CORE-3).
    assert_eq!(
        declined,
        [(&vec!["proto".to_string(), "tf".to_string()], set[0].key())],
        "the next start does not ask about them"
    );
}

// SYNTAX-13, SYNTAX-14: a key just before the list comes holds the popup back until a pause of the keys, at
// the wake of its timer: a key meant for the chat does not answer it. A long list names six
// extensions and the number of the others.
#[test]
fn the_question_waits_for_a_pause_of_the_keys() {
    let mut app = app();
    start(&mut app);
    send(&mut app, KeyCode::Char('x'));
    list(&mut app, &["a", "b", "c", "d", "e", "f", "g", "h"]);
    assert!(!app.syntaxes.asking(), "the user types: the question waits");
    let due = wake::timers(&app)
        .into_iter()
        .find(|(name, _)| *name == "syntaxes")
        .and_then(|(_, at)| at)
        .expect("a wake of the question");
    step::update(&mut app, Msg::Tick, testing::at(due));
    let asking = shown(&app).expect("the question shows after the pause");
    assert!(asking.contains("`.f` and 2 more"), "{asking}");
}

// SYNTAX-13, OVERLAY-1: while the key float shows, the question waits; it shows after the float
// closed and the keys paused.
#[test]
fn the_question_waits_while_the_key_float_shows() {
    let mut app = App {
        keys: keys::Keymap::defaults(),
        ..app()
    };
    let target = KeyTarget {
        pane: Pane::Read,
        action: "down",
        key: keys::KeySeq::parse("j").expect("a key"),
    };
    let active = fit::active(&app);
    for _ in 0..2 {
        step::update(
            &mut app,
            Msg::Rekey(rekey::Msg::Click { target, active }),
            testing::now(),
        );
    }
    found(&mut app, &["proto"]);
    assert!(
        !app.syntaxes.asking(),
        "the key float shows: the question waits"
    );
    send(&mut app, KeyCode::Esc);
    assert!(app.rekey.float().is_none(), "esc closed the float");
    let due = wake::timers(&app)
        .into_iter()
        .find(|(name, _)| *name == "syntaxes")
        .and_then(|(_, at)| at)
        .expect("a wake of the question");
    step::update(&mut app, Msg::Tick, testing::at(due));
    assert!(app.syntaxes.asking(), "the question shows after the float");
}

// SYNTAX-2, SYNTAX-15: `esc` closes the popup with no answer: nothing is written, and the next start asks
// again.
#[test]
fn esc_closes_the_question_without_an_answer() {
    let mut app = app();
    found(&mut app, &["proto"]);
    let cmds = send(&mut app, KeyCode::Esc);
    assert!(!app.syntaxes.asking());
    assert!(
        !cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })),
        "{cmds:?}"
    );
}

// SYNTAX-3, HISTORY-12: yes opens a new chat whose question names the extensions and takes the
// instructions with the plugin folder and the config of the user; the question goes when the look
// at the checkout finds no changes that are not committed.
#[test]
fn yes_opens_a_chat_with_the_syntax_instructions() {
    use crate::core::side_chats::{Cmd as ForkCmd, Told};
    let mut app = app();
    found(&mut app, &["proto"]);
    let mut cmds = press(&mut app, "yes");
    assert!(!app.syntaxes.asking());
    assert!(app.agent.view().shown(), "the chat shows");
    let ticket = cmds.iter().find_map(|c| {
        if let Cmd::AgentGroup(agent::Cmd::Forks(ForkCmd::Dirty { ticket, .. })) = c {
            Some(*ticket)
        } else {
            None
        }
    });
    let told = Told::Dirty {
        dirty: None,
        ticket: ticket.expect("the new chat looks at the checkout first"),
    };
    cmds.extend(step::update(&mut app, Msg::agent(told), testing::now()));
    let shown = format!(
        "{:?}",
        app.agent.threads().get(&session_key(0)).map(|t| &t.items)
    );
    assert!(
        shown.contains("Find syntax colors for `.proto`"),
        "the chat shows the question: {shown}"
    );
    let all = format!("{cmds:?}");
    assert!(
        all.contains("Give zendo a syntax for each of them"),
        "the instructions go with the question"
    );
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })));
}

// SYNTAX-3, FAIL-1: a yes whose chat cannot open, offline here, says so and writes nothing; the
// question comes again at the next start.
#[test]
fn a_yes_without_the_chat_says_so() {
    let mut app = app();
    app.cfg.offline = true;
    found(&mut app, &["proto"]);
    let cmds = press(&mut app, "yes");
    let flash = app.status.view().said.unwrap_or_default();
    assert!(
        flash.contains("the question comes again at the next start"),
        "{flash}"
    );
    assert!(
        !cmds.iter().any(|c| matches!(c, Cmd::SetConfig { .. })),
        "{cmds:?}"
    );
}

// SYNTAX-1, SYNTAX-13: the start looks for the extensions only while the agent is on, and counts as
// the last input: the popup comes one second after the start at the earliest.
#[test]
fn the_start_looks_only_with_the_agent() {
    for connect in [false, true] {
        let (mut app, cmds) = new::init(
            Config::default(),
            &UserConfig::default(),
            core_app::Machine::default(),
            testing::now(),
            testing::identity(),
            connect,
        );
        assert_eq!(
            cmds.iter().any(|c| matches!(
                c,
                Cmd::Syntax {
                    ask: SyntaxCmd::FindUncovered { .. },
                    ..
                }
            )),
            connect,
            "connect: {connect}"
        );
        let at = app.now;
        step::update(
            &mut app,
            Msg::Syntax(SyntaxMsg::Found {
                exts: vec!["proto".into()],
                file: Default::default(),
            }),
            at,
        );
        assert!(
            !app.syntaxes.asking(),
            "connect {connect}: no popup at once"
        );
    }
}

// SYNTAX-5, COMP-6: the core listens to the plugin folder beside the config of the user, and the
// news of a change there, which names the folder, asks the runtime for a load of that folder.
#[test]
fn a_change_of_the_plugin_folder_asks_for_a_load() {
    let mut app = app();
    let dir = app.cfg.user_config.with_file_name("syntaxes");
    assert!(sub::subscriptions(&app).contains(&sub::Sub::Syntaxes(dir.clone())));
    let cmds = step::update(
        &mut app,
        Msg::Syntax(SyntaxMsg::Changed { dir: dir.clone() }),
        testing::now(),
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, Cmd::Syntax { ask: SyntaxCmd::Load { dir: d }, .. } if *d == dir)),
        "{cmds:?}"
    );
}
