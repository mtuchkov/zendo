//! What the model knows of the agent, as a component (COMP-1, COMP-4): whether it runs, its name
//! and what it can do, and the questions for the names of sessions and images, through the agent
//! or its API (ADR 0008, ADR 0010). The runtime has the process of the agent: the link asks it
//! with commands (ADR 0028). The link does not see the app. It gives its commands to its parent
//! as outs; they go to the runtime after the asks of the files, as the runtime has to do them.
use crate::agent::Cmd;
use crate::agent::api::{Api, Question};
use crate::core::images::ImageNames;
use crate::core::{app, images};
use std::collections::BTreeMap;
use std::mem;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
    /// The agent forks sessions; none until it is ready (ASIDE-6).
    fork: Option<bool>,
    /// The model that names the agent sessions; none: the default model of the agent (NAMES-12).
    name_model: Option<String>,
    /// The pasted images that the name model names (CLAUDE-37).
    image_names: ImageNames,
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
    Send(Cmd),
    /// Ask the runtime for a new agent process, with its log in the file `log`. What made the
    /// last one go down is past.
    Start {
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
        now: Instant,
    },
    /// The agent process is gone, for the reason `why`.
    Down(String),
    /// The agent is ready: its name, and whether it takes images in a prompt.
    Ready {
        name: String,
        images: bool,
        fork: bool,
    },
    /// The model that names the agent sessions; none: the default model of the agent (NAMES-12).
    NameModel(Option<String>),
    /// The light model that `find` gave: it counts after the runtime checked the `claude` login,
    /// since the CLI may refresh its login over the network (NAMES-21).
    StartApi(Option<Api>),
    /// Use `api` for the names from now on; none: the throwaway sessions (NAMES-16). The check
    /// of the `claude` login ends with this too.
    Api(Option<Api>),
    /// Ask the API, when there is one, with `prompt` and the image at `image`.
    AskApi {
        question: Question,
        prompt: String,
        image: Option<PathBuf>,
    },
    /// The answer to `question` came, or the error `error`.
    Answered {
        question: Question,
        error: Option<String>,
    },
    /// A message of the names of pasted images (COMP-5).
    Images(images::Msg),
}

/// What the link tells its parent.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar: an error of the API shows once (NAMES-19).
    Flash(String),
    /// What the names of pasted images tell.
    Images(images::Out),
    /// A command for the runtime: to the agent process or the light model, in their order.
    Cmd(app::Cmd),
}

impl AgentLink {
    /// A link that names sessions with `name_model`; with `naming_off` nothing names (PROFILE-14).
    pub fn with_name_model(name_model: Option<String>, naming_off: bool) -> Self {
        Self {
            name_model,
            naming_off,
            ..Self::default()
        }
    }

    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub fn naming_off(&self) -> bool {
        self.naming_off
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Send(cmd) if self.running => return vec![Out::Cmd(app::Cmd::Agent(cmd))],
            Msg::Send(_) => {}
            Msg::Start {
                command,
                env,
                root,
                log,
                now,
            } => {
                (self.running, self.down, self.asked_at) = (true, None, Some(now));
                return vec![Out::Cmd(app::Cmd::StartAgent {
                    command,
                    env,
                    root,
                    log,
                })];
            }
            Msg::Down(why) => (self.running, self.down) = (false, Some(why)),
            Msg::Ready { name, images, fork } => {
                (self.name, self.images, self.fork) = (Some(name), images, Some(fork))
            }
            Msg::NameModel(model) => self.name_model = model,
            Msg::StartApi(Some(api)) => {
                self.api = ApiState::Pending;
                return vec![Out::Cmd(app::Cmd::CheckApi(api))];
            }
            Msg::StartApi(None) => self.api = ApiState::Ready(None),
            Msg::Api(api) => self.api = ApiState::Ready(api),
            Msg::AskApi {
                question,
                prompt,
                image,
            } => return self.ask_api(question, prompt, image).into_iter().collect(),
            Msg::Answered { question, error } => {
                self.open.retain(|open| *open != question);
                let Some(e) = error else { return vec![] };
                let first = !mem::replace(&mut self.api_failed, true);
                return first
                    .then(|| Out::Flash(format!("names through the API: {e}")))
                    .into_iter()
                    .collect();
            }
            Msg::Images(msg) => {
                return self
                    .image_names
                    .update(msg)
                    .into_iter()
                    .map(Out::Images)
                    .collect();
            }
        }
        vec![]
    }

    fn ask_api(
        &mut self,
        question: Question,
        prompt: String,
        image: Option<PathBuf>,
    ) -> Option<Out> {
        let ApiState::Ready(Some(api)) = &self.api else {
            return None;
        };
        self.open.push(question.clone());
        Some(Out::Cmd(app::Cmd::AskApi {
            api: api.clone(),
            question,
            prompt,
            image,
        }))
    }

    /// The agent process runs, as far as the model knows.
    pub fn running(&self) -> bool {
        self.running
    }

    /// The agent process was asked for more than `limit` ago, and it has not told its name: it
    /// does not answer (ZENDO-2).
    pub fn late(&self, now: Instant, limit: Duration) -> bool {
        self.running
            && self.name.is_none()
            && self
                .asked_at
                .is_some_and(|at| now.saturating_duration_since(at) > limit)
    }

    /// The time at which the agent counts as late, while it has not told its name.
    pub fn late_at(&self, limit: Duration) -> Option<Instant> {
        self.asked_at
            .filter(|_| self.running && self.name.is_none())
            .map(|at| at + limit + Duration::from_millis(1))
    }

    /// The name of the agent, when it is ready.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn ready(&self) -> bool {
        self.name.is_some()
    }

    pub fn down(&self) -> Option<&str> {
        self.down.as_deref()
    }

    pub fn images(&self) -> bool {
        self.images
    }

    /// The agent forks sessions; none before it is ready (ASIDE-6).
    pub fn can_fork(&self) -> Option<bool> {
        self.fork
    }

    pub fn name_model(&self) -> Option<String> {
        self.name_model.clone()
    }

    pub fn api(&self) -> Option<&Api> {
        match &self.api {
            ApiState::Ready(a) => a.as_ref(),
            ApiState::Pending => None,
        }
    }

    /// zendo does not know yet whether the agent has an API.
    pub fn api_pending(&self) -> bool {
        matches!(self.api, ApiState::Pending)
    }

    /// The questions to the API without an answer yet.
    pub fn api_asks(&self) -> &[Question] {
        &self.open
    }

    /// The names of pasted images that throwaway sessions write.
    pub fn image_names(&self) -> &ImageNames {
        &self.image_names
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
