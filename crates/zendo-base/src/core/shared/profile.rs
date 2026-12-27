//! The agent profiles that zendo knows, and the kind of an agent: data, with no IO (CODEXCLI-4).
//! `setup::config::profile` finds their files and starts their programs.

/// The kind of an agent. What zendo can do with it depends on the kind and on the ACP capabilities
/// that the agent reports; a feature that an agent cannot do turns off only its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Claude,
    Codex,
    /// Any other ACP agent command.
    Other,
}

/// An agent that zendo knows: its ACP adapter, pinned, and its command-line tool.
pub struct Profile {
    pub kind: Kind,
    /// The name for `--agent` and `agent = ...` in the config.
    pub id: &'static str,
    pub name: &'static str,
    pub package: &'static str,
    pub version: &'static str,
    /// The adapter entry point in its package.
    pub entry: &'static str,
    /// The folder of the adapter in the data folder of zendo.
    pub dir: &'static str,
    /// The command-line tool of the agent, for the login check.
    pub cli: &'static str,
    /// The name of the command-line tool in the text of the UI (CODEXCLI-4).
    pub cli_name: &'static str,
    /// Hand the thread to the command-line tool (`ctrl-o`): the arguments before the session ID.
    pub handoff: Option<&'static [&'static str]>,
}

pub const CLAUDE: Profile = Profile {
    kind: Kind::Claude,
    id: "claude",
    name: "Claude",
    package: "@agentclientprotocol/claude-agent-acp",
    version: "0.106.0",
    entry: "dist/index.js",
    dir: "agent",
    cli: "claude",
    cli_name: "Claude Code",
    handoff: Some(&["--resume"]),
};

pub const CODEX: Profile = Profile {
    kind: Kind::Codex,
    id: "codex",
    name: "Codex",
    package: "@agentclientprotocol/codex-acp",
    version: "2.6.0",
    entry: "dist/index.js",
    dir: "agent-codex",
    cli: "codex",
    cli_name: "Codex",
    // codex-acp makes the ACP session ID from the Codex thread ID, so `codex resume` takes it.
    handoff: Some(&["resume"]),
};

/// The names of the agent in the text of the UI, from the config (CODEXCLI-4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// The agent of the chat: "Claude", "Codex", or the name that another agent gave.
    pub agent: String,
    /// Its command-line tool: "Claude Code", "Codex", or the program of the hand-off.
    pub cli: String,
}

impl Names {
    /// `text` with the marks `{agent}` and `{cli}` replaced by the names.
    pub fn fill(&self, text: &str) -> String {
        text.replace("{agent}", &self.agent)
            .replace("{cli}", &self.cli)
    }
}

pub const PROFILES: [&Profile; 2] = [&CLAUDE, &CODEX];

impl Profile {
    /// The names of this agent in the text of the UI (CODEXCLI-4).
    pub fn names(&self) -> Names {
        Names {
            agent: self.name.into(),
            cli: self.cli_name.into(),
        }
    }

    pub fn by_id(id: &str) -> Option<&'static Profile> {
        PROFILES.into_iter().find(|p| p.id == id.trim())
    }

    pub fn by_kind(kind: Kind) -> Option<&'static Profile> {
        PROFILES.into_iter().find(|p| p.kind == kind)
    }
}

/// The kind of an agent command: by the name of its adapter package, or by a profile name.
pub fn kind_of(cmd: &str) -> Kind {
    if let Some(p) = Profile::by_id(cmd) {
        return p.kind;
    }
    let c = cmd.replace('\\', "/");
    if c.contains("claude-agent-acp") || c.contains("claude-code-acp") {
        Kind::Claude
    } else if c.contains("codex-acp") {
        Kind::Codex
    } else {
        Kind::Other
    }
}
