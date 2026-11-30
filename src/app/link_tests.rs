//! The link without an app and without an agent process (ADR 0008).
use super::*;

// ADR 0008, COMMAND-1: before the agent starts, a command for it goes nowhere; the start and
// each later command are commands for the runtime, in their order.
#[test]
fn a_link_without_an_agent_sends_nothing() {
    use crate::app::Cmd as Ask;
    let mut l = AgentLink::with_name_model(Some("light".into()));
    assert!(!l.running() && !l.ready());
    l.send(Cmd::Cancel { key: "k".into() });
    assert!(l.take_out().is_empty());
    let asked = Instant::now();
    l.start("agent".into(), Default::default(), "/repo".into(), "/repo/.zendo/agent.log".into(), asked);
    // ZENDO-2: an agent that has not told its name after the limit does not answer.
    let limit = std::time::Duration::from_secs(60);
    assert!(!l.late(asked + limit, limit) && l.late(asked + limit * 2, limit));
    l.send(Cmd::Cancel { key: "k".into() });
    assert!(l.running());
    assert!(matches!(l.take_out()[..], [Ask::StartAgent { .. }, Ask::Agent(Cmd::Cancel { .. })]));
    l.disconnect("the agent ended".into());
    l.send(Cmd::Cancel { key: "k".into() });
    assert!(!l.running() && l.take_out().is_empty());
    assert_eq!(l.name_model().as_deref(), Some("light"));
    l.set_name_model(None);
    assert_eq!(l.name_model(), None);
}

// ADR 0008: the agent is ready from the time it tells its name; when it goes down, the reason stays.
#[test]
fn the_agent_is_ready_with_its_name_and_leaves_a_reason_when_it_goes() {
    let mut l = AgentLink::default();
    l.set_name("claude".into());
    l.set_images(true);
    assert!(l.ready() && l.images() && l.down().is_none());
    assert_eq!(l.name(), Some("claude"));
    l.disconnect("the agent ended".into());
    assert_eq!(l.down(), Some("the agent ended"));
    assert!(!l.running());
}

// ADR 0008, NAMES-10: the link keeps the size and the time of the last question for a name.
#[test]
fn the_last_question_for_a_name_is_kept() {
    let mut l = AgentLink::default();
    assert!(l.asked("id").is_none());
    l.ask_name("id", 10, Instant::now());
    l.ask_name("id", 40, Instant::now());
    assert_eq!(l.asked("id").map(|a| a.size), Some(40));
}

// ADR 0008, CLAUDE-37: the answer for the name of an image comes in parts, and goes with the turn.
#[test]
fn the_name_of_an_image_comes_in_parts() {
    let mut l = AgentLink::default();
    assert!(l.no_image_waits());
    l.name_image("k".into(), "/tmp/a.png".into());
    l.image_text("k", "sun");
    l.image_text("k", "set");
    l.image_text("other", "lost");
    assert!(!l.no_image_waits());
    assert_eq!(l.take_image("k"), Some(("/tmp/a.png".into(), "sunset".to_string())));
    assert!(l.take_image("k").is_none() && l.no_image_waits());
}

// NAMES-15, NAMES-21: the light model counts after the runtime checked its login; a question
// to it is open until its answer comes.
#[test]
fn the_api_counts_after_its_check_and_keeps_the_open_questions() {
    use crate::app::Cmd as Ask;
    let api = Api { path: "claude".into(), model: "haiku".into(), effort: None, env: Default::default() };
    let mut l = AgentLink::default();
    l.ask_api(Question::Keys(1), "no api yet".into(), None);
    assert!(l.take_out().is_empty() && l.api_asks().is_empty());
    l.start_api(Some(api.clone()));
    assert!(l.api_pending() && l.api().is_none());
    assert!(matches!(l.take_out()[..], [Ask::CheckApi(_)]));
    l.set_api(Some(api));
    l.ask_api(Question::Keys(1), "which key".into(), None);
    assert_eq!(l.api_asks(), [Question::Keys(1)]);
    assert!(matches!(l.take_out()[..], [Ask::AskApi { .. }]));
    l.api_answered(&Question::Keys(1));
    assert!(l.api_asks().is_empty());
}
