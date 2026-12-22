use super::{
    Action, Command, Event, SessionConfigOption, SessionId, Setting, Shared, commands, intercept,
    settings,
};
use agent_client_protocol::v1::schema::{SessionConfigOptionCategory, SessionConfigSelectOption};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::unbounded_channel;

fn command(name: &str) -> Command {
    Command {
        name: name.into(),
        description: String::new(),
        hint: None,
    }
}

/// The options of the Codex adapter: `model`, and `reasoning_effort` of the category `thought_level`.
fn codex() -> Vec<Setting> {
    let models = vec![
        SessionConfigSelectOption::new("gpt-5.5", "GPT 5.5"),
        SessionConfigSelectOption::new("gpt-5.4-mini", "GPT 5.4 Mini"),
    ];
    let efforts = vec![
        SessionConfigSelectOption::new("low", "Low"),
        SessionConfigSelectOption::new("high", "High"),
    ];
    settings(&[
        SessionConfigOption::select("model", "Model", "gpt-5.5", models)
            .category(SessionConfigOptionCategory::Model),
        SessionConfigOption::select("reasoning_effort", "Reasoning effort", "low", efforts)
            .category(SessionConfigOptionCategory::ThoughtLevel),
        SessionConfigOption::select(
            "mode",
            "Mode",
            "auto",
            vec![SessionConfigSelectOption::new("auto", "Auto")],
        ),
    ])
}

// AGENTSET-1: the settings of the model and of the effort, by category, and no other.
#[test]
fn the_model_and_the_effort_come_from_the_categories_of_the_options() {
    let s = codex();
    let names: Vec<_> = s
        .iter()
        .map(|s| (s.command, s.id.as_str(), s.current.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("model", "model", "gpt-5.5"),
            ("effort", "reasoning_effort", "low")
        ]
    );
}

// AGENTSET-1: zendo lists `/model` and `/effort` after the commands of the agent.
#[test]
fn zendo_lists_the_commands_that_the_agent_does_not() {
    let list = commands(&[command("review")], &codex());
    let names: Vec<_> = list.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["review", "model", "models", "effort"]);
    assert!(
        list[1]
            .hint
            .as_deref()
            .is_some_and(|h| h.contains("gpt-5.4-mini")),
        "{:?}",
        list[1]
    );
    assert!(
        commands(&[command("review")], &[])
            .iter()
            .all(|c| c.name == "review"),
        "no setting, no command"
    );
}

// AGENTSET-2: a command of the agent wins over the one of zendo.
#[test]
fn a_command_of_the_agent_wins_over_the_one_of_zendo() {
    let agent = [Command {
        name: "model".into(),
        description: "of the agent".into(),
        hint: None,
    }];
    let list = commands(&agent, &codex());
    let models: Vec<_> = list.iter().filter(|c| c.name == "model").collect();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].description, "of the agent");
    assert_eq!(
        intercept("/model x", &agent, &codex()),
        None,
        "the command goes to the agent"
    );
    assert!(
        matches!(
            intercept("/effort high", &agent, &codex()),
            Some(Action::Set { .. })
        ),
        "zendo does /effort"
    );
}

// AGENTSET-1: `/model <value>` sets the option; any other text goes to the agent.
#[test]
fn a_command_with_a_value_sets_the_option() {
    let s = codex();
    let set = Action::Set {
        id: "model".into(),
        value: "gpt-5.4-mini".into(),
        name: "GPT 5.4 Mini".into(),
        what: "model",
    };
    assert_eq!(intercept("/model gpt-5.4-mini", &[], &s), Some(set));
    assert_eq!(intercept("/modelx gpt", &[], &s), None);
    assert_eq!(intercept("what model is it", &[], &s), None);
    assert_eq!(intercept("/review all", &[], &s), None);
}

// AGENTSET-5: a value matches by its ID or by its name, in any case.
#[test]
fn a_value_matches_by_id_or_name_in_any_case() {
    let s = codex();
    for text in [
        "/model GPT-5.4-MINI",
        "/model gpt 5.4 mini",
        "/model  GPT 5.4 Mini ",
    ] {
        assert!(
            matches!(intercept(text, &[], &s), Some(Action::Set { ref value, .. }) if value == "gpt-5.4-mini"),
            "{text}"
        );
    }
    assert!(
        matches!(intercept("/effort HIGH", &[], &s), Some(Action::Set { ref id, ref value, .. }) if id == "reasoning_effort" && value == "high")
    );
}

// AGENTSET-3, AGENTSET-4: no value shows the current one and the values; an unknown value changes
// nothing and shows the values.
#[test]
fn no_value_or_an_unknown_value_shows_the_values() {
    let s = codex();
    let Some(Action::Say(text)) = intercept("/model", &[], &s) else {
        panic!("no value: a text")
    };
    assert!(
        text.contains("GPT 5.5") && text.contains("`gpt-5.4-mini`"),
        "{text}"
    );
    let Some(Action::Say(text)) = intercept("/effort extreme", &[], &s) else {
        panic!("unknown: a text")
    };
    assert!(
        text.contains("extreme") && text.contains("`low`") && text.contains("`high`"),
        "{text}"
    );
}

fn shared() -> (Shared, UnboundedReceiver<Event>) {
    let (events, rx) = unbounded_channel();
    let s = Shared {
        events,
        keys: Mutex::new(HashMap::new()),
        answers: Mutex::new(HashMap::new()),
        replies: Mutex::new(HashMap::new()),
        next: AtomicU64::new(1),
        loading: Mutex::new(None),
        commands: Mutex::new(None),
        settings: Mutex::new(HashMap::new()),
        listed: Mutex::new(Vec::new()),
        read_only: Mutex::new(HashSet::new()),
        forks: Mutex::new(HashSet::new()),
    };
    (s, rx)
}

fn codex_options() -> Vec<SessionConfigOption> {
    let models = vec![SessionConfigSelectOption::new("gpt-5.5", "GPT 5.5")];
    vec![
        SessionConfigOption::select("model", "Model", "gpt-5.5", models)
            .category(SessionConfigOptionCategory::Model),
    ]
}

// AGENTSET-2: before the agent lists its commands, zendo cannot know that the agent has no `/model`,
// so the command goes to the agent and zendo lists none of its own.
#[test]
fn before_the_list_of_the_agent_the_command_goes_to_the_agent() {
    let (s, mut rx) = shared();
    let id = SessionId::new("s1");
    s.options(&id, &codex_options());
    assert_eq!(s.intercept(&id, "/model gpt-5.5"), None);
    assert!(matches!(rx.try_recv(), Ok(Event::Commands { list }) if list.is_empty()));
    s.agent_commands(vec![command("review")]);
    assert!(matches!(
        s.intercept(&id, "/model gpt-5.5"),
        Some(Action::Set { .. })
    ));
    assert!(matches!(rx.try_recv(), Ok(Event::Commands { list }) if list.len() == 3));
}

// AGENTSET-1: a session without options of its own takes the settings that zendo lists; a
// forgotten session leaves no settings behind.
#[test]
fn a_session_without_options_takes_the_listed_settings() {
    let (s, _rx) = shared();
    s.agent_commands(Vec::new());
    s.options(&SessionId::new("with"), &codex_options());
    s.options(&SessionId::new("loaded"), &[]);
    assert!(matches!(
        s.intercept(&SessionId::new("loaded"), "/model gpt-5.5"),
        Some(Action::Set { .. })
    ));
    assert_eq!(
        s.listed.lock().unwrap().len(),
        1,
        "a session without options keeps the list"
    );
    s.forget(&SessionId::new("with"));
    assert!(s.settings.lock().unwrap().is_empty());
}

// AGENTSET-6: `/models` shows the ID and the name of each model, also where the agent lists a
// `/model` of its own, as Claude Code does.
#[test]
fn models_shows_the_ids_and_names_of_the_models() {
    let agent = [command("model")];
    let names: Vec<_> = commands(&agent, &codex())
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["model", "models", "effort"]);
    let Some(Action::Say(text)) = intercept("/models", &agent, &codex()) else {
        panic!("a text")
    };
    assert!(
        text.contains("`gpt-5.5` GPT 5.5") && text.contains("`gpt-5.4-mini` GPT 5.4 Mini"),
        "{text}"
    );
    assert!(
        !text.contains("sets"),
        "the `/model` of the agent may take other values: {text}"
    );
    assert_eq!(
        intercept("/models", &[command("models")], &codex()),
        None,
        "the command of the agent wins"
    );
    let no_model: Vec<_> = codex()
        .into_iter()
        .filter(|s| s.command != "model")
        .collect();
    assert!(
        commands(&[], &no_model).iter().all(|c| c.name != "models"),
        "no model setting, no command"
    );
}
