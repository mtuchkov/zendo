//! The start: the first model from the config.
use super::{Api, App, Cmd, Commands, Config, Machine, PathBuf, init};
use crate::core::app::Focus;
use crate::core::app::msg::Msg;
use crate::core::app::{chat, events, modes, shown, side_chat, step};
use crate::core::screen::look;
use crate::core::screen::look::fonts as core_fonts;
use crate::core::shared::agent::{Event, fork_key};
use crate::core::shared::settings::Settings;
use crate::core::shared::state::State;
use crate::core::times;
use crate::core::{agent as core_agent, docs};
use crate::text::session_ids as ids;
use std::path::Path;
use zendo_test_support::testing;

/// The model of a unit test: the start of a run with the default config, now.
pub(in crate::core) fn app() -> App {
    app_of(Config::default())
}

/// The keymap of the key config `text` in the model `app`, as the root takes it when a write of
/// the keys ends: by the message of the change of a key (REKEY-2, MODEL-3).
pub(in crate::core) fn rekeyed(app: &mut App, text: &str) {
    use crate::core::screen::rekey::{KeysNow, Msg as RekeyMsg};
    use crate::keys::{KeyConfig, Keymap};
    let cfg: KeyConfig = toml::from_str(text).expect("a key config");
    let now = KeysNow {
        path: PathBuf::from("keys.toml"),
        keys: Keymap::new(None, &cfg).0,
        problems: Vec::new(),
        file: None,
    };
    let written = RekeyMsg::Written {
        word: "keys".into(),
        result: Ok(Box::new(now)),
    };
    step::update(app, Msg::Rekey(written), times::now());
}

/// The model of a unit test with the chat on agent session `shown`, and the fork `0-0` of agent
/// session 0 as a tab that does not show; the fork.
pub(in crate::core) fn with_fork(shown: usize) -> (App, usize) {
    let mut app = app();
    let fork = ids::fork(0, 0);
    step::run(&mut app, |app, cmds| {
        chat::open_panel(app, cmds);
        let open = core_agent::Msg::side_open_fork(0, fork, false);
        side_chat::sides_msg(app, cmds, open);
        chat::switch_session(app, cmds, shown);
    });
    (app, fork)
}

/// A question of the agent waits in the chat of `fork`: its tab shows `!` (ASIDE-20).
pub(in crate::core) fn fork_waits(app: &App, fork: usize) -> bool {
    let key = fork_key(fork);
    let thread = app.agent.threads().get(&key);
    thread.and_then(|t| t.asking()).is_some()
}

/// A unit test of the core puts the focus on `pane` and changes nothing else: the world of a test
/// that no message makes, as the search moves it to the note and keeps the keys of the transcript
/// (MODEL-3). A focus message also gives the keys of the chat to its input (PANES-46).
pub(in crate::core) fn focus_in(app: &mut App, pane: Focus) {
    app.focus = pane;
}

/// A unit test of the core changes the agent group past the root: a test of the pillar builds a
/// thread with chosen items, or gives the group a message and drops its out-messages, the world of
/// a test that no message of the root makes (MODEL-3).
pub(in crate::core) fn agent_in(app: &mut App) -> &mut core_agent::Agent {
    shown::kept::tests::agent_in(app)
}

/// A unit test of the core changes the saved state past the root: the world of a test that no
/// message makes (MODEL-3).
pub(in crate::core) fn state_in(app: &mut App) -> &mut State {
    &mut app.state
}

/// A unit test of the core changes the docs group past the root: it gives the group a message and
/// drops its out-messages, the world of a test that no message of the root makes (MODEL-3).
pub(in crate::core) fn docs_in(app: &mut App) -> &mut docs::Docs {
    shown::kept::tests::docs_in(app)
}

/// The model of a unit test: the start of a run with the config `cfg`, now.
pub(in crate::core) fn app_of(cfg: Config) -> App {
    init(
        cfg,
        &Settings::default(),
        Machine::default(),
        times::now(),
        testing::identity(),
        false,
    )
    .0
}

// PROFILE-14: an error in `name_models` turns the name model off, one in `hint_models` the key
// hints, and one in `env` both; the light models that the runtime finds do not count then (the
// review of the merge of main, R-3).
#[test]
fn a_broken_strict_setting_turns_its_light_model_off() {
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    for (off, names, hints) in [
        ("name_models", false, true),
        ("hint_models", true, false),
        ("env", false, false),
        ("nothing", true, true),
    ] {
        let mut cfg = Config::default();
        if off != "nothing" {
            cfg.agent_env
                .off
                .insert(off.into(), format!("{off}: broken: the setting is off"));
        }
        let (mut app, _) = init(
            cfg,
            &Settings::default(),
            Machine::default(),
            times::now(),
            testing::identity(),
            false,
        );
        step::update(
            &mut app,
            Msg::agent(core_agent::Msg::light_found(
                Some(api.clone()),
                Some(api.clone()),
            )),
            times::now(),
        );
        let names_on = !app.agent.naming_off();
        assert_eq!(
            (names_on, app.rekey.api().is_some()),
            (names, hints),
            "{off}"
        );
    }
}

// CORE-6, MODEL-3 (S13B-5): what the runtime read from the machine comes into `init`: the fonts
// and the message board are in the first model, and the board opens with nothing to send.
#[test]
fn init_takes_the_facts_of_the_machine() {
    let start = |machine| {
        init(
            Config::default(),
            &Settings::default(),
            machine,
            times::now(),
            testing::identity(),
            false,
        )
    };
    let fonts = (
        vec![PathBuf::from("/fonts")],
        PathBuf::from("/recipes.toml"),
        "kitty".to_string(),
    );
    let machine = Machine {
        version: "zendo 1".into(),
        fonts,
        board: Some((PathBuf::from("/board"), "repo".into())),
        ..Machine::default()
    };
    let (app, first) = start(machine);
    assert_eq!(app.machine.version, "zendo 1");
    let mut app = app;
    let mut cmds = Commands::default();
    modes::look_msg(&mut app, &mut cmds, look::Msg::open());
    let seen = core_fonts::Cmd::Look {
        dirs: vec![PathBuf::from("/fonts")],
        recipes: PathBuf::from("/recipes.toml"),
        terminal: "kitty".into(),
    };
    assert!(
        matches!(&cmds.root[..], [Cmd::Look(look::Cmd::Look(ask))] if *ask == seen),
        "the font list looks at the fonts of the machine: {:?}",
        cmds.root
    );
    let board = app.agent.board_sub(Vec::new());
    assert!(
        matches!(&board, Some(core_agent::Sub::Board(w)) if w.dir == Path::new("/board") && w.repo == "repo"),
        "{board:?}"
    );
    let kinds = |cmds: &[Cmd]| {
        cmds.iter()
            .map(|c| {
                format!("{c:?}")
                    .split([' ', '(', '{'])
                    .next()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        kinds(&first),
        kinds(&start(Machine::default()).1),
        "the board asks for nothing at the start"
    );
}

// MSG-2, MODEL-3 (S13B-5): the keyboard protocol of the terminal comes as a message, in a step.
#[test]
fn the_keyboard_protocol_comes_as_a_message() {
    let mut app = app();
    assert!(!app.keys.legacy);
    step::update(&mut app, Msg::Keyboard { legacy: true }, times::now());
    assert!(app.keys.legacy);
}

/// The agent of `app` starts and tells its name: it is idle.
fn idle_agent(app: &mut App) {
    let start = core_agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    let ready = core_agent::Msg::from(Event::Ready {
        agent: "claude".into(),
        can_load: true,
        can_image: true,
        can_fork: true,
        can_instructions: true,
    });
    step::run(app, |a, c| {
        events::agent_msg(a, c, start);
        events::agent_msg(a, c, ready);
    });
}

// WORK-18, WORK-19, PROFILE-14: `auto_recap = false` turns the automatic recaps off, and so does an error of
// `auto_recap` in any file of the run, over a `true` of an earlier file; by default they are on.
#[test]
fn auto_recap_false_or_an_error_turns_the_idle_recaps_off() {
    let now = times::now();
    let on = |cfg: Config, user: Settings| {
        let mut app = init(
            cfg,
            &user,
            Machine::default(),
            now,
            testing::identity(),
            false,
        )
        .0;
        idle_agent(&mut app);
        app.agent.recap_at(now.instant).is_some()
    };
    assert!(on(Config::default(), Settings::default()), "on by default");
    assert!(on(
        Config::default(),
        Settings {
            auto_recap: Some(true),
            ..Settings::default()
        }
    ));
    assert!(!on(
        Config::default(),
        Settings {
            auto_recap: Some(false),
            ..Settings::default()
        }
    ));
    let mut cfg = Config::default();
    cfg.agent_env.off.insert(
        "auto_recap".into(),
        "auto_recap: broken: zendo writes no recap by itself".into(),
    );
    assert!(
        !on(
            cfg,
            Settings {
                auto_recap: Some(true),
                ..Settings::default()
            }
        ),
        "an error turns them off"
    );
}

// COMMAND-8, FAIL-1, #354: a line of the log of the start that does not go into the log
// shows after the words that show, and hides none; the words of the start come first.
#[test]
fn a_failure_of_the_log_of_the_start_waits_for_the_words_that_show() {
    use crate::core::screen::status::{self, FLASH};
    use crate::core::shared::LogFailure;
    use std::time::Duration;
    let mut app = app();
    let at = app.now;
    app.status.update(
        status::Msg::SayEach(vec!["one".into(), "two".into()]),
        at.instant,
    );
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    let cmds = step::update(
        &mut app,
        Msg::agent(core_agent::Msg::from(core_agent::LogLines::failed(
            failure.clone(),
        ))),
        at,
    );
    assert!(
        cmds.iter()
            .all(|c| !matches!(c, Cmd::Agent(core_agent::Cmd::Log(_)))),
        "{cmds:?}"
    );
    let said = |app: &App| app.status.view().said.unwrap_or_default();
    assert_eq!(said(&app), "one", "the failure hides no words");
    let mut later = at.instant;
    let mut shown = Vec::new();
    for _ in 0..2 {
        later += FLASH + Duration::from_millis(1);
        app.status.update(status::Msg::Tick, later);
        shown.push(said(&app));
    }
    assert_eq!(shown, ["two".to_string(), failure.words()]);
}

/// A look at the disk saw the notes or the open document change: the docs group scans again the
/// large document that shows (A6W-31), as after a look with `notes` changed.
pub fn touched(app: &mut App, cmds: &mut Commands) {
    use crate::core::app::files_apply;

    files_apply::docs_msg(app, cmds, docs::Msg::large_touched());
}
