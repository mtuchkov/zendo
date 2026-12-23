//! The messages of the agent group in the root (COMP-3, COMP-7).
use super::agent_msg;
use crate::core::agent;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{Cmd, Commands, step};
use crate::core::shared::agent::Cmd as AgentCmd;
use crate::core::shared::agent::api::Api;
use crate::testing;

// NAMES-15, NAMES-16 (#314): the root only asks the group for a name; with no light model the group
// asks the agent in a throwaway session, and with one the question goes to the light model. Both
// are commands of the link in the step, and nothing comes back to the root.
#[test]
fn an_ask_of_the_root_goes_to_the_light_model_or_to_a_throwaway_session() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    let start = agent::Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    agent_msg(&mut app, &mut cmds, start);
    cmds.link.clear();
    let ask = || agent::Msg::ask_name(0, "s".into(), "which name".into());
    agent_msg(&mut app, &mut cmds, ask());
    assert!(
        matches!(&cmds.link[..], [Cmd::Agent(c)]
            if matches!(c.to_agent(), Some(AgentCmd::Prompt { key, text, .. }) if key == "(recap) name 1" && text == "which name")),
        "{:?}",
        cmds.link
    );
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let checked = Msg::agent(agent::Msg::light_checked(Some(api)));
    step::update(&mut app, checked, testing::now());
    cmds.link.clear();
    agent_msg(&mut app, &mut cmds, ask());
    assert!(
        matches!(&cmds.link[..], [Cmd::Agent(c)] if c.light_prompt() == Some("which name")),
        "{:?}",
        cmds.link
    );
}
