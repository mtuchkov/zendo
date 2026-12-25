//! The questions for a name or a title that no light model takes, in the agent group alone
//! (COMP-4): the group asks them in a throwaway session of the agent, with no out to the root.
use super::super::{Agent, Cmd, Msg, Out, Start};
use crate::core::agent::background_work::{self as work, titles};
use crate::core::agent::support;
use crate::core::agent::{LightModel as AgentNews, conversation::transcript, sessions};
use crate::core::shared::Item;
use crate::core::shared::Programs;
use crate::core::shared::TitleJob;
use crate::core::shared::agent;
use crate::core::shared::agent::JobsOut;
use crate::core::shared::agent::api::{Api, Light};
use crate::core::shared::agent::session_key;
use crate::core::shared::items::Told;
use crate::core::times;
use std::path::PathBuf;

/// A group whose agent runs.
fn running() -> Agent {
    let mut g = Agent::default();
    let start = Msg::start_agent(
        "agent".into(),
        Default::default(),
        "/r".into(),
        "/r/log".into(),
    );
    g.update(start, times::now());
    g
}

/// A light model of the machine.
fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    }
}

/// The outs of the end of the turn of the throwaway session `key`.
fn end_turn(g: &mut Agent, key: &str) -> Vec<Out> {
    let end = agent::Event::TurnEnd {
        key: key.into(),
        stop: "end".into(),
    };
    g.update(Msg::from(end), times::now())
}

/// The prompt of the only out, a command for the agent: its throwaway session and its text.
fn prompt_of(outs: &[Out]) -> Option<(&str, &str)> {
    match outs {
        [Out::LinkAsk(Cmd::Send(agent::Cmd::Prompt { key, text, .. }))] => {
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
    let outs = g.update(Msg::ask_name(0, "c".into(), "name it".into()), times::now());
    assert_eq!(
        prompt_of(&outs),
        Some(("(recap) name 1", "name it")),
        "{outs:?}"
    );
    let outs = end_turn(&mut g, "(recap) name 1");
    let answered = |o: &Out| matches!(o, Out::Jobs(JobsOut::NameAnswered { n: 0, .. }));
    assert!(
        outs.iter().any(answered),
        "the job of the name ran: {outs:?}"
    );
}

// NAMES-2, NAMES-17, COMP-7: the group asks for the name of a session with the messages of its
// thread and the names that the other sessions took; a session with no thread is not asked.
#[test]
fn the_question_for_a_name_comes_from_the_thread_of_the_session() {
    let mut g = running();
    let none = g.update(Msg::name_question(1, "d".into(), Vec::new()), times::now());
    assert!(prompt_of(&none).is_none(), "{none:?}");
    let item = Item::User("brew green tea".into());
    let key = session_key(0);
    g.update(
        support::to_thread(transcript::Msg::Item { key, item }),
        times::now(),
    );
    let outs = g.update(
        Msg::name_question(0, "c".into(), vec!["oolong".into()]),
        times::now(),
    );
    let (_, text) = prompt_of(&outs).unwrap_or_default();
    assert!(
        text.contains("brew green tea") && text.contains("oolong"),
        "{outs:?}"
    );
}

// NAMES-15, NAMES-16, FLOAT-18, FLOAT-19, COMP-3, COMP-7 (#314): where no light model answers, the
// group asks for the title of the float in the throwaway session of the titles: the jobs hold the
// job of the title, and the prompt goes to the agent; nothing goes to the root. The group tells
// that the question for the title of that float runs.
#[test]
fn a_title_that_no_light_model_takes_goes_to_a_throwaway_session() {
    let mut g = running();
    let opened = times::now().local;
    let outs = g.update(
        Msg::ask_title(opened, Some("Old".into()), "title it".into()),
        times::now(),
    );
    assert_eq!(
        prompt_of(&outs),
        Some(("(recap) title", "title it")),
        "{outs:?}"
    );
    assert!(g.asks_title(opened), "the question for the title runs");
    assert!(!g.asks_title(opened + chrono::Duration::seconds(1)));
    let outs = end_turn(&mut g, "(recap) title");
    let old = Some("Old".to_string());
    let titled = outs.iter().any(|o| {
        matches!(o, Out::Jobs(JobsOut::TitleAnswered { job, .. })
            if *job == TitleJob { opened, old: old.clone() })
    });
    assert!(titled, "the answer keeps the old title: {outs:?}");
}

// NAMES-15, COMP-7 (#314): while a light model answers, the question goes to it and waits for its
// answer, and no job starts.
#[test]
fn a_question_that_the_light_model_takes_starts_no_job() {
    let mut g = running();
    g.update(Msg::from(AgentNews::checked(Some(api()))), times::now());
    let outs = g.update(Msg::ask_name(0, "c".into(), "name it".into()), times::now());
    assert!(
        matches!(
            &outs[..],
            [Out::LinkAsk(Cmd::Light(Light::Ask { prompt, .. }))] if prompt == "name it"
        ),
        "{outs:?}"
    );
    assert!(g.asks_light_model());
    let outs = end_turn(&mut g, "(recap) name 1");
    assert!(outs.is_empty(), "no job of the name: {outs:?}");
}

// NAMES-1, NAMES-16, COMP-3 (#314): the turn of the throwaway session of a name ends: the group
// forgets the session, and the answer of the job goes up for the names of the root.
#[test]
fn the_answer_of_a_throwaway_name_goes_up_as_the_answer_of_its_job() {
    let mut g = running();
    g.update(Msg::ask_name(0, "c".into(), "name it".into()), times::now());
    let text = agent::Event::Text {
        key: "(recap) name 1".into(),
        text: "fox".into(),
    };
    g.update(Msg::from(text), times::now());
    let end = agent::Event::TurnEnd {
        key: "(recap) name 1".into(),
        stop: "end".into(),
    };
    let outs = g.update(Msg::from(end), times::now());
    let named = outs.iter().any(|o| {
        matches!(o, Out::Jobs(JobsOut::NameAnswered { n: 0, id, answer })
            if id == "c" && answer == "fox")
    });
    assert!(named, "{outs:?}");
    let again = end_turn(&mut g, "(recap) name 1");
    assert!(again.is_empty(), "the job went: {again:?}");
}

/// The group of `running()` whose agent told that it takes images, or not.
fn ready(images: bool) -> Agent {
    let mut g = running();
    let ready = agent::Event::Ready {
        agent: "claude".into(),
        can_load: true,
        can_image: images,
        can_fork: true,
    };
    g.update(Msg::from(ready), times::now());
    g
}

// CLAUDE-37, CLAUDE-39, NAMES-15, COMP-3 (#314): the group chooses how a pasted image gets its
// name, from what its link knows: the light model while one answers, else a throwaway session
// where the agent takes images, else no name; the root only tells the paste.
#[test]
fn the_group_chooses_how_a_pasted_image_gets_its_name() {
    let path = PathBuf::from("/tmp/a.png");
    let pasted = || Msg::image_pasted(path.clone());
    let mut g = ready(true);
    let outs = g.update(pasted(), times::now());
    assert!(
        matches!(&prompt_of(&outs), Some((key, _)) if key.ends_with("/tmp/a.png")),
        "{outs:?}"
    );
    let mut g = ready(false);
    let outs = g.update(pasted(), times::now());
    assert!(outs.is_empty(), "no way to ask: {outs:?}");
    g.update(Msg::from(AgentNews::checked(Some(api()))), times::now());
    let outs = g.update(pasted(), times::now());
    assert!(
        matches!(
            &outs[..],
            [Out::LinkAsk(Cmd::Light(Light::Ask { image: Some(p), .. }))] if *p == path
        ),
        "{outs:?}"
    );
}

// PROFILE-14, CLAUDE-37 (#314): with the naming off, a pasted image gets no question.
#[test]
fn with_the_naming_off_a_pasted_image_asks_nothing() {
    let mut g = Agent::of(Start {
        name_model: None,
        naming_off: true,
        root: "/r".into(),
        at: times::now().instant,
        env: Default::default(),
        shell_env: Default::default(),
        programs: Programs::default(),
    });
    g.update(
        Msg::start_agent(
            "agent".into(),
            Default::default(),
            "/r".into(),
            "/r/log".into(),
        ),
        times::now(),
    );
    let ready = agent::Event::Ready {
        agent: "claude".into(),
        can_load: true,
        can_image: true,
        can_fork: true,
    };
    g.update(Msg::from(ready), times::now());
    let outs = g.update(Msg::image_pasted("/tmp/a.png".into()), times::now());
    assert!(outs.is_empty(), "{outs:?}");
}

/// The group of a run whose naming is off, or on.
fn of_run(naming_off: bool) -> Agent {
    Agent::of(Start {
        name_model: None,
        naming_off,
        root: "/r".into(),
        at: times::now().instant,
        env: Default::default(),
        shell_env: Default::default(),
        programs: Programs::default(),
    })
}

/// The check of agent session 0, whose Claude session `c` has no name: a question is due.
fn check() -> Msg {
    let told = Told {
        asked: true,
        complete: true,
        size: 100,
    };
    Msg::Sessions(sessions::Msg::name_check(
        0,
        "c".into(),
        told,
        None,
        times::now().instant,
    ))
}

/// The float that opened at `opened` has three lines and no title: its question is due.
fn typed(opened: chrono::DateTime<chrono::Local>) -> Msg {
    Msg::Work(work::Msg::Titles(titles::Msg::Typed {
        opened,
        text: "One.\nTwo.\nThree.".into(),
    }))
}

// PROFILE-14, NAMES-10, FLOAT-18, COMP-3 (#314): the group decides that nothing names in a run whose
// naming is off: a due question for a name or a title does not go; with the naming on it goes.
#[test]
fn with_the_naming_off_no_name_and_no_title_is_asked() {
    let opened = times::now().local;
    let mut off = of_run(true);
    assert!(off.update(check(), times::now()).is_empty());
    assert!(off.update(typed(opened), times::now()).is_empty());
    let mut on = of_run(false);
    let asked = on.update(check(), times::now());
    assert!(
        matches!(&asked[..], [Out::Names(agent::NamesOut::Ask { n: 0, .. })]),
        "{asked:?}"
    );
    let asked = on.update(typed(opened), times::now());
    assert!(
        matches!(&asked[..], [Out::Titles(titles::Out::AskFloat(_))]),
        "{asked:?}"
    );
}

// NAMES-21, COMP-3 (#314): while zendo checks the login of the light model, no question for a name
// goes: the group does not know yet where it would go.
#[test]
fn while_the_light_model_is_checked_no_name_is_asked() {
    let mut g = of_run(false);
    let found = AgentNews::found(Some(api()), None);
    g.update(Msg::from(found), times::now());
    assert!(g.light_pending());
    assert!(g.update(check(), times::now()).is_empty());
}
