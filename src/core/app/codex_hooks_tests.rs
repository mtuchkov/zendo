use super::{App, Cmd, Commands, PathBuf, ask_at_start, trust_msg, waits};
use crate::core::app::app_config::Config;
use crate::core::codex_trust::{Answer, CodexTrust, Msg as TrustMsg, Told};
use crate::core::transcript::session_key;

/// An app whose Codex config is not trusted, with a thread in agent sessions 0 to 2.
fn app() -> App {
    let codex = crate::session::Command {
        program: "codex".into(),
        args: vec!["resume".into()],
        claude: false,
        codex: Some(false),
    };
    let cfg = Config {
        programs: crate::core::app::Programs {
            handoff: Some(codex),
            ..Default::default()
        },
        ..Config::default()
    };
    let user = crate::setup::config::UserConfig::default();
    let mut app = crate::core::app::new::init(
        cfg,
        &user,
        crate::core::app::Machine::default(),
        crate::testing::now(),
        crate::testing::identity(),
        false,
    )
    .0;
    app.machine.codex = CodexTrust::of(
        Some(PathBuf::from("/codex/config.toml")),
        None,
        PathBuf::from("zendo"),
    );
    for n in 0..3 {
        app.state
            .set_session(&app.cfg.threads_key(), &session_key(n), format!("s{n}"));
    }
    app
}

/// The checks of the trust in `cmds`.
fn checks(cmds: &Commands) -> usize {
    cmds.root
        .iter()
        .filter(|c| matches!(c, Cmd::Codex(crate::core::codex_trust::Cmd::Check { .. })))
        .count()
}

/// The answer of the runtime: the config does not trust the hooks of zendo.
fn untrusted() -> TrustMsg {
    TrustMsg::Told(Told::Checked {
        trusted: false,
        state: "s".into(),
        said_no: false,
    })
}

// CODEXCLI-6, CMD-31, COMP-3: the root starts Codex in each slot that waited once the popup has
// its answer, and no slot before.
#[test]
fn every_start_waits_for_the_answer() {
    let mut app = app();
    let mut cmds = Commands::default();
    waits(&mut app, &mut cmds, 0, None);
    waits(&mut app, &mut cmds, 1, None);
    assert_eq!(checks(&cmds), 1, "a check runs: no second one");
    trust_msg(&mut app, &mut cmds, untrusted());
    assert!(app.machine.codex.asking());
    waits(&mut app, &mut cmds, 2, None);
    assert!((0..3).all(|n| !app.agent.cli().running(n)), "all wait");
    trust_msg(&mut app, &mut cmds, TrustMsg::Answer(Answer::No));
    assert!(
        (0..3).all(|n| app.agent.cli().running(n)),
        "each start goes after the answer"
    );
}

/// An app with Claude Code of agent session 0 started, and `typed` in the chat input.
fn in_claude_code(typed: &str) -> (App, Commands) {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    app.state
        .set_session(&app.cfg.threads_key(), &session_key(0), "s0".into());
    let claude = crate::session::Command {
        program: "claude".into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    };
    crate::core::app::cli::open_now(&mut app, &mut cmds, 0, None, claude);
    assert!(app.agent.cli().running(0));
    crate::core::app::side_chat::keep_typed(&mut app, &mut cmds, typed);
    (app, Commands::default())
}

/// `/clear` for Claude Code, then `typed` in the input in its place while zendo checks the
/// checkouts, then the answer of the check: what goes to the terminals.
fn clear_then(typed: Option<&str>) -> Vec<Cmd> {
    use crate::core::side_chats::{Cmd as ForkCmd, Told as Checked};
    let (mut app, mut cmds) = in_claude_code("/clear");
    crate::core::app::chat_keys::clear_in_cli(&mut app, &mut cmds);
    let ticket = cmds
        .root
        .into_iter()
        .find_map(|c| {
            if let Cmd::AgentGroup(crate::core::agent::Cmd::Forks(ForkCmd::Dirty {
                ticket, ..
            })) = c
            {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("`/clear` is checked");
    let mut cmds = Commands::default();
    if let Some(typed) = typed {
        crate::core::app::chat::input(&mut app, &mut cmds, crate::core::app::ComposerMsg::TakeText);
        crate::core::app::side_chat::keep_typed(&mut app, &mut cmds, typed);
    }
    let mut cmds = Commands::default();
    let told = crate::core::side_chats::Msg::Told(Checked::Dirty {
        dirty: None,
        ticket,
    });
    crate::core::app::events::agent_msg(&mut app, &mut cmds, crate::core::agent::Msg::Sides(told));
    cmds.into_vec()
        .into_iter()
        .filter(|c| matches!(c, Cmd::Term(_)))
        .collect()
}

// FORK-23: at the answer of the check, `/clear` for Claude Code goes on only while the input holds
// `/clear`: an input that the user changed meanwhile sends nothing.
#[test]
fn a_clear_whose_input_changed_sends_nothing() {
    assert!(
        !clear_then(None).is_empty(),
        "the input holds `/clear`: it goes"
    );
    assert!(clear_then(Some("hello")).is_empty(), "nothing goes");
}

/// The command lines that went to a terminal of zendo in `cmds`.
fn put_lines(cmds: Commands) -> Vec<String> {
    cmds.into_vec()
        .into_iter()
        .filter_map(|c| {
            if let Cmd::Term(crate::core::terms_io::TermCmd::Put { command, .. }) = c {
                Some(command)
            } else {
                None
            }
        })
        .collect()
}

// CODEXCLI-8, CMD-31: *trust in Codex* runs Codex for its review also when the agent is Claude:
// the program of the hand-off counts only when it is Codex.
#[test]
fn the_review_runs_codex_also_with_another_agent() {
    let claude = crate::session::Command {
        program: "claude".into(),
        args: vec!["--resume".into()],
        claude: true,
        codex: None,
    };
    let cfg = Config {
        programs: crate::core::app::Programs {
            handoff: Some(claude.clone()),
            ..Default::default()
        },
        ..Config::default()
    };
    let user = crate::setup::config::UserConfig::default();
    let mut app = crate::core::app::new::init(
        cfg,
        &user,
        crate::core::app::Machine::default(),
        crate::testing::now(),
        crate::testing::identity(),
        false,
    )
    .0;
    app.machine.codex = CodexTrust::of(
        Some(PathBuf::from("/codex/config.toml")),
        None,
        PathBuf::from("zendo"),
    );
    let mut cmds = Commands::default();
    ask_at_start(
        &mut app,
        &mut cmds,
        (true, false),
        PathBuf::new(),
        String::new(),
    );
    trust_msg(&mut app, &mut cmds, untrusted());
    let mut cmds = Commands::default();
    trust_msg(&mut app, &mut cmds, TrustMsg::Answer(Answer::InCodex));
    let lines = put_lines(cmds);
    assert!(
        lines.iter().any(|l| l.contains(" 'codex' '-c' ")),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|l| l.contains(&format!("'{}'", claude.program))),
        "{lines:?}"
    );
}

/// The checks of the font recipe that a start with the marks `again` in the terminal `terminal`
/// queues.
fn recipe_checks_at_start(again: &[&str], terminal: &str) -> Vec<String> {
    let machine = crate::core::app::Machine {
        fonts: (Vec::new(), PathBuf::from("/fonts.toml"), terminal.into()),
        ask_again: again.iter().map(|m| m.to_string()).collect(),
        ..Default::default()
    };
    let user = crate::setup::config::UserConfig::default();
    let first = crate::core::app::new::init(
        Config::default(),
        &user,
        machine,
        crate::testing::now(),
        crate::testing::identity(),
        false,
    )
    .1;
    first
        .into_iter()
        .filter_map(|c| {
            if let Cmd::Codex(crate::core::codex_trust::Cmd::Recipe { terminal, .. }) = c {
                Some(terminal)
            } else {
                None
            }
        })
        .collect()
}

// CMD-33: the mark of the font recipe names its terminal: a start in another terminal queues no
// check of the recipe, so it neither asks nor drops the mark; a start in its terminal checks it.
#[test]
fn a_recipe_mark_counts_only_in_its_terminal() {
    let other = crate::setup::answers::recipe_mark("other-term");
    assert!(recipe_checks_at_start(&[&other], "test-term").is_empty());
    assert_eq!(
        recipe_checks_at_start(&[&other], "other-term"),
        ["other-term"]
    );
}
