//! The answers and the commands of the children of the agent group as the message and the
//! command of the group (COMP-5), so that the root names only its child:
//! `Msg::agent(chat_input::News::..)` (issue #187). Each `impl` is written by hand: the graph of
//! the app sees an `impl` as an item, not one that a macro writes.
use super::{Cmd, Msg};
use crate::core::agent::chat_input::Msg as ChatMsg;
use crate::core::agent::chat_input::composer::{tools, window};
use crate::core::agent::chat_input::{ComposerMsg, EditMsg};
use crate::core::agent::jobs::RecapJob;
use crate::core::agent::terms_io::TermCmd;
use crate::core::agent::{
    board_link, chat_input, images, jobs, link, recaps, side_chats, terms_io,
};
use crate::core::shared::agent;
use crate::core::shared::profile::Kind;
use crate::core::shared::state::InputDraft;
use crate::keys::{ChipAct, ToolsAct};
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The group has one carrier of the message of the chat input, `Msg::Chat` (COMP-5). These three
/// build it for the input of agent session `session` and replace the old variants `Input`, `Edit`
/// and `Window` one for one.
impl Msg {
    /// A message of the chat input of agent session `session`: its changes.
    pub fn input(session: usize, msg: ComposerMsg) -> Msg {
        Msg::Chat(ChatMsg::Input { session, msg })
    }

    /// A message of the edits of the chat input of agent session `session`.
    pub fn edit(session: usize, msg: EditMsg) -> Msg {
        Msg::Chat(ChatMsg::Edit { session, msg })
    }

    /// A message of the chip window of the chat input of agent session `session`.
    pub fn window(session: usize, msg: window::Msg) -> Msg {
        Msg::Chat(ChatMsg::Window { session, msg })
    }

    /// The key `act` of the chip window of the input of agent session `session`, with a page of
    /// `page` rows of `width` cells (CLAUDE-50).
    pub fn chip_key(session: usize, act: Option<ChipAct>, page: usize, width: usize) -> Msg {
        Msg::window(session, window::Msg::Key { act, page, width })
    }

    /// The wheel moves the scroll of the chip window by `rows` rows of `width` cells (CLAUDE-50).
    pub fn chip_scroll(session: usize, rows: isize, width: usize) -> Msg {
        Msg::window(session, window::Msg::ScrollRows { rows, width })
    }

    /// `esc` closes the chip window (CLAUDE-51).
    pub fn chip_close(session: usize) -> Msg {
        Msg::window(session, window::Msg::Close)
    }

    /// A click on the chip `label` of the input; the second one of a double-click opens it.
    pub fn chip_click(session: usize, label: String) -> Msg {
        Msg::window(session, window::Msg::ClickChip { label })
    }

    /// A click on a chip of a message; the second one of a double-click opens it (CLAUDE-63).
    pub fn chip_click_message(session: usize, content: String) -> Msg {
        Msg::window(session, window::Msg::ClickMessage { content })
    }

    /// Show the text `lines` that is no chip in the chip window, under `label` (INTER-15).
    pub fn chip_show(session: usize, label: String, lines: Vec<String>) -> Msg {
        Msg::window(session, window::Msg::Show { label, lines })
    }

    /// `down` on the last row of the input: the cursor goes to the first of the `count` chat tools
    /// (TOOLS-6).
    pub fn tools_enter(session: usize, count: usize) -> Msg {
        Msg::tools(session, tools::Msg::Enters { count })
    }

    /// The key `act` on the `count` chat tools; `doc`: the open document of the tool (TOOLS-4,
    /// TOOLS-7 to TOOLS-9).
    pub fn tools_key(
        session: usize,
        act: Option<ToolsAct>,
        count: usize,
        doc: Option<String>,
    ) -> Msg {
        Msg::tools(session, tools::Msg::Key { act, count, doc })
    }

    /// A click, on the tool or elsewhere (TOOLS-4, PANES-46).
    pub fn tools_click(session: usize, on_tool: bool) -> Msg {
        Msg::tools(session, tools::Msg::Clicked { on_tool })
    }

    /// The open document is `id`, and `count` chat tools show (TOOLS-2, TOOLS-11).
    pub fn tools_sync(session: usize, id: Option<String>, count: usize) -> Msg {
        Msg::tools(session, tools::Msg::Synced { id, count })
    }

    /// A click on the tool `open document` of the document `id` (TOOLS-4).
    pub fn tools_toggle(session: usize, id: String) -> Msg {
        Msg::tools(session, tools::Msg::ToggleDoc { id })
    }

    /// The file or folder `old` has the name `new` now: the choice of a document follows (TOOLS-5).
    pub fn tools_moved(session: usize, old: String, new: String) -> Msg {
        Msg::tools(session, tools::Msg::Moved { old, new })
    }

    /// A message of the chat tools of the input of agent session `session`.
    fn tools(session: usize, msg: tools::Msg) -> Msg {
        Msg::window(session, window::Msg::Tools(msg))
    }

    /// The drafts of the chat inputs that the state file kept, by agent session (ADR 0011).
    pub fn chat_load(drafts: BTreeMap<usize, InputDraft>) -> Msg {
        Msg::Chat(ChatMsg::Load(drafts))
    }

    /// A tick of the clock: a draft that changed goes to the state file in time (ADR 0011).
    pub fn chat_tick() -> Msg {
        Msg::Chat(ChatMsg::Tick)
    }

    /// The drafts go to the state file now, as at the quit (ADR 0011).
    pub fn chat_save() -> Msg {
        Msg::Chat(ChatMsg::Save)
    }

    /// The text `text` came from the clipboard into the chat input that has the keys (CLAUDE-16).
    pub fn chat_pasted(text: String) -> Msg {
        Msg::Chat(ChatMsg::Pasted(text))
    }
}

/// The jobs of the agent that the root starts and ends (WORK, ADR 0008).
impl Msg {
    /// The job `job` starts in the throwaway session `key`.
    pub fn job_start(key: String, job: RecapJob) -> Msg {
        Msg::Jobs(jobs::Msg::Start {
            key,
            job: Box::new(job),
        })
    }

    /// The text `text` of the file `rel` came for its review: the job starts (WORK-13).
    pub fn review_text(rel: String, text: String) -> Msg {
        Msg::Jobs(jobs::Msg::Review { rel, text })
    }

    /// The agent went down: its job goes.
    pub fn jobs_drop() -> Msg {
        Msg::Jobs(jobs::Msg::Drop)
    }
}

/// What the root asks of the link and of the image names that is a request of the group, not a
/// message of one child (COMP-5): the root names no type of the link (COMP-2).
impl Msg {
    /// Start the agent process `command` in `root`, with its log in the file `log`; the link drops
    /// the start while the agent runs (ZENDO-2).
    pub fn start_agent(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::Start {
            command,
            env,
            root,
            log,
        })
    }

    /// Start the agent where no light model answers, or where its check is not over (NAMES-16).
    pub fn start_agent_without_api(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::StartFor {
            when: link::Need::NoApi,
            command,
            env,
            root,
            log,
        })
    }

    /// Start the agent for a title: where no light model answers, none is checked, and the agent is
    /// not down (FLOAT-18, FLOAT-19, NAMES-16).
    pub fn start_agent_for_titles(
        command: String,
        env: BTreeMap<String, String>,
        root: PathBuf,
        log: PathBuf,
    ) -> Msg {
        Msg::Link(link::Msg::StartFor {
            when: link::Need::Titles,
            command,
            env,
            root,
            log,
        })
    }

    /// Send the command `cmd` to the agent: the link sends it while the agent runs (ADR 0008).
    pub fn send(cmd: agent::Cmd) -> Msg {
        Msg::Link(link::Msg::Send(cmd))
    }

    /// Ask the light model for the name of agent session `n`, whose Claude session is `id`, with
    /// `prompt`; where none answers, the group asks the agent in a throwaway session (NAMES-15,
    /// NAMES-16).
    pub fn ask_name(n: usize, id: String, prompt: String) -> Msg {
        Msg::ask_light(link::Question::Name { n, id }, prompt)
    }

    /// Ask the light model for the title of the float that opened at `opened`, whose title of the
    /// agent is `old`, with `prompt`; where none answers, the group asks the agent in a throwaway
    /// session (FLOAT-18, FLOAT-19, NAMES-15, NAMES-16).
    pub fn ask_title(opened: DateTime<Local>, old: Option<String>, prompt: String) -> Msg {
        Msg::ask_light(link::Question::Title { opened, old }, prompt)
    }

    fn ask_light(question: link::Question, prompt: String) -> Msg {
        Msg::Link(link::Msg::AskApi {
            question,
            prompt,
            image: None,
        })
    }

    /// The agent process went down, for the reason `why`.
    pub fn agent_down(why: String) -> Msg {
        Msg::Link(link::Msg::Down(why))
    }

    /// The agent process told its name `name`, whether it takes images and whether it forks a
    /// session (CLAUDE-37, FORK-1).
    pub fn agent_ready(name: String, images: bool, fork: bool) -> Msg {
        Msg::Link(link::Msg::Ready { name, images, fork })
    }

    /// The model that names the agent sessions; none: the default model of the agent (NAMES-12).
    pub fn name_model(model: Option<String>) -> Msg {
        Msg::Link(link::Msg::NameModel(model))
    }

    /// Find the light models on the machine at the start: the one that names, and the one of the
    /// key hints `hints`, for the agent `kind`, with the variables of the agents `env` (NAMES-15,
    /// REKEY-6, ENV-1).
    pub fn find_api(kind: Kind, hints: Option<String>, env: BTreeMap<String, String>) -> Msg {
        Msg::Link(link::Msg::FindApi { kind, hints, env })
    }

    /// The user pasted the image at `path`: the group chooses how its name is asked (CLAUDE-37,
    /// CLAUDE-39).
    pub fn image_pasted(path: PathBuf) -> Msg {
        Msg::Images(images::Msg::Pasted(path))
    }
}

/// What the root tells the message board: the root names no message of the board (COMP-2,
/// COMP-5).
impl Msg {
    /// The board is in the folder `dir`, for the repository `repo` on the board (ADR 0021).
    pub fn board_open(dir: PathBuf, repo: String) -> Msg {
        Msg::Board(board_link::Msg::Open { dir, repo })
    }

    /// The user asked a question: the fuse of the board starts again (BOARD-37).
    pub fn user_asked() -> Msg {
        Msg::Board(board_link::Msg::UserAsked)
    }

    /// The turn of zendo session `n` ended: the initiations that it took land (BOARD-9).
    pub fn turn_ended(n: usize) -> Msg {
        Msg::Board(board_link::Msg::TurnEnded(n))
    }

    /// zendo quits: no heartbeat stays behind, so each watch of the board of the repository ends
    /// and prints the reason (ADR 0021, BOARD-22).
    pub fn board_quit() -> Msg {
        Msg::Board(board_link::Msg::Quit)
    }

    /// The posts that session `n` did not see yet, at the time `now` in ms (BOARD-17).
    pub fn board_context(n: usize, now: u64) -> Msg {
        Msg::Board(board_link::Msg::Context { n, now })
    }
}

/// The news of the light model that the runtime tells the link of the group, for the tests of the
/// root: they give it to see what the root does with the light model (the key hints, the backups
/// that explain lost changes), and name no type of the link, a child of the group (COMP-2, COMP-4).
#[cfg(test)]
impl Msg {
    /// The runtime found the light model `names` that names, and `hints` of the key hints
    /// (NAMES-15, REKEY-6).
    pub fn light_found(names: Option<agent::api::Api>, hints: Option<agent::api::Api>) -> Msg {
        Msg::from(link::News::ApiFound { names, hints })
    }

    /// The runtime checked the login of the light model: `api` answers, or none (NAMES-21).
    pub fn light_checked(api: Option<agent::api::Api>) -> Msg {
        Msg::from(link::News::ApiChecked(api))
    }
}

impl From<agent::Event> for Msg {
    fn from(e: agent::Event) -> Self {
        Msg::Event(e)
    }
}

impl From<board_link::Msg> for Msg {
    fn from(msg: board_link::Msg) -> Self {
        Msg::Board(msg)
    }
}

impl From<side_chats::Told> for Msg {
    fn from(told: side_chats::Told) -> Self {
        Msg::Sides(side_chats::Msg::Told(told))
    }
}

impl From<chat_input::News> for Msg {
    fn from(news: chat_input::News) -> Self {
        Msg::Chat(ChatMsg::News(news))
    }
}

impl From<terms_io::News> for Msg {
    fn from(news: terms_io::News) -> Self {
        Msg::Terms(terms_io::Msg::News(news))
    }
}

impl From<link::News> for Msg {
    fn from(news: link::News) -> Self {
        Msg::Link(link::Msg::News(news))
    }
}

impl From<jobs::Msg> for Msg {
    fn from(msg: jobs::Msg) -> Self {
        Msg::Jobs(msg)
    }
}

impl From<recaps::News> for Msg {
    fn from(news: recaps::News) -> Self {
        Msg::Jobs(jobs::Msg::Read(news))
    }
}

impl From<board_link::Cmd> for Cmd {
    fn from(cmd: board_link::Cmd) -> Self {
        Cmd::Board(cmd)
    }
}

impl From<side_chats::Cmd> for Cmd {
    fn from(cmd: side_chats::Cmd) -> Self {
        Cmd::Forks(cmd)
    }
}

impl From<chat_input::Cmd> for Cmd {
    fn from(cmd: chat_input::Cmd) -> Self {
        Cmd::ChatInput(cmd)
    }
}

impl From<TermCmd> for Cmd {
    fn from(cmd: TermCmd) -> Self {
        Cmd::Term(cmd)
    }
}

impl From<link::Cmd> for Cmd {
    fn from(cmd: link::Cmd) -> Self {
        Cmd::Link(cmd)
    }
}

impl From<jobs::Cmd> for Cmd {
    fn from(cmd: jobs::Cmd) -> Self {
        Cmd::Jobs(cmd)
    }
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
