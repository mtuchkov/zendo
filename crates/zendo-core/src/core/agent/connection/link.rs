//! What the model knows of the agent, as a child of the agent group (COMP-1, COMP-4, COMP-8):
//! whether it runs, its name and what it can do, and the questions for the names of sessions,
//! images and titles, through the agent or its light model (ADR 0008, ADR 0010). The runtime has
//! the process of the agent and the light model: the link asks them with its commands, which go
//! up in its `Out`, and hears back in its `News` (ADR 0028, COMP-6). The link does not see the
//! app.
mod cmd;
mod need;
mod reads;
mod steering;
pub use cmd::{Cmd, Find, News, Question};
#[cfg(test)]
pub use reads::View;

use crate::core::shared::agent;
use crate::core::shared::agent::Attachment;
use crate::core::shared::agent::Launch;
use crate::core::shared::agent::api::{Api, Light};
use crate::core::shared::profile::Kind;
use crate::core::shared::profile::kind_of;
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::mem;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Default)]
pub struct AgentLink {
    /// The model asked the runtime to start the agent, and no message said that it went down.
    running: bool,
    /// When the model asked for the agent process.
    asked_at: Option<Instant>,
    /// The name of the agent, from the time it is ready.
    name: Option<String>,
    /// Why the agent went down.
    down: Option<String>,
    /// The agent takes images in a prompt (from its ACP capabilities).
    images: bool,
    /// The model that names the agent sessions; none: the default model of the agent (NAMES-12).
    name_model: Option<String>,
    /// The light model that names sessions and images, or the check of the `claude` login (NAMES-15,
    /// NAMES-21).
    api: ApiState,
    /// The questions to the API without an answer yet.
    open: Vec<Question>,
    /// An error of the API has shown in the flash line (NAMES-19).
    api_failed: bool,
    /// Nothing names a session, a note or an image: a strict setting that they need has an error
    /// (PROFILE-14).
    naming_off: bool,
    /// The profile kind of the agent command, from its start (INTER-1).
    kind: Option<Kind>,
}

/// The light model: known, or the runtime checks the `claude` login.
enum ApiState {
    Ready(Option<Api>),
    Pending,
}

impl Default for ApiState {
    fn default() -> Self {
        Self::Ready(None)
    }
}

/// A message of the link.
#[derive(Debug)]
pub enum Msg {
    /// Send a command to the agent, when it runs.
    Send(agent::Cmd),
    /// Ask the runtime for a new agent process, with its log in the file `log`, at the time of
    /// the message. What made the last one go down is past.
    Start {
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    },
    /// The agent process is gone, for the reason `why`.
    Down(String),
    /// The agent is ready: its name, and whether it takes images in a prompt.
    Ready {
        name: String,
        images: bool,
        fork: bool,
    },
    /// What the agent announced about the messages during a turn (INTER-1, CLAUDE-78).
    Steering { zendo: Option<u32>, steers: bool },
    /// The model that names the agent sessions; none: the default model of the agent (NAMES-12).
    NameModel(Option<String>),
    /// Find the light models on the machine, at the start: the one that names, with the name model
    /// of the link, and the one of the key hints `hints`, for the agent `kind`, with the variables
    /// of the agents `env` (NAMES-15, REKEY-6, ENV-1).
    FindApi {
        kind: Kind,
        hints: Option<String>,
        env: BTreeMap<String, String>,
    },
    /// Ask the agent `text` with `attach` in the throwaway session `key`, while it runs: with the
    /// name model of the link, when it has one (NAMES-12, NAMES-16, CLAUDE-39).
    Throwaway {
        key: String,
        text: String,
        attach: Vec<Attachment>,
    },
    /// Ask the light model, when one answers, with `prompt` and the image at `image`; else the
    /// question goes back to the parent (`Out::Unasked`), which asks in a throwaway session
    /// (NAMES-15, NAMES-16).
    AskApi {
        question: Question,
        prompt: String,
        image: Option<PathBuf>,
    },
    /// Start the agent for a job that needs it, only when `when` holds (FLOAT-18, FLOAT-19,
    /// NAMES-16).
    StartFor {
        when: Need,
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    },
    /// What the runtime tells the link: the light models, the check of the login, an answer
    /// (COMP-6).
    News(News),
}

/// When a job needs the agent to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// No light model answers, or a model is pending: a model that zendo has not checked yet
    /// counts as none here, and not for `Titles`.
    NoApi,
    /// No light model answers and none is being checked, and the agent is not down.
    Titles,
}

/// What the link tells its parent.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar: an error of the API shows once (NAMES-19).
    Flash(String),
    /// A command for the runtime: to the agent process or the light model, in their order.
    Cmd(Cmd),
    /// The search for the light models at the start, which goes with the commands of the root.
    Find(Find),
    /// The light model of the key hints that the runtime found (REKEY-6).
    Hints(Option<Api>),
    /// The light model of the names changed: the model once zendo checked it, else whether zendo
    /// checks its login (NAMES-15, NAMES-21). The backups ask it to explain lost changes
    /// (WRITE-20).
    Light { api: Option<Api>, checking: bool },
    /// The answer for the name of agent session `n`, whose Claude session is `id`; empty after an
    /// error (NAMES-10).
    Named {
        n: usize,
        id: String,
        answer: String,
    },
    /// The answer for the title of the float that opened at `opened`, whose title of the agent was
    /// `old`; empty after an error (FLOAT-19).
    Titled {
        opened: DateTime<Local>,
        old: Option<String>,
        answer: String,
    },
    /// The answer for the name of the pasted image at `path`; empty after an error (CLAUDE-37).
    ImageAnswer { path: PathBuf, answer: String },
    /// The agent came up, running with its name told, or went down (ADR 0008).
    Up(bool),
    /// The agent is ready, and copies a session, or not (ASIDE-6).
    Forks(bool),
    /// What the agent can do with a message during a turn (INTER-1).
    Steering(agent::Steering),
    /// No light model answers: the link did not ask `question`, whose words were `prompt`
    /// (NAMES-15, NAMES-16). An image comes back only while the agent runs and takes images
    /// (CLAUDE-39).
    Unasked { question: Question, prompt: String },
}

impl AgentLink {
    /// What the agent can do with a message during a turn, from its profile and what it
    /// announced (INTER-1, CLAUDE-78).
    fn steering(&self, zendo: Option<u32>, steers: bool) -> Out {
        let kind = self.kind.unwrap_or(Kind::Other);
        Out::Steering(steering::steering_of(
            kind,
            self.name.as_deref(),
            zendo,
            steers,
        ))
    }

    /// A link that names sessions with `name_model`; with `naming_off` nothing names (PROFILE-14).
    pub fn with_name_model(name_model: Option<String>, naming_off: bool) -> Self {
        Self {
            name_model,
            naming_off,
            ..Self::default()
        }
    }

    /// The message changes the link; `now`: the time of the message (MSG-3). When the agent comes
    /// up or goes down, the link tells it last.
    pub fn update(&mut self, msg: Msg, now: Instant) -> Vec<Out> {
        let was = self.up();
        let mut outs = self.apply(msg, now);
        if self.up() != was {
            outs.push(Out::Up(self.up()));
        }
        outs
    }

    /// The agent runs, as far as the model knows, and told its name.
    fn up(&self) -> bool {
        self.running && self.name.is_some()
    }

    fn apply(&mut self, msg: Msg, now: Instant) -> Vec<Out> {
        match msg {
            Msg::Send(cmd) => self.send(cmd).into_iter().collect(),
            Msg::Start {
                command,
                env,
                root,
                log,
            } => {
                // The agent runs already: one process serves all (ZENDO-2).
                if self.running {
                    return vec![];
                }
                (self.running, self.down, self.asked_at) = (true, None, Some(now));
                self.kind = Some(kind_of(&command));
                vec![Out::Cmd(Cmd::StartAgent(Launch {
                    command,
                    env,
                    root,
                    log,
                }))]
            }
            Msg::Down(why) => {
                (self.running, self.down) = (false, Some(why));
                vec![]
            }
            // Whether the agent copies a session goes up: the group keeps it (ASIDE-6).
            Msg::Ready { name, images, fork } => {
                (self.name, self.images) = (Some(name), images);
                vec![Out::Forks(fork)]
            }
            Msg::Steering { zendo, steers } => vec![self.steering(zendo, steers)],
            Msg::NameModel(model) => {
                self.name_model = model;
                vec![]
            }
            Msg::FindApi { kind, hints, env } => {
                let names = self.name_model.clone();
                vec![Out::Find(Find {
                    kind,
                    names,
                    hints,
                    env,
                })]
            }
            Msg::StartFor {
                when,
                command,
                env,
                root,
                log,
            } => match self.needs(when) {
                true => self.apply(
                    Msg::Start {
                        command,
                        env,
                        root,
                        log,
                    },
                    now,
                ),
                false => vec![],
            },
            Msg::Throwaway { key, text, attach } => self.throwaway(key, text, attach),
            Msg::AskApi {
                question,
                prompt,
                image,
            } => self.ask_api(question, prompt, image).into_iter().collect(),
            Msg::News(news) => self.news(news),
        }
    }

    /// A command for the agent goes only while it runs.
    fn send(&self, cmd: agent::Cmd) -> Option<Out> {
        self.running.then_some(Out::Cmd(Cmd::Agent(cmd)))
    }

    /// The name model of the link for the throwaway session `key`, when it has one, and then the
    /// prompt; each goes only while the agent runs.
    fn throwaway(&self, key: String, text: String, attach: Vec<Attachment>) -> Vec<Out> {
        let model = self.name_model.clone().map(|model| agent::Cmd::Model {
            key: key.clone(),
            model,
        });
        let prompt = agent::Cmd::Prompt {
            key,
            known: None,
            text,
            attach,
            reads: Vec::new(),
        };
        let cmds = model.into_iter().chain([prompt]);
        cmds.filter_map(|cmd| self.send(cmd)).collect()
    }

    /// The question goes to the light model while one answers, and is open until its answer;
    /// else it goes back unasked, to a throwaway session of the agent. An image goes back only
    /// while the agent runs and takes images; else it gets no name, as with no way to ask
    /// (CLAUDE-37, CLAUDE-39).
    fn ask_api(
        &mut self,
        question: Question,
        prompt: String,
        image: Option<PathBuf>,
    ) -> Option<Out> {
        let Some(api) = self.api() else {
            let image = matches!(question, Question::Image(_));
            let takes = self.running && self.images;
            return (!image || takes).then_some(Out::Unasked { question, prompt });
        };
        self.open.push(question.clone());
        Some(Out::Cmd(Cmd::Light(Light::Ask {
            api,
            question,
            prompt,
            image,
        })))
    }

    /// What the runtime tells. The light model of the names counts after the check of the
    /// `claude` login, since the CLI may refresh its login over the network (NAMES-21); with the
    /// naming off, none names (PROFILE-14). The one of the key hints goes up.
    fn news(&mut self, news: News) -> Vec<Out> {
        match news {
            News::ApiFound { names, hints } => {
                let names = names.filter(|_| !self.naming_off);
                let check = names.map(|api| Out::Cmd(Cmd::Light(Light::Check(api))));
                let light = self.set_api(match check {
                    Some(_) => ApiState::Pending,
                    None => ApiState::Ready(None),
                });
                check
                    .into_iter()
                    .chain([Out::Hints(hints), light])
                    .collect()
            }
            News::ApiChecked(api) => vec![self.set_api(ApiState::Ready(api))],
            News::Answer { question, result } => self.answered(question, result),
        }
    }

    /// The light model of the names changes only here, and the change goes up, so the parent
    /// never keeps an old one (WRITE-20, NAMES-21).
    fn set_api(&mut self, api: ApiState) -> Out {
        self.api = api;
        Out::Light {
            api: self.api(),
            checking: self.api_pending(),
        }
    }

    /// The answer to `question` came, or its error: an error of the names shows once (NAMES-19).
    /// The answer goes up, empty after an error.
    fn answered(&mut self, question: Question, result: Result<String, String>) -> Vec<Out> {
        self.open.retain(|open| *open != question);
        let (answer, error) = match result {
            Ok(text) => (text, None),
            Err(e) => (String::new(), Some(e)),
        };
        let first = error.is_some() && !mem::replace(&mut self.api_failed, true);
        let flash = error
            .filter(|_| first)
            .map(|e| Out::Flash(format!("names through the API: {e}")));
        let told = match question {
            Question::Name { n, id } => Out::Named { n, id, answer },
            Question::Image(path) => Out::ImageAnswer { path, answer },
            Question::Title { opened, old } => Out::Titled {
                opened,
                old,
                answer,
            },
        };
        flash.into_iter().chain([told]).collect()
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
