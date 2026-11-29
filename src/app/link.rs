//! What the model knows of the agent: whether it runs, its name and what it can do, and the
//! questions for the names of sessions and images, through the agent or its API (ADR 0008,
//! ADR 0010). The runtime has the process of the agent: the link asks it with commands
//! (ADR 0028). The link does not see the app.
use crate::agent::Cmd;
use crate::agent::api::{Api, Question};
use crate::agent::work::Asked;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Default)]
pub struct AgentLink {
    /// The model asked the runtime to start the agent, and no message said that it went down.
    running: bool,
    /// The commands that the next step of the model gives to the runtime, in their order.
    out: Vec<crate::app::Cmd>,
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
    /// For each session ID: the last question for its name (NAMES-10).
    asked: HashMap<String, Asked>,
    /// The pasted images that the name model names: by session key, the file and the answer so far.
    image_names: HashMap<String, (PathBuf, String)>,
    /// The light model that names sessions and images, or the check of the `claude` login (NAMES-15,
    /// NAMES-21).
    api: ApiState,
    /// The questions to the API without an answer yet.
    open: Vec<Question>,
    /// An error of the API has shown in the flash line (NAMES-19).
    api_failed: bool,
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

impl AgentLink {
    /// A link that names sessions with `name_model`.
    pub fn with_name_model(name_model: Option<String>) -> Self {
        Self { name_model, ..Self::default() }
    }

    /// The agent process runs, as far as the model knows.
    pub fn running(&self) -> bool {
        self.running
    }

    /// Send a command to the agent, when it runs.
    pub fn send(&mut self, cmd: Cmd) {
        if self.running {
            self.out.push(crate::app::Cmd::Agent(cmd));
        }
    }

    /// Ask the runtime for a new agent process, with its log in the file `log`. What made the
    /// last one go down is past.
    pub fn start(&mut self, command: String, env: BTreeMap<String, String>, root: PathBuf, log: PathBuf, now: Instant) {
        self.connected();
        self.asked_at = Some(now);
        self.out.push(crate::app::Cmd::StartAgent { command, env, root, log });
    }

    /// The model counts the agent process as running.
    fn connected(&mut self) {
        (self.running, self.down) = (true, None);
    }

    /// The agent process is gone, for the reason `why`.
    pub fn disconnect(&mut self, why: String) {
        (self.running, self.down) = (false, Some(why));
    }

    /// The agent process was asked for more than `limit` ago, and it has not told its name: it
    /// does not answer (ZENDO-2).
    pub fn late(&self, now: Instant, limit: std::time::Duration) -> bool {
        self.running && self.name.is_none() && self.asked_at.is_some_and(|at| now.saturating_duration_since(at) > limit)
    }

    /// The time at which the agent counts as late, while it has not told its name.
    pub fn late_at(&self, limit: std::time::Duration) -> Option<Instant> {
        self.asked_at.filter(|_| self.running && self.name.is_none()).map(|at| at + limit + std::time::Duration::from_millis(1))
    }

    /// The commands for the runtime that the link collected.
    pub(crate) fn take_out(&mut self) -> Vec<crate::app::Cmd> {
        std::mem::take(&mut self.out)
    }

    /// The agent is ready: its name.
    pub fn set_name(&mut self, name: String) {
        self.name = Some(name);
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

    pub fn set_images(&mut self, images: bool) {
        self.images = images;
    }

    pub fn name_model(&self) -> Option<String> {
        self.name_model.clone()
    }

    pub fn set_name_model(&mut self, model: Option<String>) {
        self.name_model = model;
    }

    /// The last question for the name of the Claude session `id`.
    pub fn asked(&self, id: &str) -> Option<&Asked> {
        self.asked.get(id)
    }

    /// zendo asks for the name of session `id` now, at a conversation of `size`.
    pub fn ask_name(&mut self, id: &str, size: usize, now: Instant) {
        self.asked.insert(id.to_string(), Asked { size, at: now });
    }

    /// The light model that `find` gave: it counts after the runtime checked the `claude` login,
    /// since the CLI may refresh its login over the network (NAMES-21).
    pub fn start_api(&mut self, api: Option<Api>) {
        self.api = match api {
            Some(api) => {
                self.out.push(crate::app::Cmd::CheckApi(api));
                ApiState::Pending
            }
            None => ApiState::Ready(None),
        };
    }

    /// Use `api` for the names from now on; none: the throwaway sessions (NAMES-16). The check
    /// of the `claude` login ends with this too.
    pub fn set_api(&mut self, api: Option<Api>) {
        self.api = ApiState::Ready(api);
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

    /// Ask the API, when there is one, with `prompt` and the image at `image`.
    pub fn ask_api(&mut self, question: Question, prompt: String, image: Option<PathBuf>) {
        if let ApiState::Ready(Some(api)) = &self.api {
            self.open.push(question.clone());
            self.out.push(crate::app::Cmd::AskApi { api: api.clone(), question, prompt, image });
        }
    }

    /// The answer to `question` came.
    pub fn api_answered(&mut self, question: &Question) {
        self.open.retain(|open| open != question);
    }

    /// The questions to the API without an answer yet.
    pub fn api_asks(&self) -> &[Question] {
        &self.open
    }

    /// True the first time only: an error of the API shows once (NAMES-19).
    pub fn api_failed_once(&mut self) -> bool {
        !std::mem::replace(&mut self.api_failed, true)
    }

    /// The name model names the image at `path` in the throwaway session `key`.
    pub fn name_image(&mut self, key: String, path: PathBuf) {
        self.image_names.insert(key, (path, String::new()));
    }

    /// A part of the answer for the image of session `key`.
    pub fn image_text(&mut self, key: &str, text: &str) {
        if let Some((_, buf)) = self.image_names.get_mut(key) {
            buf.push_str(text);
        }
    }

    /// The naming turn of `key` ended: the image and the answer.
    pub fn take_image(&mut self, key: &str) -> Option<(PathBuf, String)> {
        self.image_names.remove(key)
    }

    /// No image waits for a name.
    pub fn no_image_waits(&self) -> bool {
        self.image_names.is_empty()
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
