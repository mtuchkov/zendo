//! The programs of awk in a shell script: the first operand of each command `awk`, and the value
//! in single quotes of each variable that such an operand names, as `awk "$FUNCS"'…'` names
//! `FUNCS='…'`.

use super::shell;
use super::shell::Part;
use std::collections::BTreeMap;

/// A program of awk: the line of the script where its text starts, and the text.
#[derive(Debug, PartialEq)]
pub(super) struct Program {
    pub(super) line: usize,
    pub(super) code: String,
}

/// The words that can stand before the name of a command.
const PREFIXES: [&str; 11] = [
    "!", "if", "then", "else", "elif", "do", "while", "until", "exec", "command", "{",
];

/// The text of `parts` when it is plain text only.
fn plain(parts: &[Part]) -> Option<String> {
    parts
        .iter()
        .map(|p| match p {
            Part::Plain(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// The operand of the command `words` that is the program of awk, when the command is `awk`
/// after its assignments: the first word after the options and their values.
fn operand(words: &[Vec<Part>]) -> Option<&[Part]> {
    let prefix = |w: &Vec<Part>| {
        assignment(w).is_some() || plain(w).is_some_and(|t| PREFIXES.contains(&t.as_str()))
    };
    let mut rest = words.iter().skip_while(|w| prefix(w));
    rest.next().filter(|w| is_awk(w))?;
    while let Some(word) = rest.next() {
        match plain(word).as_deref() {
            Some("-F" | "-v" | "-f") => _ = rest.next(),
            _ if matches!(word.first(), Some(Part::Plain(t)) if t.starts_with('-')) => {}
            _ => return Some(word),
        }
    }
    None
}

/// True when the word `parts` runs awk: `awk`, or a variable whose name ends with `AWK`, as
/// `$AWK` or `"${MY_AWK}"`.
fn is_awk(parts: &[Part]) -> bool {
    let text: Option<String> = parts
        .iter()
        .map(|p| match p {
            Part::Plain(t) | Part::Double(t) => Some(t.as_str()),
            Part::Single(..) => None,
        })
        .collect();
    let Some(text) = text else {
        return false;
    };
    let name = text
        .strip_prefix('$')
        .map(|n| n.trim_start_matches('{').trim_end_matches('}'));
    let variable = |n: &str| {
        n.to_ascii_uppercase().ends_with("AWK")
            && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    };
    text == "awk" || name.is_some_and(variable)
}

/// The programs of the word `parts`: each run of strings in single quotes and plain text, joined
/// as the shell joins them (`'…'\''…'`); a string in double quotes, a variable, ends a run.
fn joined(parts: &[Part]) -> Vec<Program> {
    let runs = parts.split(|p| matches!(p, Part::Double(_)));
    runs.filter_map(|run| {
        let line = run.iter().find_map(|p| match p {
            Part::Single(_, line) => Some(*line),
            _ => None,
        })?;
        let code = run
            .iter()
            .map(|p| match p {
                Part::Plain(t) | Part::Single(t, _) => t.as_str(),
                Part::Double(_) => "",
            })
            .collect();
        Some(Program { line, code })
    })
    .collect()
}

/// The name and the value of the assignment `word`, as `NAME=value`.
fn assignment(word: &[Part]) -> Option<(String, &[Part])> {
    let Some(Part::Plain(head)) = word.first() else {
        return None;
    };
    let name = head.strip_suffix('=')?;
    let valid = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    valid.then(|| (name.to_string(), &word[1..]))
}

/// The names of the variables that `parts` expands outside single quotes, as `$X` or `${X}`.
fn named(parts: &[Part]) -> Vec<String> {
    let texts = parts.iter().filter_map(|p| match p {
        Part::Plain(text) | Part::Double(text) => Some(text.as_str()),
        Part::Single(..) => None,
    });
    texts
        .flat_map(|text| text.split('$').skip(1))
        .map(|after| {
            let after = after.strip_prefix('{').unwrap_or(after);
            let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
            after[..end.unwrap_or(after.len())].to_string()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The programs of awk of the shell script `text`, in the order of their lines.
pub(super) fn awk_programs(text: &str) -> Vec<Program> {
    let commands = shell::commands(text);
    let operands: Vec<&[Part]> = commands.iter().filter_map(|c| operand(c)).collect();
    let values: BTreeMap<String, &[Part]> = commands
        .iter()
        .flatten()
        .filter_map(|w| assignment(w))
        .collect();
    let mut names: Vec<String> = operands.iter().flat_map(|w| named(w)).collect();
    let mut k = 0;
    while let Some(name) = names.get(k) {
        let more = values.get(name).map(|v| named(v)).unwrap_or_default();
        names.extend(
            more.into_iter()
                .filter(|n| !names.contains(n))
                .collect::<Vec<_>>(),
        );
        k += 1;
    }
    let words = operands
        .into_iter()
        .chain(names.iter().filter_map(|n| values.get(n).copied()));
    let mut programs: Vec<Program> = words.flat_map(joined).collect();
    programs.sort_by_key(|p| p.line);
    programs.dedup();
    programs
}
