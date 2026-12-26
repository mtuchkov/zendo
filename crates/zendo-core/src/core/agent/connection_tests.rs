//! The connection alone (COMP-4): its model and a message, then its outs and what it shows.
use super::{Connection, Msg, News, Out};
use crate::core::shared::LogFailure;
use crate::core::shared::agent::api::{Api, Asked, Light};
use crate::core::shared::agent::{self, Launch};
use crate::core::shared::profile::Kind;
use std::path::PathBuf;
use zendo_test_support::testing;

fn start() -> Launch {
    Launch {
        command: "agent".into(),
        env: Default::default(),
        root: PathBuf::from("/r"),
        log: PathBuf::from("/r/.zendo/agent.log"),
    }
}

fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    }
}

// ZENDO-2, ADR 0008: the start goes up as a command of the link in its order, the agent starts,
// and a command for the agent goes only once it runs.
#[test]
fn the_start_and_the_commands_for_the_agent_go_up_in_their_order() {
    let (mut c, now) = (Connection::default(), testing::clock().0);
    let forget = || Msg::send(agent::Cmd::Forget { key: "k".into() });
    assert!(c.update(forget(), now).is_empty(), "no agent runs");
    let started = c.update(Msg::start(start()), now);
    assert!(
        matches!(&started[..], [Out::Launch(l)] if *l == start()),
        "{started:?}"
    );
    assert!(c.view().starting && c.running() && !c.ready());
    let sent = c.update(forget(), now);
    assert!(
        matches!(&sent[..], [Out::Send(agent::Cmd::Forget { .. })]),
        "{sent:?}"
    );
    let ready = c.update(Msg::ready("Claude".into(), true, false), now);
    assert!(
        matches!(&ready[..], [Out::Forks(false), Out::Up(true)]),
        "{ready:?}"
    );
    assert_eq!(c.view().name.as_deref(), Some("Claude"));
    assert!(c.takes_images() && c.cannot_fork());
    c.update(Msg::down("gone".into()), now);
    assert_eq!(c.view().down.as_deref(), Some("gone"));
}

// NAMES-15, NAMES-16, NAMES-21: the search for the light models goes with the commands of the
// root; with no light model a question comes back unasked; once the login is checked it goes to
// the light model, and its answer comes up as plain data.
#[test]
fn the_questions_go_to_the_light_model_or_come_back_unasked() {
    let (mut c, now) = (Connection::default(), testing::clock().0);
    let found = c.update(Msg::find_api(Kind::Claude, None, Default::default()), now);
    assert!(
        matches!(&found[..], [Out::Find(Light::Find(_))]),
        "{found:?}"
    );
    let name = || Asked::Name {
        n: 1,
        id: "s".into(),
    };
    let unasked = c.update(Msg::ask_light(name(), "name it".into(), None), now);
    assert!(
        matches!(&unasked[..], [Out::Unasked { question, prompt }] if *question == name() && prompt == "name it"),
        "{unasked:?}"
    );
    let found = c.update(Msg::News(News::light_found(Some(api()), None)), now);
    let light = |outs: &[Out]| {
        outs.iter().find_map(|o| match o {
            Out::Light { api, checking } => Some((api.is_some(), *checking)),
            _ => None,
        })
    };
    assert_eq!(light(&found), Some((false, true)), "the login is checked");
    let checked = c.update(Msg::News(News::light_checked(Some(api()))), now);
    assert_eq!(
        light(&checked),
        Some((true, false)),
        "a light model answers"
    );
    let asked = c.update(Msg::ask_light(name(), "name it".into(), None), now);
    assert!(
        matches!(&asked[..], [Out::Ask(Light::Ask { .. })]),
        "{asked:?}"
    );
    assert!(c.asks());
    let answered = c.update(Msg::News(News::light_answer(name(), Ok("Tea".into()))), now);
    assert!(
        matches!(&answered[..], [Out::Named { n: 1, answer, .. }] if answer == "Tea"),
        "{answered:?}"
    );
}

// TRUST-10, COMMAND-8, FAIL-1: the lines of the start go with the commands of the root, and the
// log tells its failure once, as words for the status bar.
#[test]
fn the_log_takes_the_lines_and_tells_its_failure_once() {
    let (mut c, now) = (Connection::default(), testing::clock().0);
    let lines = vec!["trust".to_string()];
    let logged = c.update(Msg::log_lines(lines.clone()), now);
    assert!(
        matches!(&logged[..], [Out::Log(l)] if *l == lines),
        "{logged:?}"
    );
    let failure = || LogFailure {
        file: PathBuf::from("/r/.zendo/agent.log"),
        error: "disk full".into(),
    };
    let told = c.update(Msg::log_failed(failure()), now);
    assert!(matches!(&told[..], [Out::Tell(_)]), "{told:?}");
    assert!(c.view().log_failed);
    assert!(c.update(Msg::log_failed(failure()), now).is_empty());
}
