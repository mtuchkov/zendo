//! `zendo doctor --fix --agent`: when Node.js or npm is missing, the agent installs Node.js 22 LTS
//! in an interactive session in this terminal (docs/zendo/cli/doctor-node.md, CMD-43 to CMD-47).
use super::agent_checks::node_and_npm;
use super::{BTreeMap, Out, Path, PathBuf, agent_var, config, fonts};
use std::env::consts;

/// What the session of the agent for Node.js needs.
pub(super) struct NodeFix<'a> {
    /// The agent environment: the agent and the check after it use it (ENV-1).
    pub env: &'a BTreeMap<String, String>,
    /// The kind of the agent of the config, which chooses the program (FONT-44).
    pub kind: config::Kind,
    /// Whether the input is a terminal.
    pub tty: bool,
    /// A program on the `PATH` of the agent environment.
    pub find: &'a dyn Fn(&str) -> Option<PathBuf>,
}

/// The program of the failed check of Node.js or npm, from the labels of the failed checks.
pub(super) fn missing(o: &Out) -> Option<&'static str> {
    ["node", "npm"]
        .into_iter()
        .find(|p| o.failures.iter().any(|f| f == p))
}

impl NodeFix<'_> {
    /// The session of the agent for the missing program `missing` (CMD-43), then the check of
    /// Node.js and npm again (CMD-46). True when they work at its end.
    pub(super) async fn run(&self, o: &Out, missing: &str) -> bool {
        let Some((name, program)) = self.agent() else {
            no_session(o, self.tty);
            return false;
        };
        let home = agent_var(self.env, "HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
        o.ok(
            name,
            "starts: end the session when Node.js 22 LTS is installed",
        );
        let message = first_message(missing, &home);
        if let Err(e) = fonts::agent_session(&program, self.env, &message, &home) {
            o.warn(name, format!("did not start: {e}"));
        }
        recheck(o, self.env).await
    }

    /// The program of the session: the agent of FONT-44, else the other one; none without a
    /// terminal (CMD-47).
    fn agent(&self) -> Option<(&'static str, PathBuf)> {
        let first = fonts::agent_program(self.kind);
        let other = if first == "codex" { "claude" } else { "codex" };
        [first, other]
            .into_iter()
            .filter(|_| self.tty)
            .find_map(|name| (self.find)(name).map(|path| (name, path)))
    }
}

/// The first message: the operating system, the missing program, the version that zendo needs,
/// and the home folder as the place of the install (CMD-44). No text about approvals (CMD-45).
fn first_message(missing: &str, home: &Path) -> String {
    let os = match consts::OS {
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    include_str!("../../../resources/node-install-prompt.md")
        .replace("{program}", missing)
        .replace("{os}", &format!("{os} ({})", consts::ARCH))
        .replace("{home}", &home.display().to_string())
}

/// Node.js and npm again with the agent environment, after the session (CMD-46).
async fn recheck(o: &Out, env: &BTreeMap<String, String>) -> bool {
    let works = node_and_npm(env).await;
    if works {
        o.ok("node", "Node.js and npm work now");
    } else {
        o.warn("node", "zendo does not find Node.js and npm yet");
        o.hint("Open a new terminal, so that its PATH has Node.js, and run `zendo doctor --fix` there.");
    }
    works
}

/// No session: without a terminal, or with neither `claude` nor `codex` (CMD-47).
fn no_session(o: &Out, tty: bool) {
    o.warn(
        "node",
        if tty {
            "no agent installs it: neither `claude` nor `codex` is on the PATH"
        } else {
            "the agent installs it only in a terminal"
        },
    );
    o.hint("Install Node.js 22 LTS from nodejs.org, or install Claude Code with its own installer, which needs no Node.js, and run `zendo doctor --fix --agent` again.");
}

#[cfg(test)]
#[path = "node_fix_tests.rs"]
mod tests;
