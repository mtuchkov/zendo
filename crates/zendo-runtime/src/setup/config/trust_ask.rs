//! The question about the trust of a folder (docs/zendo/trust.md): zendo asks it in a terminal and
//! saves the answer, and where it cannot ask, it says how to trust the folder (TRUST-2, TRUST-6).

use super::trust::{Owner, Terminal};
use std::io::{BufRead, Write};
use std::path::PathBuf;

/// Ask about `missing` and save the answer `y`; an error for any other answer (TRUST-4). zendo
/// does not save the answer of a command that does not
/// save (CMD-14), and not for the home folder or a folder above it, which hold the other folders
/// of the user (TRUST-5); then the answer counts for this run (TRUST-8).
pub(super) fn settle(
    who: Owner,
    missing: &[PathBuf],
    t: &mut Terminal,
    saves: bool,
) -> Result<(), String> {
    // A config that a second zendo holds: its trust records are not known, so it is named first (A3R-32).
    if let Some(line) = super::settings_read::tell_held(who.locks, who.config) {
        let _ = writeln!(t.out, "zendo: {line}");
    }
    if !ask(missing, t.input, t.out) {
        return Err(format!("{}, so zendo did not start", not_trusted(missing)));
    }
    let (wide, kept): (Vec<PathBuf>, Vec<PathBuf>) = missing
        .iter()
        .cloned()
        .partition(|f| who.home.is_some_and(|home| home.starts_with(f)));
    let saved = match who.user.filter(|u| !u.is_empty()) {
        _ if !saves => Err("zendo doctor writes no file".to_string()),
        // No wait for the lock of a config that a second zendo holds (A3R-32).
        Some(user) => super::refuse_unread(who.locks, who.config)
            .and_then(|()| super::trust_save::save(who.locks, who.config, &kept, user)),
        None => Err("zendo does not know the user (USER or HOME is not set)".to_string()),
    };
    let said = saved
        .err()
        .map(|e| format!("{e}: the answer counts for this run only"));
    let wide = wide.iter().map(|f| format!("{} holds your home folder: zendo does not save its trust, and asks again at the next start", f.display()));
    for line in said.into_iter().chain(wide) {
        let _ = writeln!(t.out, "zendo: {line}");
    }
    Ok(())
}

fn names(folders: &[PathBuf]) -> String {
    folders
        .iter()
        .map(|f| f.display().to_string())
        .collect::<Vec<_>>()
        .join(" and ")
}

/// `A is not trusted`, `A and B are not trusted`.
pub(super) fn not_trusted(folders: &[PathBuf]) -> String {
    format!(
        "{} {} not trusted",
        names(folders),
        if folders.len() == 1 { "is" } else { "are" }
    )
}

/// The question about `folders` (TRUST-2): true only for the answer `y`.
fn ask(folders: &[PathBuf], input: &mut dyn BufRead, out: &mut dyn Write) -> bool {
    let (this, it) = if folders.len() == 1 {
        ("this folder", "it")
    } else {
        ("these folders", "them")
    };
    let text = format!(
        "zendo: do you trust the files in {}?\n  zendo gives the variables of its .envrc to the agents and the terminals, and starts agents in\n  {this}. Both can run code of the folder.\n  Trust {this} and the folders in {it}? [y/N] ",
        names(folders)
    );
    let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    let mut answer = String::new();
    input.read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_lowercase().as_str(), "y" | "yes")
}

/// `text` after the line of the config that a second zendo holds, when this run read no whole text
/// of it: the config may trust the folder (A3R-42).
pub(super) fn held_first(who: &Owner, text: String) -> String {
    match super::settings_read::held_line(who.locks, who.config) {
        Some(line) => format!("{line}\n{text}"),
        None => text,
    }
}

/// What zendo says where it cannot ask: the folder, and the two ways to trust it (TRUST-6).
pub(super) fn how_to_trust(folders: &[PathBuf]) -> String {
    format!(
        "{}: zendo does not read the .envrc and starts no agent there. To trust a folder, start zendo there in a terminal and answer the question, or add a record with the folder and your user name to trusted_dirs of {}",
        not_trusted(folders),
        super::config_path().display()
    )
}
