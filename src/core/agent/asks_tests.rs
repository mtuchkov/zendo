//! The questions for a name or a title that no light model takes, in the agent group alone
//! (COMP-4): the group asks them in a throwaway session of the agent, with no out to the root.
use super::super::{Agent, Cmd, Msg, Out};
use crate::core::shared::agent;
use crate::core::shared::agent::api::Api;
use crate::core::titles::TitleJob;
use crate::core::{jobs, link};
use crate::testing;

/// A group whose agent runs.
fn running() -> Agent {
    let mut g = Agent::default();
    let start = Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    g.update(start, testing::now());
    g
}

/// The prompt of the only out, a command for the agent: its throwaway session and its text.
fn prompt_of(outs: &[Out]) -> Option<(&str, &str)> {
    match outs {
        [Out::LinkAsk(Cmd::Link(link::Cmd::Agent(agent::Cmd::Prompt { key, text, .. })))] => {
            Some((key.as_str(), text.as_str()))
        }
        _ => None,
    }
}

// NAMES-15, NAMES-16, NAMES-1, COMP-3, COMP-7 (#314): where no light model answers, the group asks
// for the name of the session in a throwaway session of the agent: the jobs hold the job of the
// name, and the prompt goes to the agent; nothing goes to the root.
#[test]
fn a_name_that_no_light_model_takes_goes_to_a_throwaway_session() {
    let mut g = running();
    let outs = g.update(
        Msg::ask_name(0, "c".into(), "name it".into()),
        testing::now(),
    );
    assert_eq!(
        prompt_of(&outs),
        Some(("(recap) name 1", "name it")),
        "{outs:?}"
    );
    assert!(
        g.jobs()
            .job()
            .is_some_and(|j| j.name == Some((0, "c".into())) && !j.is_recap())
    );
}

// NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, COMP-3, COMP-7 (#314): where no light model answers, the
// group asks for the title of the float in the throwaway session of the titles: the jobs hold the
// job of the title, and the prompt goes to the agent; nothing goes to the root.
#[test]
fn a_title_that_no_light_model_takes_goes_to_a_throwaway_session() {
    let mut g = running();
    let opened = testing::now().local;
    let outs = g.update(
        Msg::ask_title(opened, Some("Old".into()), "title it".into()),
        testing::now(),
    );
    assert_eq!(
        prompt_of(&outs),
        Some(("(recap) title", "title it")),
        "{outs:?}"
    );
    let title = TitleJob {
        opened,
        old: Some("Old".into()),
    };
    assert!(g.jobs().job().is_some_and(|j| j.title == Some(title)));
}

// NAMES-15, COMP-7 (#314): while a light model answers, the question goes to it and waits for its
// answer, and no job starts.
#[test]
fn a_question_that_the_light_model_takes_starts_no_job() {
    let mut g = running();
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    g.update(Msg::from(link::News::ApiChecked(Some(api))), testing::now());
    let outs = g.update(
        Msg::ask_name(0, "c".into(), "name it".into()),
        testing::now(),
    );
    assert!(
        matches!(
            &outs[..],
            [Out::LinkAsk(Cmd::Link(link::Cmd::AskApi { prompt, .. }))] if prompt == "name it"
        ),
        "{outs:?}"
    );
    assert!(g.asks_light_model() && g.jobs().job().is_none());
}

// NAMES-1, NAMES-16, COMP-3 (#314): the turn of the throwaway session of a name ends: the group
// forgets the session, and the answer of the job goes up for the names of the root.
#[test]
fn the_answer_of_a_throwaway_name_goes_up_as_the_answer_of_its_job() {
    let mut g = running();
    g.update(
        Msg::ask_name(0, "c".into(), "name it".into()),
        testing::now(),
    );
    let text = agent::Event::Text {
        key: "(recap) name 1".into(),
        text: "fox".into(),
    };
    g.update(Msg::from(text), testing::now());
    let end = agent::Event::TurnEnd {
        key: "(recap) name 1".into(),
        stop: "end".into(),
    };
    let outs = g.update(Msg::from(end), testing::now());
    let named = outs.iter().any(|o| {
        matches!(o, Out::Jobs(jobs::Out::NameAnswered { n: 0, id, answer })
            if id == "c" && answer == "fox")
    });
    assert!(named, "{outs:?}");
    assert!(g.jobs().job().is_none());
}
