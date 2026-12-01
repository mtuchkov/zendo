//! The number of lines of each setting of a config file (docs/zendo/cli/cli.md, CMD-17, CMD-19):
//! zendo reads and writes a file with an error setting by setting, and a list, a table in braces or
//! a text can go over several lines.

use super::scan::{Long, Scan, ends, ends_well};

/// The most lines of one setting: a setting that does not close in them is read as a typo of its
/// first line, so the reading of a file with many typos stays fast.
const LONGEST: usize = 200;

/// The number of lines of the setting that starts at each line, for the table headers `is`: more
/// than one for a list, a table in braces or a text over several lines that closes before the next
/// header. A setting that a typo leaves open has one line, and the next line starts a setting.
pub(super) fn sizes(lines: &[&str], is: &[bool]) -> Vec<usize> {
    let file = File { lines, is, next: ends(lines), plain: lines.iter().map(|l| Plain::of(l)).collect() };
    let mut out = vec![1; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        out[i] = if is[i] { 1 } else { file.size(i).unwrap_or(1) };
        i += out[i];
    }
    out
}

/// What a line without quotes does to the lists and the tables in braces: the change of each, and
/// the lowest point that each reaches on the way, from the depth before the line.
#[derive(Clone, Copy)]
struct Plain {
    lists: (isize, isize),
    braces: (isize, isize),
}

impl Plain {
    /// None for a line with a quote: its strings need the scan.
    fn of(line: &str) -> Option<Self> {
        if line.contains(['"', '\'']) {
            return None;
        }
        let code = line.split('#').next().unwrap_or("");
        let walk = |open: char, close: char| {
            code.chars().fold((0, 0), |(at, low): (isize, isize), c| {
                let at = at + isize::from(c == open) - isize::from(c == close);
                (at, low.min(at))
            })
        };
        Some(Plain { lists: walk('[', ']'), braces: walk('{', '}') })
    }

    /// The depth after the line, from `depth` before it: a close at depth 0 changes nothing.
    fn after(depth: usize, (change, low): (isize, isize)) -> usize {
        (change + (depth as isize).max(-low)) as usize
    }
}

/// A file for the sizes of its settings: its lines, its headers, the ends of its texts, and what each
/// line without quotes does.
struct File<'a> {
    lines: &'a [&'a str],
    is: &'a [bool],
    next: [Vec<Option<(usize, usize)>>; 2],
    plain: Vec<Option<Plain>>,
}

impl File<'_> {
    /// The number of lines of the setting that starts at the line `start`, read from a scan of its
    /// own; None when it does not close before the next header, the end of the file, or `LONGEST`.
    fn size(&self, start: usize) -> Option<usize> {
        let (lines, is) = (self.lines, self.is);
        let end = lines.len().min(start + LONGEST);
        let mut scan = Scan::default();
        let (mut k, mut from) = (start, 0);
        while k < end && (k == start || !is[k]) {
            match self.plain[k].filter(|_| from == 0) {
                Some(p) => (scan.depth, scan.braces) = (Plain::after(scan.depth, p.lists), Plain::after(scan.braces, p.braces)),
                None => drop(scan.line(lines[k], from)),
            }
            from = 0;
            if let Some(long) = scan.long {
                // A text goes on to the line where it ends well, with no header before it.
                let q = usize::from(long == Long::Literal);
                let well = |&(m, at): &(usize, usize)| m < end && ends_well(lines[m], at) && !is[k + 1..=m].contains(&true);
                (k, from) = self.next[q][k + 1].filter(well)?;
                (scan.long, scan.last) = (None, Some(['"', '\''][q]));
                continue;
            }
            if scan.depth == 0 && scan.braces == 0 {
                return Some(k - start + 1);
            }
            k += 1;
        }
        None
    }
}
