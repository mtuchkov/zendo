//! The names of the agent in the texts of the UI (CODEXCLI-4).
use super::App;
use crate::core::agent;
use crate::core::app::handoff::handoff_command;
use crate::core::app::new::tests;
use crate::core::app::{Commands, events};
use crate::core::shared::agent::JobsOut;
use crate::core::shared::profile::{CLAUDE, CODEX};

fn flash_of(app: &App) -> String {
    app.status.view().said.unwrap_or_default()
}

// CODEXCLI-4: a component says `{agent}` and `{cli}`; the root shows the names of the agent of the
// config in their place, in the flashes of the agent group and of the recaps.
#[test]
fn the_root_fills_the_names_in_what_the_components_say() {
    let mut app = tests::app();
    app.cfg.agent = "claude".into();
    let mut cmds = Commands::default();
    events::agent_said(
        &mut app,
        &mut cmds,
        vec![agent::Out::Flash("{cli} started anyway".into())],
    );
    assert_eq!(flash_of(&app), "Claude Code started anyway");
    let flash = JobsOut::RecapFlash("use {agent}".into());
    events::agent_said(&mut app, &mut cmds, vec![agent::Out::Jobs(flash)]);
    assert_eq!(flash_of(&app), "use Claude");
}

// ZENDO-2, CLAUDE-69: an agent that zendo asked for and that has not told its name is late only
// past its limit, 10 s for a command that is no `npx`; the status bar wakes 1 ms past the limit.
#[test]
fn the_agent_is_late_only_past_its_limit() {
    use std::time::Duration;
    let mut app = tests::app();
    app.cfg.agent = "claude-code-acp".into();
    let (asked, limit) = (app.now.instant, Duration::from_secs(10));
    let start = agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    events::agent_msg(&mut app, &mut Commands::default(), start);
    assert_eq!(
        super::agent_late_at(&app),
        Some(asked + limit + Duration::from_millis(1))
    );
    app.now.instant = asked + limit;
    assert!(!super::agent_late(&app), "at the limit");
    assert_eq!(
        super::agent_late_at(&app),
        Some(asked + limit + Duration::from_millis(1))
    );
    app.now.instant = asked + limit + Duration::from_millis(1);
    assert!(super::agent_late(&app), "past the limit");
    assert_eq!(super::agent_late_at(&app), None, "the time is over");
}

// CLAUDE-69: an agent that answers after its limit is no longer late: the warning of the status bar
// goes with the answer.
#[test]
fn the_warning_goes_when_the_late_agent_answers() {
    use std::time::Duration;
    let mut app = tests::app();
    app.cfg.agent = "claude-code-acp".into();
    let asked = app.now.instant;
    let start = agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    events::agent_msg(&mut app, &mut Commands::default(), start);
    app.now.instant = asked + Duration::from_secs(11);
    assert!(super::agent_late(&app), "past the limit");
    assert!(super::warning(&app).is_some_and(|w| w.contains("does not answer")));
    let ready = agent::Msg::agent_ready("claude".into(), false, false);
    events::agent_msg(&mut app, &mut Commands::default(), ready);
    assert!(!super::agent_late(&app), "the agent answered");
    assert_eq!(
        super::warning(&app),
        None,
        "the warning goes with the answer"
    );
}

// CODEXCLI-1, CODEXCLI-2: the profile builds the command line of the hand-off; only Claude Code
// gets the options of Claude Code.
#[test]
fn the_profile_builds_the_command_line_of_the_handoff() {
    let codex = handoff_command(&CODEX).expect("Codex has a hand-off");
    assert_eq!(
        (codex.program.as_str(), codex.args, codex.claude),
        ("codex", vec!["resume".to_string()], false)
    );
    let claude = handoff_command(&CLAUDE).expect("Claude has a hand-off");
    assert_eq!(
        (claude.program.as_str(), claude.args, claude.claude),
        ("claude", vec!["--resume".to_string()], true)
    );
}

// CLAUDE-69: an `npx` command may download the adapter first, so it is late only past 180 s.
#[test]
fn an_agent_of_npx_has_time_to_download() {
    use std::time::Duration;
    let mut app = tests::app();
    app.cfg.agent = "npx @agentclientprotocol/claude-agent-acp".into();
    let asked = app.now.instant;
    let start = agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    events::agent_msg(&mut app, &mut Commands::default(), start);
    app.now.instant = asked + Duration::from_secs(180);
    assert!(!super::agent_late(&app), "at the limit");
    app.now.instant = asked + Duration::from_secs(180) + Duration::from_millis(1);
    assert!(super::agent_late(&app), "past the limit");
}
