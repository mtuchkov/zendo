//! The link without an app and without an agent process (ADR 0008).
use super::*;

// ADR 0008, COMMAND-1: before the agent starts, a command for it goes nowhere; the start and
// each later command are commands for the runtime, in their order.
#[test]
fn a_link_without_an_agent_sends_nothing() {
    use crate::app::Cmd as Ask;
    let mut l = AgentLink::with_name_model(Some("light".into()));
    assert!(!l.running() && !l.ready());
    l.update(Msg::Send(Cmd::Cancel { key: "k".into() }));
    assert!(l.take_out().is_empty());
    let asked = Instant::now();
    l.update(Msg::Start { command: "agent".into(), env: Default::default(), root: "/repo".into(), log: "/repo/.zendo/agent.log".into(), now: asked });
    // ZENDO-2: an agent that has not told its name after the limit does not answer.
    let limit = std::time::Duration::from_secs(60);
    assert!(!l.late(asked + limit, limit) && l.late(asked + limit * 2, limit));
    l.update(Msg::Send(Cmd::Cancel { key: "k".into() }));
    assert!(l.running());
    assert!(matches!(l.take_out()[..], [Ask::StartAgent { .. }, Ask::Agent(Cmd::Cancel { .. })]));
    l.update(Msg::Down("the agent ended".into()));
    l.update(Msg::Send(Cmd::Cancel { key: "k".into() }));
    assert!(!l.running() && l.take_out().is_empty());
    assert_eq!(l.name_model().as_deref(), Some("light"));
    l.update(Msg::NameModel(None));
    assert_eq!(l.name_model(), None);
}

// ADR 0008, COMP-4, CLAUDE-1, CLAUDE-37: the agent is ready from the time it tells its name and
// whether it takes images; when it goes down, the reason stays.
#[test]
fn the_agent_is_ready_with_its_name_and_leaves_a_reason_when_it_goes() {
    let mut l = AgentLink::default();
    l.update(Msg::Ready { name: "claude".into(), images: true });
    assert!(l.ready() && l.images() && l.down().is_none());
    assert_eq!(l.name(), Some("claude"));
    l.update(Msg::Down("the agent ended".into()));
    assert_eq!(l.down(), Some("the agent ended"));
    assert!(!l.running());
}

// COMP-4, NAMES-15, NAMES-19, NAMES-21: the light model counts after the runtime checked its login; a question
// to it is open until its answer comes.
#[test]
fn the_api_counts_after_its_check_and_keeps_the_open_questions() {
    use crate::app::Cmd as Ask;
    let api = Api { path: "claude".into(), model: "haiku".into(), effort: None, env: Default::default() };
    let mut l = AgentLink::default();
    l.update(Msg::AskApi { question: Question::Keys(1), prompt: "no api yet".into(), image: None });
    assert!(l.take_out().is_empty() && l.api_asks().is_empty());
    l.update(Msg::StartApi(Some(api.clone())));
    assert!(l.api_pending() && l.api().is_none());
    assert!(matches!(l.take_out()[..], [Ask::CheckApi(_)]));
    l.update(Msg::Api(Some(api)));
    l.update(Msg::AskApi { question: Question::Keys(1), prompt: "which key".into(), image: None });
    assert_eq!(l.api_asks(), [Question::Keys(1)]);
    assert!(matches!(l.take_out()[..], [Ask::AskApi { .. }]));
    assert!(l.update(Msg::Answered { question: Question::Keys(1), error: None }).is_empty());
    assert!(l.api_asks().is_empty());
    // NAMES-19: an error of the API shows once.
    let failed = |l: &mut AgentLink| l.update(Msg::Answered { question: Question::Keys(2), error: Some("down".into()) });
    assert_eq!(failed(&mut l), [Out::Flash("names through the API: down".into())]);
    assert!(failed(&mut l).is_empty(), "once");
}
