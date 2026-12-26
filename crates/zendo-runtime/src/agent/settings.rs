//! The settings of the agent session that zendo sets itself where the agent lists no command for
//! them: `/model` and `/effort` (AGENTSET-1, ADR 0030), and `/models`, the IDs and names of the
//! models (AGENTSET-6). The Codex adapter offers them only as session
//! config options; Claude Code lists `/model` of its own, which wins (AGENTSET-2).
use super::{
    Agent, Arc, Command, Event, SessionConfigOption, SessionId, SetSessionConfigOptionRequest,
    Shared,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{SessionConfigKind, SessionConfigOptionCategory};
use std::iter;

/// The commands of zendo for the settings, and the name of each setting in the text of the thread.
const OWN: [(&str, &str); 2] = [("model", "model"), ("effort", "reasoning effort")];

/// The command of zendo that shows the models that the agent offers (AGENTSET-6).
const LIST: &str = "models";

/// A setting of a session: the command of zendo for it, the ID of the config option, its current
/// value, and the values that the agent offers (ID and name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Setting {
    pub command: &'static str,
    pub id: String,
    pub current: String,
    pub values: Vec<(String, String)>,
}

/// What zendo does with a prompt that is a command of zendo for a setting.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Action {
    /// Set the option `id` to `value`; `name` is the name of the value, `what` the command.
    Set {
        id: String,
        value: String,
        name: String,
        what: &'static str,
    },
    /// Show the text in the thread and change nothing.
    Say(String),
}

/// The command of zendo for an option: by its category, else by its ID.
fn command_of(o: &SessionConfigOption) -> Option<&'static str> {
    match (&o.category, o.id.0.as_ref()) {
        (Some(SessionConfigOptionCategory::Model), _) | (None, "model") => Some("model"),
        (Some(SessionConfigOptionCategory::ThoughtLevel), _)
        | (None, "effort" | "reasoning_effort") => Some("effort"),
        _ => None,
    }
}

/// The settings of the model and of the effort among the options of a session, the first of each.
pub(super) fn settings(options: &[SessionConfigOption]) -> Vec<Setting> {
    let all = options.iter().filter_map(|o| {
        let command = command_of(o)?;
        let SessionConfigKind::Select(s) = &o.kind else {
            return None;
        };
        let values = super::model::values_of(s)
            .into_iter()
            .map(|v| (v.value.0.to_string(), v.name.clone()))
            .collect();
        Some(Setting {
            command,
            id: o.id.0.to_string(),
            current: s.current_value.0.to_string(),
            values,
        })
    });
    OWN.iter()
        .filter_map(|(c, _)| all.clone().find(|s| s.command == *c))
        .collect()
}

/// The commands of the agent, then a command of zendo for each setting, and `/models` for the
/// model, where the agent lists no command of that name (AGENTSET-1, AGENTSET-2, AGENTSET-6).
pub(super) fn commands(agent: &[Command], settings: &[Setting]) -> Vec<Command> {
    let own = settings.iter().flat_map(|s| {
        let set = Command {
            name: s.command.into(),
            description: format!("set the {} of the session", label(s.command)),
            hint: Some(
                s.values
                    .iter()
                    .map(|(v, _)| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" | "),
            ),
        };
        let list = (s.command == "model").then(|| Command {
            name: LIST.into(),
            description: "the IDs and names of the models of the agent".into(),
            hint: None,
        });
        iter::once(set).chain(list)
    });
    let own: Vec<_> = own
        .filter(|c| !agent.iter().any(|a| a.name == c.name))
        .collect();
    agent.iter().cloned().chain(own).collect()
}

/// The action of zendo for the prompt `text`, or `None` when it goes to the agent.
pub(super) fn intercept(text: &str, agent: &[Command], settings: &[Setting]) -> Option<Action> {
    let rest = text.trim().strip_prefix('/')?;
    let (name, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    if agent.iter().any(|c| c.name == name) {
        return None;
    }
    if name == LIST {
        return settings
            .iter()
            .find(|s| s.command == "model")
            .map(|s| Action::Say(list(s)));
    }
    let s = settings.iter().find(|s| s.command == name)?;
    let arg = arg.trim();
    if arg.is_empty() {
        return Some(Action::Say(show(s, "")));
    }
    let Some((value, name)) = s
        .values
        .iter()
        .find(|(v, n)| v.eq_ignore_ascii_case(arg) || n.eq_ignore_ascii_case(arg))
    else {
        return Some(Action::Say(show(
            s,
            &format!("The agent offers no {} `{arg}`. ", label(s.command)),
        )));
    };
    Some(Action::Set {
        id: s.id.clone(),
        value: value.clone(),
        name: name.clone(),
        what: s.command,
    })
}

/// The name of the setting of a command in the text of the thread.
pub(super) fn label(command: &str) -> &'static str {
    OWN.iter()
        .find(|(c, _)| *c == command)
        .map_or("setting", |(_, l)| l)
}

/// The current value of the setting and the values that the agent offers, with no word on how to
/// set them: the `/model` of the agent may take other values (AGENTSET-6).
fn list(s: &Setting) -> String {
    format!(
        "The {} is {}. The agent offers:\n{}",
        label(s.command),
        current_name(s),
        values(s)
    )
}

fn current_name(s: &Setting) -> &str {
    s.values
        .iter()
        .find(|(v, _)| *v == s.current)
        .map_or(s.current.as_str(), |(_, n)| n.as_str())
}

fn values(s: &Setting) -> String {
    s.values
        .iter()
        .map(|(v, n)| format!("\n- `{v}` {n}"))
        .collect()
}

/// `before`, the current value of the setting, and the values that the agent offers (AGENTSET-3).
pub(super) fn show(s: &Setting, before: &str) -> String {
    format!(
        "{before}The {} is {}. `/{} <value>` sets one of:\n{}",
        label(s.command),
        current_name(s),
        s.command,
        values(s)
    )
}

impl Shared {
    /// The commands that the agent listed, and zendo's commands for the settings beside them.
    pub(super) fn agent_commands(&self, list: Vec<Command>) {
        *self.commands.lock().unwrap() = Some(list);
        self.emit_commands();
    }

    /// The options of session `id`, from the agent; they also make the list of commands. Options
    /// without a setting of the model or of the effort change nothing: such a session takes the
    /// listed settings.
    pub(super) fn options(&self, id: &SessionId, options: &[SessionConfigOption]) {
        let s = settings(options);
        if s.is_empty() {
            return self.emit_commands();
        }
        self.settings
            .lock()
            .unwrap()
            .insert(id.0.to_string(), s.clone());
        *self.listed.lock().unwrap() = s;
        self.emit_commands();
    }

    /// Forget the settings of a session that zendo closed.
    pub(super) fn forget(&self, id: &SessionId) {
        self.settings.lock().unwrap().remove(id.0.as_ref());
    }

    /// The commands of the agent and of zendo. Before the agent lists its commands, zendo cannot
    /// know which ones it lacks, so it lists none of its own (AGENTSET-2).
    fn emit_commands(&self) {
        let list = match &*self.commands.lock().unwrap() {
            Some(agent) => commands(agent, &self.listed.lock().unwrap()),
            None => Vec::new(),
        };
        self.emit(Event::Commands { list });
    }

    /// The settings of session `id`; a session without options of its own takes the listed ones.
    fn settings_of(&self, id: &SessionId) -> Vec<Setting> {
        let own = self.settings.lock().unwrap().get(id.0.as_ref()).cloned();
        own.unwrap_or_else(|| self.listed.lock().unwrap().clone())
    }

    /// The action of zendo for the prompt `text` in session `id`, if it is a command of zendo. Before
    /// the agent lists its commands, each command goes to the agent (AGENTSET-2).
    pub(super) fn intercept(&self, id: &SessionId, text: &str) -> Option<Action> {
        let agent = self.commands.lock().unwrap().clone()?;
        intercept(text, &agent, &self.settings_of(id))
    }
}

/// Do the action of zendo as a turn of the agent: set the option, show the result as the text of
/// the agent, and end the turn (AGENTSET-1, AGENTSET-4).
pub(super) fn run(
    cx: &ConnectionTo<Agent>,
    shared: &Arc<Shared>,
    key: String,
    id: SessionId,
    action: Action,
) -> Result<(), agent_client_protocol::Error> {
    let (cx2, s) = (cx.clone(), shared.clone());
    cx.spawn(async move {
        let text = match action {
            Action::Say(text) => text,
            Action::Set {
                id: config,
                value,
                name,
                what,
            } => match cx2
                .send_request(SetSessionConfigOptionRequest::new(
                    id.clone(),
                    config.clone(),
                    value.as_str(),
                ))
                .block_task()
                .await
            {
                Ok(r) => {
                    s.options(&id, &r.config_options);
                    // The value that the agent set, which can differ from the one asked for.
                    let now = settings(&r.config_options)
                        .into_iter()
                        .find(|x| x.id == config);
                    let name = now
                        .and_then(|x| x.values.into_iter().find(|(v, _)| *v == x.current))
                        .map_or(name, |(_, n)| n);
                    format!("The {} is now {name}.", label(what))
                }
                Err(e) => {
                    let before =
                        format!("The agent did not set the {} `{value}`: {e}. ", label(what));
                    s.settings_of(&id)
                        .iter()
                        .find(|x| x.id == config)
                        .map_or(before.clone(), |x| show(x, &before))
                }
            },
        };
        s.emit(Event::Text {
            key: key.clone(),
            text,
        });
        s.emit(Event::TurnEnd {
            key,
            stop: "endturn".into(),
        });
        Ok(())
    })
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
