//! The names of the agent in the texts of the UI (CODEXCLI-4).
use super::App;
use crate::core::app::handoff::handoff_command;
use crate::core::app::new::tests;
use crate::core::app::{Commands, events};
use crate::core::shared::profile::{CLAUDE, CODEX};
use crate::core::{agent, jobs};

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
    let flash = jobs::Out::RecapFlash("use {agent}".into());
    events::agent_said(&mut app, &mut cmds, vec![agent::Out::Jobs(flash)]);
    assert_eq!(flash_of(&app), "use Claude");
}

// ZENDO-2: an agent that zendo asked for and that has not told its name is late only past its
// limit, 60 s for a command that is no `npx`; the status bar wakes 1 ms past the limit.
#[test]
fn the_agent_is_late_only_past_its_limit() {
    use crate::core::link;
    use std::time::Duration;
    let mut app = tests::app();
    app.cfg.agent = "claude-code-acp".into();
    let (asked, limit) = (app.now.instant, Duration::from_secs(60));
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    events::agent_msg(&mut app, &mut Commands::default(), agent::Msg::Link(start));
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
