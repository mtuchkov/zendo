//! The time that the agent of the start of zendo has to answer before the status bar shows that it
//! does not answer: 10 s, the limit of the attention of the user (Nielsen 1993), and 180 s for a
//! command that downloads the agent before it starts it (ZENDO-2, CLAUDE-69).
use std::iter::Peekable;
use std::mem;
use std::str::Chars;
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

/// The command runs a program of `DOWNLOADERS`, by its name or its path, after `env` with its
/// options and the `NAME=value` words before it.
fn downloads_first(command: &str) -> bool {
    let words = shell_words(command);
    let mut before = Before::default();
    let mut words = words
        .iter()
        .map(String::as_str)
        .skip_while(|w| before.skips(w));
    let program = words.next().map(base_name).unwrap_or_default();
    let sub = words.next().unwrap_or_default();
    DOWNLOADERS.iter().any(|d| match d.split_once(' ') {
        Some((name, wants)) => name == program && wants == sub,
        None => *d == program,
    })
}

/// The words before the program: `env`, its options with their operands, and `NAME=value` words.
#[derive(Default)]
struct Before {
    /// The words come after `env`, before the end of its options.
    options: bool,
    /// The next word is the operand of an option of `env`.
    operand: bool,
}

impl Before {
    /// The word `word` comes before the program. The options of `env` end at `--` or at the first
    /// word that is no option, as `env` reads them.
    fn skips(&mut self, word: &str) -> bool {
        if mem::take(&mut self.operand) {
            return true;
        }
        if base_name(word) == "env" {
            self.options = true;
            return true;
        }
        if self.options && word.starts_with('-') {
            self.options = word != "--";
            self.operand = takes_operand(word);
            return true;
        }
        self.options = false;
        word.contains('=')
    }
}

/// The option `option` of `env` takes the next word as its operand: `-u`, `-C`, `-P` and `-S` at
/// the end of their word, also in a group of short options, and their long forms without `=`.
fn takes_operand(option: &str) -> bool {
    match option.strip_prefix("--") {
        Some(long) => matches!(long, "unset" | "chdir" | "split-string"),
        None => {
            let flags = &option[1..];
            flags
                .find(['u', 'C', 'P', 'S'])
                .is_some_and(|at| at + 1 == flags.len())
        }
    }
}

/// The name of the program of the word `word`, with no folder.
fn base_name(word: &str) -> &str {
    word.rsplit(['/', '\\']).next().unwrap_or(word)
}

/// The words of `command` as `shell_words::split` 1.1.1 gives them, which the runtime uses to start
/// the agent: a space, a tab or a new line parts the words, quotes group, a backslash escapes, a
/// backslash before a new line joins the lines, and a `#` at the start of a word starts a comment up
/// to the new line. Where the runtime cannot split the command, as with a quote that does not end,
/// it does not start the agent, and the words do not matter.
fn shell_words(command: &str) -> Vec<String> {
    let (mut words, mut word, mut quote) = (Vec::new(), None::<String>, None);
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some('\''), _) => word.get_or_insert_default().push(c),
            (Some(_), '\\') => escape_in_double_quotes(&mut chars, word.get_or_insert_default()),
            (Some(_), _) => word.get_or_insert_default().push(c),
            (None, '\\') => escape(&mut chars, &mut word),
            (None, '\'' | '"') => {
                word.get_or_insert_default();
                quote = Some(c);
            }
            (None, ' ' | '\t' | '\n') => words.extend(word.take()),
            (None, '#') if word.is_none() => {
                chars.by_ref().take_while(|n| *n != '\n').for_each(drop)
            }
            (None, _) => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    words
}

/// A backslash outside quotes: it keeps the next character, joins the lines before a new line, and
/// stays at the end of the command.
fn escape(chars: &mut Peekable<Chars>, word: &mut Option<String>) {
    match chars.next() {
        Some('\n') => {}
        next => word.get_or_insert_default().push(next.unwrap_or('\\')),
    }
}

/// A backslash in double quotes: it escapes only `$`, a backtick, `"` and `\`, joins the lines
/// before a new line, and stays before any other character.
fn escape_in_double_quotes(chars: &mut Peekable<Chars>, word: &mut String) {
    match chars.next_if(|n| matches!(n, '$' | '`' | '"' | '\\' | '\n')) {
        Some('\n') => {}
        Some(c) => word.push(c),
        None => word.push('\\'),
    }
}

#[cfg(test)]
#[path = "agent_limit_tests.rs"]
mod tests;
