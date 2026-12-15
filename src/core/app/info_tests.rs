//! The names of the agent in the texts of the UI (CODEXCLI-4).
use super::App;
use crate::core::{agent, recaps};
use crate::core::app::{Commands, events};
use crate::core::app::new::tests;
use crate::core::app::work::recap;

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
    events::agent_said(&mut app, &mut cmds, vec![agent::Out::Flash("{cli} started anyway".into())]);
    assert_eq!(flash_of(&app), "Claude Code started anyway");
    recap::recaps_said(&mut app, &mut cmds, recaps::Out::Flash("use {agent}".into()));
    assert_eq!(flash_of(&app), "use Claude");
}
