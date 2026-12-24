//! The number of lines of each setting of a config file (docs/zendo/cli/cli.md, CMD-17, CMD-19):
//! zendo reads and writes a file with an error setting by setting, and a list, a table in braces or
//! a text can go over several lines.

use super::scan::{end_of, ends, ends_well, run};
#[cfg(test)]
use std::cell;

/// The steps that zendo takes at most to size the settings of one file: only a file with very many
/// typos takes more, and then a setting over several lines after them is read as a typo.
const STEPS: usize = 4_000_000;

#[cfg(test)]
thread_local! {
    /// The steps that the sizes of the files took on this thread: a test counts the work of a
    /// file with many typos in place of its time.
    pub(super) static STEPS_TAKEN: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// What the code of a line, from a char of it, does: the change of the lists and of the tables in
/// braces, with the lowest point of each on the way, and the kind of quote of a string over several
/// lines that it leaves open.
#[derive(Clone, Copy, Default)]
struct Effect {
    lists: (isize, isize),
    braces: (isize, isize),
    open: Option<char>,
}

impl Effect {
    /// The effect of the chars `s` from the char `from`, which is in the code.
    fn of(s: &[char], from: usize) -> Self {
        let mut e = Effect::default();
        let step = |(at, low): (isize, isize), by: isize| (at + by, low.min(at + by));
        let mut i = from;
        while i < s.len() {
            let c = s[i];
            // The quotes in a row at a quote; nothing to count at another char.
            let n = if c == '"' || c == '\'' {
                run(&s[i..], c)
            } else {
                0
            };
            i += match c {
                '#' => break,
                '"' | '\'' if n >= 3 => match end_of(&s[i + 3..], c) {
                    Some(at) => 3 + at,
                    None => return Effect { open: Some(c), ..e },
                },
                '"' | '\'' if n == 2 => 2,
                '"' | '\'' => 1 + line_string(&s[i + 1..], c),
                '[' | ']' => (e.lists = step(e.lists, if c == '[' { 1 } else { -1 }), 1).1,
                '{' | '}' => (e.braces = step(e.braces, if c == '{' { 1 } else { -1 }), 1).1,
                _ => 1,
            };
        }
        e
    }
}

/// The chars of a string in one line that the quote `q` opened, with its end quote: all of `s` when
/// it does not end there.
fn line_string(s: &[char], q: char) -> usize {
    let mut escaped = false;
    let ends = |c: &char| {
        let end = *c == q && !escaped;
        escaped = q == '"' && *c == '\\' && !escaped;
        end
    };
    s.iter().position(ends).map_or(s.len(), |at| at + 1)
}

/// The depth after a change `(change, low)` from `depth`: a close at depth 0 changes nothing.
fn after(depth: usize, (change, low): (isize, isize)) -> usize {
    (change + (depth as isize).max(-low)) as usize
}

/// A file for the sizes of its settings.
struct File<'a> {
    is: &'a [bool],
    /// The effect of each line from its start.
    whole: Vec<Effect>,
    /// For each kind of quote, the next line from each line where a string of that quote ends, the
    /// effect of that line after the end, and whether TOML lets the end stand so.
    next: [Vec<Option<(usize, Effect, bool)>>; 2],
    /// The next header from each line.
    header: Vec<usize>,
}

impl<'a> File<'a> {
    fn of(lines: &[&str], is: &'a [bool]) -> Self {
        let chars: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
        let whole = chars.iter().map(|s| Effect::of(s, 0)).collect();
        let next = ends(lines).map(|kind| {
            kind.into_iter()
                .map(|e| e.map(|(m, at)| (m, Effect::of(&chars[m], at), ends_well(lines[m], at))))
                .collect()
        });
        let mut header = vec![lines.len(); lines.len() + 1];
        (0..lines.len())
            .rev()
            .for_each(|i| header[i] = if is[i] { i } else { header[i + 1] });
        File {
            is,
            whole,
            next,
            header,
        }
    }

    /// The number of lines of the setting that starts at the line `start`, or None when it does not
    /// close before the next header or the end of the file; `steps` counts down the steps.
    fn size(&self, start: usize, steps: &mut usize) -> Option<usize> {
        let (mut lists, mut braces, mut k, mut e) = (0, 0, start, self.whole[start]);
        loop {
            *steps = steps.checked_sub(1)?;
            (lists, braces) = (after(lists, e.lists), after(braces, e.braces));
            if let Some(q) = e.open {
                // A text goes on to the line where it ends well, with no header before it.
                let (m, rest, well) = self.next[usize::from(q == '\'')][k + 1]?;
                (well && self.header[k + 1] > m).then_some(())?;
                (k, e) = (m, rest);
                continue;
            }
            if lists == 0 && braces == 0 {
                return Some(k - start + 1);
            }
            k += 1;
            (k < self.is.len() && !self.is[k]).then_some(())?;
            e = self.whole[k];
        }
    }
}

/// The number of lines of the setting that starts at each line, for the table headers `is`: more
/// than one for a list, a table in braces or a text over several lines that closes before the next
/// header. A setting that a typo leaves open has one line, and the next line starts a setting.
pub(super) fn sizes(lines: &[&str], is: &[bool]) -> Vec<usize> {
    let file = File::of(lines, is);
    let mut out = vec![1; lines.len()];
    let (mut i, mut steps) = (0, STEPS);
    while i < lines.len() {
        out[i] = if is[i] {
            1
        } else {
            file.size(i, &mut steps).unwrap_or(1)
        };
        i += out[i];
    }
    #[cfg(test)]
    STEPS_TAKEN.set(STEPS_TAKEN.get() + STEPS - steps);
    out
}
