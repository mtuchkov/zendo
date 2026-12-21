//! The messages of the agent group in the root (COMP-3, COMP-7).
use super::ask_light;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{Cmd, Commands, step};
use crate::core::shared::agent::api::Api;
use crate::core::{agent, link};
use crate::testing;

// NAMES-15, NAMES-16 (#314): with no light model the link does not ask, and the prompt comes back
// for a throwaway session; with one, the question goes to the light model and nothing comes back.
#[test]
fn ask_light_asks_the_light_model_or_gives_the_prompt_back() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    let question = || link::Question::Name {
        n: 0,
        id: "s".into(),
    };
    let back = ask_light(&mut app, &mut cmds, question(), "which name".into());
    assert_eq!(back.as_deref(), Some("which name"));
    assert!(cmds.link.is_empty(), "{:?}", cmds.link);
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let checked = Msg::agent(link::News::ApiChecked(Some(api)));
    step::update(&mut app, checked, testing::now());
    let asked = ask_light(&mut app, &mut cmds, question(), "which name".into());
    assert_eq!(asked, None);
    assert!(
        matches!(&cmds.link[..], [Cmd::Agent(agent::Cmd::Link(link::Cmd::AskApi { prompt, .. }))] if prompt == "which name"),
        "{:?}",
        cmds.link
    );
}
