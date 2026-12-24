//! The question of the consent to the repository file (docs/zendo/repo-consent.md): zendo asks
//! about a `zendo.toml` whose content has no answer of the user, and keeps the answer.

use super::consent_save::{Answer, save};
use super::parts::{Origin, used_in};
use super::read::read_raw;
use super::repo_file::{FILE, RepoFile, bytes_of, hash};
use super::trust::{Owner, Terminal};

/// Ask in `terminal` whether to use the repository file of `repo`, and keep the answer: `y` puts the
/// hash of the content among the answers of the run and keeps a record; `never` keeps a record
/// `never`; any other answer goes on without the file (REPO-5). A command that does not save, as
/// `zendo doctor` without `--fix`, or a record that zendo cannot write, keeps the answer for this run
/// only (REPO-14, CMD-14). Without a terminal, the run goes on without the file: the text that zendo
/// says about it (REPO-11).
pub(super) fn settle(
    who: &Owner,
    repo: &mut RepoFile,
    terminal: Option<&mut Terminal>,
    saves: bool,
) -> Option<String> {
    let path = repo.path();
    let bytes = match bytes_of(who.locks, &path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return None,
        Err(e) => return Some(e),
    };
    let Some(t) = terminal else {
        return Some(format!(
            "{} has no answer of yours for its content, and zendo has no terminal to ask in: zendo goes on without it. To use it, start zendo there in a terminal and answer y",
            path.display()
        ));
    };
    // A config that a second zendo holds: its records are not known, so it is named first (A3R-32).
    if let Some(line) = super::settings_read::tell_held(who.locks, who.config) {
        let _ = writeln!(t.out, "zendo: {line}");
    }
    let hash = hash(&bytes);
    let answer = ask(repo, &sets(&bytes), t);
    if answer == "y" {
        repo.allowed.push(hash.clone());
    }
    let keep =
        matches!(answer.as_str(), "y" | "never").then(|| keep(who, repo, &hash, &answer, saves));
    if let Some(Err(e)) = keep {
        let _ = writeln!(t.out, "zendo: {e}: the answer counts for this run only");
    }
    None
}

/// What the file `bytes` sets: the settings that zendo uses from a repository file, in the order of
/// their lines, and the number of the others, whose names the question does not show (REPO-8).
fn sets(bytes: &[u8]) -> String {
    let raw = read_raw(&String::from_utf8_lossy(bytes));
    let (mut used, other): (Vec<(usize, &String)>, Vec<_>) = raw
        .all
        .keys()
        .map(|k| (raw.at.get(k).copied().unwrap_or(usize::MAX), k))
        .partition(|(_, k)| used_in(Origin::Repo, k));
    used.sort();
    let names = used
        .iter()
        .map(|(_, k)| k.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let other = match other.len() {
        0 => String::new(),
        1 => "1 setting that zendo does not use".into(),
        n => format!("{n} settings that zendo does not use"),
    };
    match (names.is_empty(), other.is_empty()) {
        (true, true) => "nothing".into(),
        (false, true) => names,
        (true, false) => other,
        (false, false) => format!("{names}, and {other}"),
    }
}

/// `text` with each control char as its escape: a text of a repository does not act on the terminal.
fn plain(text: &str) -> String {
    // Control chars and the format chars that turn or hide text, as a right-to-left override.
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
    };
    text.chars()
        .map(|c| {
            if hidden(c) {
                format!("\\u{{{:x}}}", u32::from(c))
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// The question (REPO-5): `y`, `never`, or any other answer, lowercase.
fn ask(repo: &RepoFile, sets: &str, t: &mut Terminal) -> String {
    let _ = write!(
        t.out,
        "{FILE} of {} sets {}. Use these settings? [y/n/never] ",
        plain(&repo.root.display().to_string()),
        plain(sets)
    );
    let _ = t.out.flush();
    let mut answer = String::new();
    let _ = t.input.read_line(&mut answer);
    match answer.trim().to_lowercase().as_str() {
        "y" | "yes" => "y".into(),
        other => other.to_string(),
    }
}

/// Keep the record of `answer` for the content `hash` in the config of `who` (REPO-5, REPO-14).
fn keep(who: &Owner, repo: &RepoFile, hash: &str, answer: &str, saves: bool) -> Result<(), String> {
    let user = who.user.filter(|u| !u.is_empty());
    match user {
        _ if !saves => Err("zendo doctor writes no file".into()),
        // No wait for the lock of a config that a second zendo holds (A3R-32).
        Some(user) => super::refuse_unread(who.locks, who.config).and_then(|()| {
            save(
                who.locks,
                who.config,
                &Answer {
                    dir: &repo.root,
                    home: &repo.home,
                    hash,
                    user,
                    answer,
                },
            )
        }),
        None => Err("zendo does not know the user (USER or HOME is not set)".into()),
    }
}

#[cfg(test)]
#[path = "consent_ask_tests.rs"]
mod tests;
