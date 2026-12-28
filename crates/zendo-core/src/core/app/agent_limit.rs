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
const DOWNLOADERS: [&str; 10] = [
    "npx", "pnpx", "bunx", "uvx", "pnpm dlx", "yarn dlx", "npm exec", "npm x", "bun x", "pipx run",
];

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
    let words = shell_words(command);
    let mut words = words
        .iter()
        .map(String::as_str)
        .skip_while(|w| base_name(w) == "env" || w.contains('='));
    let program = words.next().map(base_name).unwrap_or_default();
    let sub = words.next().unwrap_or_default();
    DOWNLOADERS.iter().any(|d| match d.split_once(' ') {
        Some((name, wants)) => name == program && wants == sub,
        None => *d == program,
    })
}

/// The name of the program of the word `word`, with no folder.
fn base_name(word: &str) -> &str {
    word.rsplit(['/', '\\']).next().unwrap_or(word)
}

/// The words of `command` as a POSIX shell splits them, the same as the runtime that starts the
/// agent (`shell_words::split`): white space parts the words, quotes group, a backslash escapes.
fn shell_words(command: &str) -> Vec<String> {
    let (mut words, mut word, mut quote) = (Vec::new(), None::<String>, None);
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some('\''), _) => word.get_or_insert_default().push(c),
            // In double quotes a backslash escapes only `$`, a backtick, `"`, `\` and a new line.
            (Some(_), '\\') => {
                let kept = chars.next_if(|n| matches!(n, '$' | '`' | '"' | '\\' | '\n'));
                word.get_or_insert_default().push(kept.unwrap_or('\\'));
            }
            (Some(_), _) => word.get_or_insert_default().push(c),
            (None, '\\') => word.get_or_insert_default().extend(chars.next()),
            (None, '\'' | '"') => {
                word.get_or_insert_default();
                quote = Some(c);
            }
            (None, _) if c.is_whitespace() => words.extend(word.take()),
            (None, _) => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    words
}

#[cfg(test)]
#[path = "agent_limit_tests.rs"]
mod tests;
