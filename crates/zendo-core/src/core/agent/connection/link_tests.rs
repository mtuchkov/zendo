//! The link without an app and without an agent process (ADR 0008, COMP-4).
use super::{AgentLink, Api, Cmd, Find, Msg, Need, News, Out, Question, View};
use crate::core::shared::agent;
use crate::core::shared::agent::Attachment;
use crate::core::shared::agent::api::Light;
use crate::core::shared::profile::Kind;
use std::path::PathBuf;
use std::time::Duration;
use zendo_test_support::testing;

/// The commands for the runtime among the outs of the link.
fn asks(outs: Vec<Out>) -> Vec<Cmd> {
    outs.into_iter()
        .filter_map(|o| if let Out::Cmd(c) = o { Some(c) } else { None })
        .collect()
}

/// A light model of the machine.
fn api(model: &str) -> Api {
    Api {
        path: "claude".into(),
        model: model.into(),
        effort: None,
        env: Default::default(),
    }
}

/// The start of an agent process.
fn start() -> Msg {
    Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/repo".into(),
        log: "/repo/.zendo/agent.log".into(),
    }
}

/// A link whose light model of the names is `haiku`, checked (NAMES-21).
fn with_api() -> AgentLink {
    let mut l = AgentLink::default();
    let found = News::ApiFound {
        names: Some(api("haiku")),
        hints: None,
    };
    l.update(Msg::News(found), testing::now());
    l.update(
        Msg::News(News::ApiChecked(Some(api("haiku")))),
        testing::now(),
    );
    l
}

// ADR 0008, COMMAND-1, ZENDO-2, MSG-3: before the agent starts, a command for it goes nowhere; the
// start and each later command are commands for the runtime, in their order. The link keeps the
// time of the start from `update`, while the agent has not told its name.
#[test]
fn a_link_without_an_agent_sends_nothing() {
    let (mut l, asked) = (AgentLink::default(), testing::now());
    let cancel = || Msg::Send(agent::Cmd::Cancel { key: "k".into() });
    assert!(!l.running() && !l.ready());
    assert!(asks(l.update(cancel(), asked)).is_empty());
    let mut sent = asks(l.update(start(), asked));
    assert_eq!(l.waits_since(), Some(asked));
    assert!(l.starting());
    sent.extend(asks(l.update(cancel(), asked)));
    assert!(l.running());
    assert!(matches!(
        sent[..],
        [
            Cmd::StartAgent { .. },
            Cmd::Agent(agent::Cmd::Cancel { .. })
        ]
    ));
    l.update(Msg::Down("the agent ended".into()), asked);
    let after = asks(l.update(cancel(), asked));
    assert!(!l.running() && after.is_empty() && l.waits_since().is_none());
}

// ADR 0008, COMP-4, CLAUDE-1, CLAUDE-37, ASIDE-6, ZENDO-2: the agent is ready from the time it
// tells its name and whether it takes images; when it goes down, the reason stays.
#[test]
fn the_agent_is_ready_with_its_name_and_leaves_a_reason_when_it_goes() {
    let (mut l, now) = (AgentLink::default(), testing::now());
    l.update(start(), now);
    let ready = Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
        instructions: true,
    };
    let told = l.update(ready, now);
    assert!(
        matches!(&told[..], [Out::Forks(true), Out::Up(true)]),
        "{told:?}"
    );
    assert!(l.ready() && l.takes_images());
    let up = View {
        name: Some("claude".into()),
        down: None,
        starting: false,
        waits_since: None,
    };
    assert_eq!(l.view(), up);
    assert_eq!(l.name().as_deref(), Some("claude"));
    assert!(l.down().is_none() && !l.starting() && l.waits_since().is_none());
    l.update(Msg::Down("the agent ended".into()), now);
    assert_eq!(l.down().as_deref(), Some("the agent ended"));
    assert!(!l.running());
}

// ADR 0008, COMP-3, WORK-9: the link tells its parent when the agent comes up, running with its
// name told, and when it goes down; a message that changes neither tells nothing.
#[test]
fn the_link_tells_when_the_agent_comes_up_and_goes_down() {
    let (mut l, now) = (AgentLink::default(), testing::now());
    let ups = |outs: Vec<Out>| -> Vec<bool> {
        outs.into_iter()
            .filter_map(|o| if let Out::Up(up) = o { Some(up) } else { None })
            .collect()
    };
    let ready = || Msg::Ready {
        name: "claude".into(),
        images: false,
        fork: false,
        instructions: true,
    };
    assert!(ups(l.update(ready(), now)).is_empty(), "not running");
    assert_eq!(ups(l.update(start(), now)), [true]);
    assert!(ups(l.update(ready(), now)).is_empty(), "up already");
    assert_eq!(ups(l.update(Msg::Down("ended".into()), now)), [false]);
    assert!(ups(l.update(Msg::Down("ended".into()), now)).is_empty());
    assert_eq!(ups(l.update(start(), now)), [true], "its name stays");
}

// COMP-4, NAMES-15, REKEY-6, ENV-1: the search for the light models at the start names the name
// model of the link, beside the model of the key hints and the variables of the agents.
#[test]
fn the_search_for_the_light_models_names_the_name_model() {
    let mut l = AgentLink::with_name_model(Some("light".into()), false);
    let env = [("A".to_string(), "1".to_string())].into();
    let find = Msg::FindApi {
        kind: Kind::Claude,
        hints: Some("hint".into()),
        env,
    };
    let out = l.update(find, testing::now());
    assert!(
        matches!(&out[..], [Out::Find(Find { names: Some(n), hints: Some(h), env, .. })] if n == "light" && h == "hint" && env.len() == 1),
        "{out:?}"
    );
}

// COMP-4, NAMES-15, NAMES-16, NAMES-19, NAMES-21, REKEY-6: the light model of the names counts
// after the runtime checked its login, and the one of the key hints goes up; before, a question
// goes back unasked. A question to the light model is open until its answer comes, and the answer
// for a name goes up.
#[test]
fn the_api_counts_after_its_check_and_keeps_the_open_questions() {
    let (mut l, now) = (AgentLink::default(), testing::now());
    let name = || Question::Name {
        n: 1,
        id: "s".into(),
    };
    let ask = |prompt: &str| Msg::AskApi {
        question: name(),
        prompt: prompt.into(),
        image: None,
    };
    let none = l.update(ask("no api yet"), now);
    assert!(
        matches!(&none[..], [Out::Unasked { question, prompt }] if *question == name() && prompt == "no api yet"),
        "the question goes back unasked: {none:?}"
    );
    assert!(!l.asks());
    let found = News::ApiFound {
        names: Some(api("haiku")),
        hints: Some(api("hint")),
    };
    let found = l.update(Msg::News(found), now);
    assert!(l.api_pending() && l.api().is_none());
    assert!(
        matches!(&found[..], [Out::Cmd(Cmd::Light(Light::Check(_))), Out::Hints(Some(h)), Out::Light { api: None, checking: true }] if h.model == "hint"),
        "{found:?}"
    );
    l.update(Msg::News(News::ApiChecked(Some(api("haiku")))), now);
    assert!(l.api().is_some() && !l.api_pending());
    let asked = asks(l.update(ask("which name"), now));
    assert_eq!(l.open, [name()]);
    assert!(matches!(&asked[..], [Cmd::Light(Light::Ask { question, .. })] if *question == name()));
    let answer = News::Answer {
        question: name(),
        result: Ok("otter".into()),
    };
    let named = l.update(Msg::News(answer), now);
    assert!(
        matches!(&named[..], [Out::Named { n: 1, id, answer }] if id == "s" && answer == "otter"),
        "{named:?}"
    );
    assert!(!l.asks());
}

// NAMES-19, NAMES-10, FLOAT-19: an error of the API shows once; the answer for a name or a title
// still goes up, empty.
#[test]
fn an_error_of_the_api_shows_once_and_the_answer_goes_up_empty() {
    let (mut l, now) = (with_api(), testing::now());
    let opened = testing::clock().1;
    let failed = |l: &mut AgentLink, question| {
        let answer = News::Answer {
            question,
            result: Err("down".into()),
        };
        l.update(Msg::News(answer), now)
    };
    let title = Question::Title { opened, old: None };
    let first = failed(&mut l, title.clone());
    assert!(
        matches!(&first[..], [Out::Flash(text), Out::Titled { opened: o, old: None, answer }] if text == "names through the API: down" && *o == opened && answer.is_empty()),
        "{first:?}"
    );
    let again = failed(&mut l, title);
    assert!(
        matches!(&again[..], [Out::Titled { .. }]),
        "once: {again:?}"
    );
}

// PROFILE-14, REKEY-6: with the naming off, the light model of the names is no light model, and
// the link checks no login; the one of the key hints still goes up.
#[test]
fn with_the_naming_off_no_light_model_names() {
    let mut l = AgentLink::with_name_model(None, true);
    let found = News::ApiFound {
        names: Some(api("haiku")),
        hints: Some(api("hint")),
    };
    let out = l.update(Msg::News(found), testing::now());
    assert!(
        matches!(
            &out[..],
            [
                Out::Hints(Some(_)),
                Out::Light {
                    api: None,
                    checking: false
                }
            ]
        ),
        "{out:?}"
    );
    assert!(!l.api_pending() && l.api().is_none());
}

// CLAUDE-37, NAMES-15: the question for the name of a pasted image goes to the light model with
// the image, and its answer goes up.
#[test]
fn the_light_model_answers_for_a_pasted_image() {
    let (mut l, now, path) = (with_api(), testing::now(), PathBuf::from("/tmp/a.png"));
    let ask = Msg::AskApi {
        question: Question::Image(path.clone()),
        prompt: "name it".into(),
        image: Some(path.clone()),
    };
    let asked = asks(l.update(ask, now));
    assert!(
        matches!(&asked[..], [Cmd::Light(Light::Ask { question: Question::Image(p), image: Some(i), .. })] if *p == path && *i == path),
        "{asked:?}"
    );
    let answer = News::Answer {
        question: Question::Image(path.clone()),
        result: Ok("red car".into()),
    };
    let told = l.update(Msg::News(answer), now);
    assert!(
        matches!(&told[..], [Out::ImageAnswer { path: p, answer }] if *p == path && answer == "red car"),
        "{told:?}"
    );
}

// NAMES-12, NAMES-16, CLAUDE-39, ADR 0008: a question in a throwaway session goes only while the
// agent runs: the name model first, when the link has one, then the prompt with what goes with it.
#[test]
fn a_throwaway_question_sets_the_name_model_first() {
    let (mut l, now) = (
        AgentLink::with_name_model(Some("light".into()), false),
        testing::now(),
    );
    let ask = || Msg::Throwaway {
        key: "(image) a".into(),
        text: "name it".into(),
        attach: vec![Attachment::Image("/a.png".into())],
    };
    assert!(asks(l.update(ask(), now)).is_empty(), "no agent runs");
    l.update(start(), now);
    let sent = asks(l.update(ask(), now));
    assert!(
        matches!(
            &sent[..],
            [
                Cmd::Agent(agent::Cmd::Model { key, model }),
                Cmd::Agent(agent::Cmd::Prompt { key: k, text, attach, known: None, reads, instructions: None }),
            ] if key == "(image) a" && model == "light" && k == key && text == "name it"
                && *attach == [Attachment::Image("/a.png".into())] && reads.is_empty()
        ),
        "{sent:?}"
    );
    l.update(Msg::NameModel(None), now);
    let sent = asks(l.update(ask(), now));
    assert!(
        matches!(&sent[..], [Cmd::Agent(agent::Cmd::Prompt { .. })]),
        "the default model: {sent:?}"
    );
}

// ZENDO-2, ADR 0008: the start of an agent that runs does nothing: the link keeps the time of the
// first start, and sends no second process.
#[test]
fn a_start_while_the_agent_runs_does_nothing() {
    let (mut l, first) = (AgentLink::default(), testing::now());
    assert_eq!(asks(l.update(start(), first)).len(), 1);
    let again = asks(l.update(start(), first + Duration::from_secs(5)));
    assert!(again.is_empty(), "{again:?}");
    assert_eq!(l.waits_since(), Some(first));
}

// FLOAT-18, FLOAT-19, NAMES-16: a job that needs the agent starts it where no light model answers;
// a title does not start it while the login is checked, or after the agent went down.
#[test]
fn the_link_starts_the_agent_for_a_job_that_needs_it() {
    let now = testing::now();
    let start_for = |when| Msg::StartFor {
        when,
        command: "agent".into(),
        env: Default::default(),
        root: "/repo".into(),
        log: "/repo/log".into(),
    };
    let mut l = AgentLink::default();
    assert_eq!(asks(l.update(start_for(Need::Titles), now)).len(), 1);
    assert!(
        asks(l.update(start_for(Need::NoApi), now)).is_empty(),
        "runs already"
    );
    l.update(Msg::Down("gone".into()), now);
    assert!(
        asks(l.update(start_for(Need::Titles), now)).is_empty(),
        "down"
    );
    assert_eq!(asks(l.update(start_for(Need::NoApi), now)).len(), 1);
    let mut checked = with_api();
    assert!(
        asks(checked.update(start_for(Need::NoApi), now)).is_empty(),
        "api answers"
    );
    let mut pending = AgentLink::default();
    pending.update(
        Msg::News(News::ApiFound {
            names: Some(api("haiku")),
            hints: None,
        }),
        now,
    );
    assert!(
        asks(pending.update(start_for(Need::Titles), now)).is_empty(),
        "checking"
    );
    assert_eq!(asks(pending.update(start_for(Need::NoApi), now)).len(), 1);
}

// NAMES-15, NAMES-21, WRITE-20, COMP-3 (#314): the link tells its parent each change of the light
// model of the names: zendo checks its login, then the model that the check gave, or none.
#[test]
fn the_link_tells_each_change_of_the_light_model() {
    let (mut l, now) = (AgentLink::default(), testing::now());
    let lights = |outs: Vec<Out>| -> Vec<(Option<Api>, bool)> {
        outs.into_iter()
            .filter_map(|o| match o {
                Out::Light { api, checking } => Some((api, checking)),
                _ => None,
            })
            .collect()
    };
    let found = News::ApiFound {
        names: Some(api("haiku")),
        hints: None,
    };
    assert_eq!(lights(l.update(Msg::News(found), now)), [(None, true)]);
    let checked = l.update(Msg::News(News::ApiChecked(Some(api("haiku")))), now);
    assert_eq!(lights(checked), [(Some(api("haiku")), false)]);
    let failed = l.update(Msg::News(News::ApiChecked(None)), now);
    assert_eq!(lights(failed), [(None, false)]);
    let none = News::ApiFound {
        names: None,
        hints: None,
    };
    assert_eq!(lights(l.update(Msg::News(none), now)), [(None, false)]);
}

// CLAUDE-37, CLAUDE-39, COMP-3: with no light model, the link gives the question for the name of a
// pasted image back, to be asked in a throwaway session, only while the agent runs and takes
// images; else the image gets no name and nothing comes back. A name always comes back.
#[test]
fn an_image_comes_back_unasked_only_where_the_agent_takes_images() {
    let now = testing::now();
    let image = || Msg::AskApi {
        question: Question::Image("/a.png".into()),
        prompt: "p".into(),
        image: Some("/a.png".into()),
    };
    let unasked = |outs: Vec<Out>| {
        outs.iter().any(|o| {
            matches!(
                o,
                Out::Unasked {
                    question: Question::Image(_),
                    ..
                }
            )
        })
    };
    let ready = |images| Msg::Ready {
        name: "claude".into(),
        images,
        fork: true,
        instructions: true,
    };
    let mut l = AgentLink::default();
    assert!(!unasked(l.update(image(), now)), "no agent runs");
    l.update(start(), now);
    l.update(ready(false), now);
    assert!(
        !unasked(l.update(image(), now)),
        "the agent takes no images"
    );
    l.update(ready(true), now);
    assert!(unasked(l.update(image(), now)), "the agent takes images");
    l.update(Msg::Down("ended".into()), now);
    assert!(!unasked(l.update(image(), now)), "the agent went down");
    let name = Msg::AskApi {
        question: Question::Name {
            n: 0,
            id: "c".into(),
        },
        prompt: "p".into(),
        image: None,
    };
    let name = l.update(name, now);
    assert!(matches!(&name[..], [Out::Unasked { .. }]), "{name:?}");
}

// ASIDE-6, COMP-3: when the agent is ready, the link tells whether it copies a session, so the
// group passes it on to the side chats with no query of the link.
#[test]
fn the_link_tells_whether_the_agent_copies_a_session() {
    let (mut l, now) = (AgentLink::default(), testing::now());
    l.update(start(), now);
    let mut forks = |fork| {
        let ready = Msg::Ready {
            name: "claude".into(),
            images: false,
            fork,
            instructions: true,
        };
        let outs = l.update(ready, now).into_iter();
        outs.filter_map(|o| if let Out::Forks(f) = o { Some(f) } else { None })
            .collect::<Vec<_>>()
    };
    assert_eq!(forks(false), [false]);
    assert_eq!(forks(true), [true]);
}
