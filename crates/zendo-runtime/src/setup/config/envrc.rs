//! The reader of `.envrc` (docs/zendo/envrc.md): zendo takes the variable lines at the top of the
//! file itself, and runs nothing.

use std::collections::BTreeMap;
use std::path::Path;

/// The variables that the shell sets or reads itself: their values in the environment of zendo
/// are not the values in a shell that runs the file, and the shell can refuse or change a new
/// value. So a line that sets or uses one needs the shell (ENV-8).
const OF_THE_SHELL: [&str; 31] = [
    "UID",
    "EUID",
    "PPID",
    "RANDOM",
    "SRANDOM",
    "SECONDS",
    "LINENO",
    "HOSTNAME",
    "HOSTTYPE",
    "OSTYPE",
    "MACHTYPE",
    "SHLVL",
    "OLDPWD",
    "IFS",
    "OPTIND",
    "OPTARG",
    "OPTERR",
    "REPLY",
    "GROUPS",
    "EPOCHSECONDS",
    "EPOCHREALTIME",
    "SHELLOPTS",
    "DIRSTACK",
    "HISTCMD",
    "PIPESTATUS",
    "FUNCNAME",
    "POSIXLY_CORRECT",
    "MAILCHECK",
    "PS1",
    "PS2",
    "PS4",
];
/// The variables that the shell gives a value of its own when the environment has none.
const DEFAULTED: [&str; 3] = ["PATH", "TERM", "SHELL"];

fn of_the_shell(name: &str) -> bool {
    OF_THE_SHELL.contains(&name)
        || name.starts_with("BASH")
        || name.starts_with("COMP_")
        || name == "_"
}

/// The variables at the top of `.envrc`, and the number, from 1, of the line where zendo stopped:
/// the first line that is not empty, no comment and no variable line (ENV-4, ENV-9). zendo runs
/// nothing: `env` gives a variable of the environment of zendo for `$NAME` (ENV-8).
pub fn read_envrc(
    text: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> (BTreeMap<String, String>, Option<usize>) {
    let mut vars = BTreeMap::new();
    // Only a space and a tab are blanks for the shell, and a line ends only with a line feed.
    for (n, line) in text
        .split('\n')
        .enumerate()
        .map(|(n, l)| (n + 1, l.trim_matches(BLANK)))
    {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let get = |k: &str| match vars.get(k).cloned().or_else(|| env(k)) {
            _ if of_the_shell(k) => None,
            None if DEFAULTED.contains(&k) => None,
            // A value that is no text: the caller gives the mark in its place.
            Some(v) if v.contains(LOST) => None,
            value => Some(value.unwrap_or_default()),
        };
        // `~` is the `HOME` of the shell: of a line above, else of the environment.
        let home = vars
            .get("HOME")
            .cloned()
            .or_else(|| env("HOME"))
            .filter(|h| !h.contains(LOST));
        // A control char, as a carriage return, is a part of the value for the shell.
        let plain = !line.contains(|c: char| c.is_control() && c != '\t');
        match plain
            .then(|| variable(line, &get, home.as_deref()))
            .flatten()
        {
            Some((k, v)) => drop(vars.insert(k, v)),
            None => return (vars, Some(n)),
        }
    }
    (vars, None)
}

const BLANK: [char; 2] = [' ', '\t'];
/// The mark of a value of the environment that is no text: a char that no value can hold.
pub(super) const LOST: char = '\0';

/// The message about the line of `.envrc` where zendo stopped, if there is one (ENV-7).
pub(super) fn stopped_problem(path: &Path, stopped: Option<usize>) -> Option<String> {
    stopped.map(|n| format!("{}: zendo stopped at line {n}: it reads the `NAME=value` lines above the first other line", path.display()))
}

/// The line without the word `export` before a variable.
fn unexported(line: &str) -> &str {
    line.strip_prefix("export")
        .filter(|r| r.starts_with(BLANK))
        .map_or(line, |r| r.trim_start_matches(BLANK))
}

/// `export NAME=value` or `NAME=value`, with nothing after the value but a comment. `get` gives
/// the value of a variable for `$NAME`: None for a variable that zendo does not know.
fn variable(
    line: &str,
    get: &dyn Fn(&str) -> Option<String>,
    home: Option<&str>,
) -> Option<(String, String)> {
    let (name, rest) = unexported(line).split_once('=')?;
    (is_name(name) && !of_the_shell(name)).then_some(())?;
    let (value, tail) = value(rest, get, home)?;
    let comment = tail.trim_start_matches(BLANK);
    let ends = tail.is_empty()
        || (comment.len() < tail.len() && (comment.is_empty() || comment.starts_with('#')));
    ends.then(|| (name.to_string(), value))
}

fn is_name(name: &str) -> bool {
    let first = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    first && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The value at the start of `rest` and the text after it: a text in single quotes as it is, a
/// text in double quotes or a word without a char of the shell with its `$NAME` (ENV-8).
fn value<'a>(
    rest: &'a str,
    get: &dyn Fn(&str) -> Option<String>,
    home: Option<&str>,
) -> Option<(String, &'a str)> {
    if let Some(inner) = rest.strip_prefix('\'') {
        let end = inner.find('\'')?;
        return Some((inner[..end].to_string(), &inner[end + 1..]));
    }
    if let Some(inner) = rest.strip_prefix('"') {
        let mut escaped = false;
        let closes = |&(_, c): &(usize, char)| {
            let end = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            end
        };
        let end = inner.char_indices().find(closes)?.0;
        return Some((expand(&inner[..end], get, true)?, &inner[end + 1..]));
    }
    let (word, tail) = rest.split_at(rest.find(BLANK).unwrap_or(rest.len()));
    // A brace outside `${NAME}` makes the shell write the word several times.
    let plain = !braces(word) && !word.contains(|c| "'\"`;|&()<>\\".contains(c));
    plain
        .then(|| word_value(word, get, home))
        .flatten()
        .map(|v| (v, tail))
}

/// The value of a word without quotes: `~` and `~/…` at its start and after a `:` are the home
/// folder, as the shell reads an assignment, and the `$NAME` of the rest get their values. The
/// shell does not read the home folder again, so a `$` in it stays. None for `~name`, and for
/// `~` without a `HOME`: both need the shell.
fn word_value(
    word: &str,
    get: &dyn Fn(&str) -> Option<String>,
    home: Option<&str>,
) -> Option<String> {
    let part = |p: &str| match p.strip_prefix('~') {
        None => expand(p, get, false),
        Some(r) if r.is_empty() || r.starts_with('/') => {
            Some(format!("{}{}", home?, expand(r, get, false)?))
        }
        Some(_) => None,
    };
    word.split(':')
        .map(part)
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join(":"))
}

/// The word has a brace outside a `${NAME}`.
fn braces(word: &str) -> bool {
    let mut rest = word;
    while let Some(i) = rest.find(['{', '}']) {
        let closed = rest[..i]
            .ends_with('$')
            .then(|| rest[i..].find('}'))
            .flatten();
        match closed.filter(|_| rest[i..].starts_with('{')) {
            Some(end) => rest = &rest[i + end + 1..],
            None => return true,
        }
    }
    false
}

/// `text` with the values of its `$NAME` and `${NAME}`; None when it needs a shell. `quoted`: the
/// text stood in double quotes, where `\` takes the special meaning from the next char.
fn expand(text: &str, get: &dyn Fn(&str) -> Option<String>, quoted: bool) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match (c, rest.chars().next()) {
            ('`', _) => return None,
            ('\\', Some(n)) if quoted && "\"\\$`".contains(n) => {
                out.push(n);
                rest = &rest[1..];
            }
            ('$', Some(_)) => {
                let (value, after) = reference(rest, get)?;
                out.push_str(&value);
                rest = after;
            }
            _ => out.push(c),
        }
    }
    Some(out)
}

/// The value of the variable whose name starts `rest`, the text after a `$`, and the text after
/// the name. None for what is no plain name: `$(…)`, `${NAME:-x}`, `$1`, and for a variable that
/// the shell sets itself.
fn reference<'a>(rest: &'a str, get: &dyn Fn(&str) -> Option<String>) -> Option<(String, &'a str)> {
    let (name, after) = match rest.strip_prefix('{') {
        Some(braced) => braced.split_once('}')?,
        None => rest.split_at(
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len()),
        ),
    };
    is_name(name)
        .then(|| get(name))
        .flatten()
        .map(|value| (value, after))
}

#[cfg(test)]
#[path = "envrc_tests.rs"]
mod tests;
