//! The time that the agent of the start of zendo has to answer before the status bar shows that it
//! does not answer: 10 s, the limit of the attention of the user (Nielsen 1993), and 180 s for a
//! command that downloads the agent before it starts it (ZENDO-2, CLAUDE-69).
use std::time::Duration;

/// The limit of a command that starts the agent at once.
const AT_ONCE: Duration = Duration::from_secs(10);
/// The limit of a command that downloads the agent first.
const DOWNLOAD: Duration = Duration::from_secs(180);

/// The programs, with their sub-command where they need one, that download a package before they
/// run it (CLAUDE-69).
const DOWNLOADERS: [&str; 6] = ["npx", "pnpx", "bunx", "uvx", "pnpm dlx", "yarn dlx"];

/// The time that the agent of the command `command` has to tell its name.
pub(super) fn limit(command: &str) -> Duration {
    if downloads_first(command) {
        DOWNLOAD
    } else {
        AT_ONCE
    }
}

/// The command runs a program of `DOWNLOADERS`, by its name or its path, after `env` and the
/// `NAME=value` words before it.
fn downloads_first(command: &str) -> bool {
    let mut words = command
        .split_whitespace()
        .skip_while(|w| *w == "env" || w.contains('='));
    let program = words
        .next()
        .and_then(|w| w.rsplit(['/', '\\']).next())
        .unwrap_or_default();
    let sub = words.next().unwrap_or_default();
    DOWNLOADERS.iter().any(|d| match d.split_once(' ') {
        Some((name, wants)) => name == program && wants == sub,
        None => *d == program,
    })
}

#[cfg(test)]
#[path = "agent_limit_tests.rs"]
mod tests;
