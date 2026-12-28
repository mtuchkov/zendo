//! The time that the agent of the start of zendo has to answer before the status bar shows that it
//! does not answer: 10 s, the limit of the attention of the user (Nielsen 1993), and 180 s for a
//! command that downloads the agent before it starts it (ZENDO-2, CLAUDE-69).
use std::iter::Peekable;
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
    let words = from_program(command);
    let program = words.first().map_or("", |w| base_name(w));
    let sub = words.get(1).map_or("", String::as_str);
    DOWNLOADERS.iter().any(|d| match d.split_once(' ') {
        Some((name, wants)) => name == program && wants == sub,
        None => *d == program,
    })
}

/// The words of `command` from its program on: past `env`, its options with their operands, the
/// words of the value of `-S` read in their place, and the `NAME=value` words.
fn from_program(command: &str) -> Vec<String> {
    let mut rest: Vec<String> = shell_words(command).into_iter().rev().collect();
    let mut before = Before::default();
    while let Some(word) = rest.pop() {
        match before.read(&word) {
            Word::Skip => {}
            Word::Split(value) => rest.extend(shell_words(value).into_iter().rev()),
            Word::Program => {
                rest.push(word);
                break;
            }
        }
    }
    rest.reverse();
    rest
}

/// What a word of the command is to `env`.
enum Word<'w> {
    /// A word before the program: `env`, an option, an operand or a `NAME=value` word.
    Skip,
    /// The value of `-S`, whose words `env` reads in its place.
    Split(&'w str),
    /// The program.
    Program,
}

/// The operand that the next word is.
#[derive(Clone, Copy)]
enum Operand {
    /// The value of an option, such as the name of `-u NAME`.
    Value,
    /// The value of `-S`.
    Split,
}

/// The state of the words before the program.
#[derive(Default)]
struct Before {
    /// The words come after `env`, before the end of its options.
    options: bool,
    /// The next word is the operand of an option of `env`.
    operand: Option<Operand>,
}

impl Before {
    /// What the word `word` is. The options of `env` end at `--` or at the first word that is no
    /// option, as `env` reads them.
    fn read<'w>(&mut self, word: &'w str) -> Word<'w> {
        match self.operand.take() {
            Some(Operand::Value) => return Word::Skip,
            Some(Operand::Split) => return Word::Split(word),
            None => {}
        }
        if base_name(word) == "env" {
            self.options = true;
            return Word::Skip;
        }
        if self.options && word.starts_with('-') {
            self.options = word != "--";
            return self.option(word);
        }
        self.options = false;
        if word.contains('=') {
            Word::Skip
        } else {
            Word::Program
        }
    }

    /// The option `option` of `env`, with the options of GNU coreutils 9.5 and `-P` of BSD that
    /// take an operand: `-u`, `-C`, `-P`, `-a` and `-S`, with the operand in the same word or in the
    /// next, also at the end of a group of short options, and their long forms.
    fn option<'w>(&mut self, option: &'w str) -> Word<'w> {
        let (name, value) = match option.strip_prefix("--") {
            Some(long) => long
                .split_once('=')
                .map_or((long, None), |(n, v)| (n, Some(v))),
            None => {
                let flags = &option[1..];
                match flags.find(['u', 'C', 'P', 'a', 'S']) {
                    Some(at) => (
                        &flags[at..=at],
                        Some(&flags[at + 1..]).filter(|v| !v.is_empty()),
                    ),
                    None => return Word::Skip,
                }
            }
        };
        let split = matches!(name, "S" | "split-string");
        match value {
            Some(value) if split => Word::Split(value),
            Some(_) => Word::Skip,
            None if split => self.expect(Operand::Split),
            None if matches!(name, "u" | "C" | "P" | "a" | "unset" | "chdir" | "argv0") => {
                self.expect(Operand::Value)
            }
            None => Word::Skip,
        }
    }

    /// The next word is the operand `operand`.
    fn expect(&mut self, operand: Operand) -> Word<'static> {
        self.operand = Some(operand);
        Word::Skip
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
