//! The reader of `.envrc` (docs/zendo/envrc.md): zendo takes the variable lines at the top of the
//! file itself, and runs nothing.

use std::collections::BTreeMap;
use std::path::Path;

/// The variables that the shell sets itself: their values in the environment of zendo are not the
/// values in a shell that runs the file, so a `$NAME` of one needs the shell (ENV-8).
const OF_THE_SHELL: [&str; 20] = [
    "UID", "EUID", "PPID", "RANDOM", "SRANDOM", "SECONDS", "LINENO", "HOSTNAME", "HOSTTYPE", "OSTYPE", "MACHTYPE", "SHLVL", "OLDPWD", "IFS", "OPTIND", "OPTARG", "REPLY", "GROUPS", "EPOCHSECONDS",
    "EPOCHREALTIME",
];

/// The variables at the top of `.envrc`, and the number, from 1, of the line where zendo stopped:
/// the first line that is not empty, no comment and no variable line (ENV-4, ENV-9). zendo runs
/// nothing: `env` gives a variable of the environment of zendo for `$NAME` (ENV-8).
pub fn read_envrc(text: &str, env: &dyn Fn(&str) -> Option<String>, home: &Path) -> (BTreeMap<String, String>, Option<usize>) {
    let mut vars = BTreeMap::new();
    for (n, line) in text.lines().enumerate().map(|(n, l)| (n + 1, l.trim())) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let shell = |k: &str| OF_THE_SHELL.contains(&k) || k.starts_with("BASH") || k == "_";
        let get = |k: &str| (!shell(k)).then(|| vars.get(k).cloned().or_else(|| env(k)).unwrap_or_default());
        match variable(line, &get, home) {
            Some((k, v)) => drop(vars.insert(k, v)),
            None => return (vars, Some(n)),
        }
    }
    (vars, None)
}

/// The message about the line of `.envrc` where zendo stopped, if there is one (ENV-7).
pub(super) fn stopped_problem(path: &Path, stopped: Option<usize>) -> Option<String> {
    stopped.map(|n| format!("{}: zendo stopped at line {n}: it reads the `NAME=value` lines above the first other line", path.display()))
}

/// The line without the word `export` before a variable.
fn unexported(line: &str) -> &str {
    line.strip_prefix("export").filter(|r| r.starts_with([' ', '\t'])).map_or(line, str::trim_start)
}

/// `export NAME=value` or `NAME=value`, with nothing after the value but a comment. `get` gives
/// the value of a variable for `$NAME`: None for a variable that zendo does not know.
fn variable(line: &str, get: &dyn Fn(&str) -> Option<String>, home: &Path) -> Option<(String, String)> {
    let (name, rest) = unexported(line).split_once('=')?;
    is_name(name).then_some(())?;
    let (value, tail) = value(rest, get, home)?;
    let comment = tail.trim_start();
    let ends = tail.is_empty() || (comment.len() < tail.len() && (comment.is_empty() || comment.starts_with('#')));
    ends.then(|| (name.to_string(), value))
}

fn is_name(name: &str) -> bool {
    let first = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    first && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The value at the start of `rest` and the text after it: a text in single quotes as it is, a
/// text in double quotes or a word without a char of the shell with its `$NAME` (ENV-8).
fn value<'a>(rest: &'a str, get: &dyn Fn(&str) -> Option<String>, home: &Path) -> Option<(String, &'a str)> {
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
    let (word, tail) = rest.split_at(rest.find(char::is_whitespace).unwrap_or(rest.len()));
    // A brace outside `${NAME}` makes the shell write the word several times.
    let plain = !braces(word) && !word.contains(|c| "'\"`;|&()<>\\".contains(c));
    // `~` is the `HOME` of the file, when the file sets one.
    let home = get("HOME").filter(|h| !h.is_empty()).map_or_else(|| home.to_path_buf(), std::path::PathBuf::from);
    plain.then(|| tilde(word, &home)).flatten().and_then(|w| expand(&w, get, false)).map(|v| (v, tail))
}

/// The word has a brace outside a `${NAME}`.
fn braces(word: &str) -> bool {
    let mut rest = word;
    while let Some(i) = rest.find(['{', '}']) {
        let closed = rest[..i].ends_with('$').then(|| rest[i..].find('}')).flatten();
        match closed.filter(|_| rest[i..].starts_with('{')) {
            Some(end) => rest = &rest[i + end + 1..],
            None => return true,
        }
    }
    false
}

/// `~` and `~/…` at the start of a word and after a `:`, as the shell reads an assignment. None
/// for `~name`, which needs the shell.
fn tilde(word: &str, home: &Path) -> Option<String> {
    let home = home.display().to_string();
    let part = |p: &str| match p.strip_prefix('~') {
        None => Some(p.to_string()),
        Some(r) if r.is_empty() || r.starts_with('/') => Some(format!("{home}{r}")),
        Some(_) => None,
    };
    word.split(':').map(part).collect::<Option<Vec<_>>>().map(|parts| parts.join(":"))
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
        None => rest.split_at(rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())),
    };
    is_name(name).then(|| get(name)).flatten().map(|value| (value, after))
}

#[cfg(test)]
#[path = "envrc_tests.rs"]
mod tests;
