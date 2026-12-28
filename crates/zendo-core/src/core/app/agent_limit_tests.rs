//! The time limit of the start of the agent (CLAUDE-69).
use super::limit;
use std::time::Duration;

// CLAUDE-69: a command that runs a program that downloads the agent first, also after `env` and
// `NAME=value` words or by the path of the program, has 180 s.
#[test]
fn a_command_that_downloads_first_has_180_s() {
    for command in [
        "npx -y @agentclientprotocol/claude-agent-acp@0.106.0",
        "pnpx some-acp",
        "bunx some-acp",
        "uvx some-acp",
        "pnpm dlx some-acp",
        "yarn dlx some-acp",
        "env NODE_OPTIONS=--use-system-ca npx some-acp",
        "HTTPS_PROXY=http://proxy:3128 npx some-acp",
        "/usr/local/bin/npx some-acp",
    ] {
        assert_eq!(limit(command), Duration::from_secs(180), "{command}");
    }
}

// CLAUDE-69: any other command starts the agent at once, and has 10 s.
#[test]
fn a_command_that_starts_at_once_has_10_s() {
    for command in [
        "sleep 600",
        "claude-code-acp",
        "node /data/claude-agent-acp/dist/index.js",
        "npxtool --acp",
        "pnpm exec some-acp",
        "yarn run some-acp",
        "env FOO=1 codex-acp",
    ] {
        assert_eq!(limit(command), Duration::from_secs(10), "{command}");
    }
}
