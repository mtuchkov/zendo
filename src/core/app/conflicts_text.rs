//! The words of the question of a backup that waits, and whether two changes meet (WRITE-18,
//! WRITE-20 in part: the lines of the backup that the file does not have).
use super::{BTreeSet, LOST, Version, Waiting};

/// The words of the question of the backup of `name`.
pub(super) fn question(name: &str, waiting: &Waiting) -> String {
    let what = if waiting.ours {
        format!("{name} changed outside zendo where zendo changed it too. The file keeps the version from outside; {name}~~ keeps the text of zendo.")
    } else {
        format!("zendo found {name}~~ beside {name}: a second version of it, from before a write of zendo that did not end, or from a conflict of another zendo; either can hold a part.")
    };
    let file = match waiting.versions.as_ref().map(|v| &v.file) {
        Some(Version::Missing) => format!(" {name} is not there."),
        Some(Version::Bytes(_)) => format!(" {name} is not text."),
        _ => String::new(),
    };
    let (lines, all) = &waiting.lost;
    let more = match all.saturating_sub(lines.len()) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let lost = match lines.is_empty() {
        true => format!(" The file has each line of {name}~~."),
        false => format!(" Lines of {name}~~ that the file does not have: {}{more}.", lines.iter().map(|l| format!("«{l}»")).collect::<Vec<_>>().join(" ")),
    };
    format!("{what}{file}{lost} Which version stays? esc decides later.")
}

/// The chars of a lost line that the question shows at most: a paragraph is one line (S74-9).
const LINE: usize = 60;

/// The lines of `backup` with text that `file` does not have: the first ones, cut, and their
/// number.
pub(super) fn lost(file: &str, backup: &str) -> (Vec<String>, usize) {
    let has: BTreeSet<&str> = file.lines().collect();
    let lost: Vec<&str> = backup.lines().filter(|line| !line.trim().is_empty() && !has.contains(line)).collect();
    let cut = |line: &&str| match line.char_indices().nth(LINE) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_string(),
    };
    (lost.iter().take(LOST).map(cut).collect(), lost.len())
}

/// The text of zendo `mine` and the text from outside `theirs` meet: no merge by lines keeps
/// both (WRITE-18, `text::merge3`).
pub fn meet(base: &str, mine: &str, theirs: &str) -> bool {
    crate::text::merge3::merge3(base, mine, theirs).is_none()
}
