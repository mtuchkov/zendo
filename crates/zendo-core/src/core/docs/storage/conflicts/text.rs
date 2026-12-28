//! The words of the question of a backup that waits, and the changes of the backup that the file
//! loses (WRITE-20).
use super::{Version, Waiting};
pub use crate::core::shared::backup::LostRow as Row;
use std::path::Path;

/// The words of the question of the backup of `name`.
pub(super) fn question(name: &str, waiting: &Waiting) -> String {
    let large = waiting.versions.as_ref().is_some_and(|v| {
        matches!(v.backup, Version::Large { .. }) || matches!(v.file, Version::Large { .. })
    });
    let what = if waiting.ours && waiting.after_choice {
        format!(
            "The file {name} keeps the version that you chose; {name}~~ keeps the text of zendo, which that version does not have."
        )
    } else if waiting.ours && large {
        // A large document: the save kept the edits beside a change from outside that it could
        // not save them over, an append too (DOC-38, DOC-43).
        format!(
            "{name} changed outside zendo while zendo had edits that it could not save over that change. The file keeps the version from outside; {name}~~ keeps the text of zendo."
        )
    } else if waiting.ours {
        format!(
            "{name} changed outside zendo where zendo changed it too. The file keeps the version from outside; {name}~~ keeps the text of zendo."
        )
    } else if waiting.changed {
        format!("{name}~~ changed since zendo wrote it: it is a second version of {name}.")
    } else {
        format!(
            "zendo found {name}~~ beside {name}: a second version of it, from before a write of zendo that did not end, or from a conflict of another zendo; either can hold a part."
        )
    };
    let file = match waiting.versions.as_ref().map(|v| &v.file) {
        Some(Version::Missing) => format!(" {name} is not there."),
        Some(Version::Bytes(_)) => format!(" {name} is not text."),
        Some(Version::Large { len, .. }) => {
            format!(" {name} has {len} bytes: zendo does not show its changes here.")
        }
        _ => String::new(),
    };
    let lost = match waiting.lost.len() {
        // A large version is not compared on the loop: its size tells it (A6W-110).
        _ if large => String::new(),
        0 => format!(" The file has each line of {name}~~ that is not empty."),
        1 => format!(" 1 change of {name}~~ is lost with the version from outside:"),
        n => format!(" {n} changes of {name}~~ are lost with the version from outside:"),
    };
    let apart = if waiting.apart {
        " The text of zendo is in neither: zendo keeps it apart and asks about it next."
    } else {
        ""
    };
    format!("{what}{file}{apart} Which version stays? esc decides later.{lost}")
}

/// A change of the backup that the file loses (WRITE-20): the lines of the backup from its line
/// `at`, from 1, and the lines of the file in their place.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lost {
    pub at: usize,
    pub backup: Vec<String>,
    pub file: Vec<String>,
}

/// The changes of `backup` that `file` does not have: each run of lines of the backup that the
/// file has not, with the lines of the file in its place. Blank lines are no change (S77-7), and a
/// run of as many lines on both sides is a change for each line, so that each lost line has its
/// own line of the file in its place (S77-6).
pub(super) fn lost(file: &str, backup: &str) -> Vec<Lost> {
    let with_text = |text: &str| -> Vec<(usize, String)> {
        text.lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .map(|(i, line)| (i, line.to_string()))
            .collect()
    };
    let (f, b) = (with_text(file), with_text(backup));
    let texts = |lines: &[(usize, String)]| {
        lines
            .iter()
            .map(|(_, line)| line.clone())
            .collect::<Vec<_>>()
    };
    let ops = similar::capture_diff_slices(similar::Algorithm::Patience, &texts(&f), &texts(&b));
    let changes = ops
        .into_iter()
        .filter(|op| !matches!(op, similar::DiffOp::Equal { .. }) && !op.new_range().is_empty());
    let pairs = changes.flat_map(|op| {
        let (old, new) = (op.old_range(), op.new_range());
        if old.len() == new.len() {
            old.zip(new).map(|(o, n)| (o..o + 1, n..n + 1)).collect()
        } else {
            vec![(old, new)]
        }
    });
    pairs
        .map(|(old, new)| Lost {
            at: b[new.start].0 + 1,
            backup: texts(&b[new]),
            file: texts(&f[old]),
        })
        .collect()
}

/// The rows of the list of the changes `lost`.
pub fn rows(lost: &[Lost]) -> Vec<(Row, String)> {
    let mut out = Vec::new();
    for l in lost {
        out.push((Row::At, format!("line {}", l.at)));
        out.extend(l.backup.iter().map(|line| (Row::Lost, format!("− {line}"))));
        out.extend(l.file.iter().map(|line| (Row::File, format!("+ {line}"))));
    }
    out
}

/// The failure of a file and its backup with no text (WRITE-27).
pub(super) fn no_text_failure(name: &str) -> String {
    format!(
        "{name} and {name}~~ hold no text that zendo can read: compare them in another editor, keep the right one as {name}, then delete {name}~~"
    )
}

/// The name of a file for a message (FAIL-6).
pub(super) fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
