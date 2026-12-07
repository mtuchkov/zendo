//! The words of the question of a backup that waits, the changes of the backup that the file
//! loses (WRITE-20), and whether two changes meet (WRITE-18).
use super::{Version, Waiting};

/// The words of the question of the backup of `name`.
pub(super) fn question(name: &str, waiting: &Waiting) -> String {
    let what = if waiting.ours && waiting.after_choice {
        format!("The file {name} keeps the version that you chose; {name}~~ keeps the text of zendo, which that version does not have.")
    } else if waiting.ours {
        format!("{name} changed outside zendo where zendo changed it too. The file keeps the version from outside; {name}~~ keeps the text of zendo.")
    } else if waiting.changed {
        format!("{name}~~ changed since zendo wrote it: it is a second version of {name}.")
    } else {
        format!("zendo found {name}~~ beside {name}: a second version of it, from before a write of zendo that did not end, or from a conflict of another zendo; either can hold a part.")
    };
    let file = match waiting.versions.as_ref().map(|v| &v.file) {
        Some(Version::Missing) => format!(" {name} is not there."),
        Some(Version::Bytes(_)) => format!(" {name} is not text."),
        _ => String::new(),
    };
    let lost = match waiting.lost.len() {
        0 => format!(" The file has each line of {name}~~."),
        1 => format!(" 1 change of {name}~~ is lost with the version from outside:"),
        n => format!(" {n} changes of {name}~~ are lost with the version from outside:"),
    };
    let apart = if waiting.apart { " The text of zendo is in neither: zendo keeps it apart and asks about it next." } else { "" };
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
/// file has not, with the lines of the file in its place.
pub(super) fn lost(file: &str, backup: &str) -> Vec<Lost> {
    let (f, b): (Vec<&str>, Vec<&str>) = (file.lines().collect(), backup.lines().collect());
    let ops = similar::capture_diff_slices(similar::Algorithm::Patience, &f, &b);
    let owned = |lines: &[&str]| lines.iter().map(|l| l.to_string()).collect::<Vec<_>>();
    let changes = ops.into_iter().filter(|op| !matches!(op, similar::DiffOp::Equal { .. }) && !op.new_range().is_empty());
    changes.map(|op| Lost { at: op.new_range().start + 1, backup: owned(&b[op.new_range()]), file: owned(&f[op.old_range()]) }).collect()
}

/// One row of the list of the changes: the line of a change, a line that is lost, a line of the
/// file in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    At,
    Lost,
    File,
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

/// The text of zendo `mine` and the text from outside `theirs` meet: no merge by lines keeps
/// both (WRITE-18, `text::merge3`).
pub fn meet(base: &str, mine: &str, theirs: &str) -> bool {
    crate::text::merge3::merge3(base, mine, theirs).is_none()
}

/// The failure of a file and its backup with no text (WRITE-27).
pub(super) fn no_text_failure(name: &str) -> String {
    format!("{name} and {name}~~ hold no text that zendo can read: compare them in another editor, keep the right one as {name}, then delete {name}~~")
}

/// The name of a file for a message (FAIL-6).
pub(super) fn name(path: &std::path::Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
