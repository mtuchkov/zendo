//! The words of the question of a backup that waits, and whether two changes meet (WRITE-18,
//! WRITE-20 in part: the lines of the backup that the file does not have).
use super::{BTreeSet, LOST, Version, Waiting};

/// The words of the question of the backup of `name`.
pub(super) fn question(name: &str, waiting: &Waiting) -> String {
    let what = if waiting.ours {
        format!("{name} changed outside zendo where zendo changed it too. The file keeps the version from outside; {name}~~ keeps the text of zendo.")
    } else {
        format!("A write of zendo to {name} did not end. {name}~~ holds the text from before the write; the file can hold a part of the new one.")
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

/// The lines of `backup` with text that `file` does not have: the first ones, and their number.
pub(super) fn lost(file: &str, backup: &str) -> (Vec<String>, usize) {
    let has: BTreeSet<&str> = file.lines().collect();
    let lost: Vec<&str> = backup.lines().filter(|line| !line.trim().is_empty() && !has.contains(line)).collect();
    (lost.iter().take(LOST).map(|line| line.to_string()).collect(), lost.len())
}

/// The text of zendo `mine` and the text from outside `theirs` change one line of `base`, the
/// text that both come from: OT could not put them together safely (WRITE-18). Two changes to
/// the same text do not meet, and neither do two new lines at one place: both stay.
pub fn meet(base: &str, mine: &str, theirs: &str) -> bool {
    match (place(base, mine), place(base, theirs)) {
        (Some(Place::Between(_)), Some(Place::Between(_))) => false,
        (Some(a), Some(b)) => mine != theirs && a.from() <= b.to() && b.from() <= a.to(),
        _ => false,
    }
}

/// Where a change is in its base, in halves of lines: the line `k` is `2k + 1`, and the place
/// between the lines `k` and `k + 1` is `2k + 2`.
#[derive(Clone, Copy)]
enum Place {
    /// New lines between two lines, and nothing else.
    Between(usize),
    Lines(usize, usize),
}

impl Place {
    fn from(self) -> usize {
        match self {
            Place::Between(at) | Place::Lines(at, _) => at,
        }
    }

    fn to(self) -> usize {
        match self {
            Place::Between(at) | Place::Lines(_, at) => at,
        }
    }
}

/// The place of the change from `base` to `text`; none for no change. The change is the chars
/// between the longest same start and the longest same end.
fn place(base: &str, text: &str) -> Option<Place> {
    let (b, t): (Vec<char>, Vec<char>) = (base.chars().collect(), text.chars().collect());
    let start = b.iter().zip(&t).take_while(|(x, y)| x == y).count();
    let most = b.len().min(t.len()) - start;
    let same_end = b.iter().rev().zip(t.iter().rev()).take(most).take_while(|(x, y)| x == y).count();
    let (end, new) = (b.len() - same_end, &t[start..t.len() - same_end]);
    let line = |at: usize| 2 * b[..at].iter().filter(|c| **c == '\n').count() + 1;
    let at_start = start == 0 || b[start - 1] == '\n';
    let at_end = start == b.len() || b[start] == '\n';
    Some(match (end == start, new.first(), new.last()) {
        _ if b == t => return None,
        (true, _, Some('\n')) if at_start => Place::Between(line(start) - 1),
        (true, Some('\n'), _) if at_end => Place::Between(line(start) + 1),
        (true, ..) => Place::Lines(line(start), line(start)),
        _ => Place::Lines(line(start), line(end - 1)),
    })
}
