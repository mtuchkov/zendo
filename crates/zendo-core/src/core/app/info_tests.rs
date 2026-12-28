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

// ZENDO-2: an agent that zendo asked for and that has not told its name is late only past its
// limit, 60 s for a command that is no `npx`; the status bar wakes 1 ms past the limit.
#[test]
fn the_agent_is_late_only_past_its_limit() {
    use std::time::Duration;
    let mut app = tests::app();
    app.cfg.agent = "claude-code-acp".into();
    let (asked, limit) = (app.now.instant, Duration::from_secs(60));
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

// PANES-72, PANES-22: while the file that a change of `width` goes to sets it, its width applies
// over the width of the repository, and the width keys send the text column to that file, not to
// the state of the repository; the answer says the width, and that it is not saved when the write
// failed.
#[test]
fn the_width_keys_send_the_text_column_to_the_file_that_sets_it() {
    use crate::core::app::{At, Cmd, Msg, Setting, step};
    let mut app = tests::app();
    (app.width_default, app.width_layered, app.state.column) = (60, true, Some(90));
    assert_eq!(super::column_width(&app), 60, "the width of the file");
    let mut cmds = Commands::default();
    super::change_width(&mut app, &mut cmds, 4);
    assert_eq!(super::column_width(&app), 64);
    assert_eq!(app.state.column, Some(90), "the repository keeps its width");
    let sent: Vec<&Cmd> = cmds.root.iter().collect();
    assert!(
        matches!(
            sent[..],
            [Cmd::SetConfig {
                setting: Setting::Width(64),
                ..
            }]
        ),
        "{sent:?}"
    );
    let at: At = app.now;
    let failure = Some("disk full".to_string());
    let msg = Msg::ConfigSet {
        setting: Setting::Width(64),
        failure,
    };
    step::update(&mut app, msg, at);
    assert_eq!(flash_of(&app), "text width 64; not saved: disk full");
    // Without such a file, the repository keeps the width (PANES-22).
    app.width_layered = false;
    let mut cmds = Commands::default();
    super::change_width(&mut app, &mut cmds, 4);
    assert_eq!((super::column_width(&app), app.width_default), (94, 64));
    assert!(
        matches!(cmds.root[..], [Cmd::Write { .. }]),
        "{:?}",
        cmds.root
    );
}
