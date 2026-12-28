//! The time limit of the start of the agent (CLAUDE-69).
use super::limit;
use std::time::Duration;

// CLAUDE-69: a command that runs a program that downloads the agent first, also after `env` and
// `NAME=value` words or by the path of the program, has 180 s. The words are those of a shell, as
// the runtime splits them: quotes group, a backslash escapes.
#[test]
fn a_command_that_downloads_first_has_180_s() {
    for command in [
        "npx -y @agentclientprotocol/claude-agent-acp@0.106.0",
        "pnpx some-acp",
        "bunx some-acp",
        "uvx some-acp",
        "pnpm dlx some-acp",
        "yarn dlx some-acp",
        "npm exec some-acp",
        "npm x some-acp",
        "bun x some-acp",
        "pipx run some-acp",
        "env NODE_OPTIONS=--use-system-ca npx some-acp",
        "HTTPS_PROXY=http://proxy:3128 npx some-acp",
        "/usr/local/bin/npx some-acp",
        "NODE_OPTIONS=\"--use-system-ca --trace-warnings\" npx some-acp",
        "\"npx\" -y some-acp",
        "'npx' some-acp",
        "\"/opt/my tools/npx\" some-acp",
        "/opt/my\\ tools/npx some-acp",
        "/usr/bin/env FOO=1 npx some-acp",
    ] {
        assert_eq!(limit(command), Duration::from_secs(180), "{command}");
    }
}

// CLAUDE-69: the words of the command are those of `shell_words::split` 1.1.1, which the runtime
// uses to start the agent: a backslash before a new line joins the lines, also in double quotes;
// only a space, a tab and a new line part the words; a `#` at the start of a word starts a comment
// up to the new line; a backslash at the end stays.
#[test]
fn the_words_are_those_of_the_split_of_the_runtime() {
    let wrong: Vec<_> = [
        ("\\\nnpx some-acp", 180),
        ("npm \\\n exec some-acp", 180),
        ("\"np\\\nx\" some-acp", 180),
        ("n\\\npx some-acp", 180),
        ("# a comment\nnpx some-acp", 180),
        ("npx#1 some-acp", 10),
        ("npx\u{a0}some-acp", 10),
        ("npx\rsome-acp", 10),
        ("npm exec\\", 10),
    ]
    .into_iter()
    .filter(|(command, secs)| limit(command) != Duration::from_secs(*secs))
    .collect();
    assert!(wrong.is_empty(), "commands with the wrong limit: {wrong:?}");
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
        "npm install some-acp",
        "bun run some-acp",
        "\"npx tool\" some-acp",
    ] {
        assert_eq!(limit(command), Duration::from_secs(10), "{command}");
    }
}

// CLAUDE-69: `env` runs the program after its options and their operands, so a downloader after
// `env -i`, `env -u NAME`, `env -a NAME`, `env -C DIR` or `env --` has 180 s, and the operand of an
// option is no program. `env` reads the words of the value of `-S` as its own options and program.
#[test]
fn a_downloader_after_the_options_of_env_has_180_s() {
    let wrong: Vec<_> = [
        ("env -- npx some-acp", 180),
        ("env -i npx some-acp", 180),
        ("env - npx some-acp", 180),
        ("env -u HTTP_PROXY npx some-acp", 180),
        ("env -uHTTP_PROXY npx some-acp", 180),
        ("env -iu HTTP_PROXY npx some-acp", 180),
        ("env --unset HTTP_PROXY npx some-acp", 180),
        ("env --unset=HTTP_PROXY npx some-acp", 180),
        ("env -C /srv npx some-acp", 180),
        ("env -i FOO=1 npx some-acp", 180),
        ("env -u X env -i pnpm dlx some-acp", 180),
        ("env -a agent npx some-acp", 180),
        ("env --argv0 agent npx some-acp", 180),
        ("env -ia agent npx some-acp", 180),
        ("env -S 'npx some-acp'", 180),
        ("/usr/bin/env -S 'npx some-acp'", 180),
        ("env -S '-i npx some-acp'", 180),
        ("env -iS 'FOO=1 npx some-acp'", 180),
        ("env -S'npx some-acp'", 180),
        ("env '--split-string=npx some-acp'", 180),
        ("env --split-string 'npx some-acp'", 180),
        ("env -u npx some-acp", 10),
        ("env -a npx some-acp", 10),
        ("env -i codex-acp", 10),
        ("env -S codex-acp npx", 10),
    ]
    .into_iter()
    .filter(|(command, secs)| limit(command) != Duration::from_secs(*secs))
    .collect();
    assert!(wrong.is_empty(), "commands with the wrong limit: {wrong:?}");
}
