//! The same char in two views of a text: the source with its markup, and the text as read mode
//! shows it. A greedy match: markup in the source and decoration in the view are skipped.

use std::collections::HashMap;

/// How far the match looks ahead in the source for the next shown char.
const LOOK: usize = 12;

/// For each char of `shown`, the index of the same char in `source`, or `None` for a decoration
/// (a border, a bullet, a pad space).
pub fn align(shown: &[char], source: &[char]) -> Vec<Option<usize>> {
    let mut j = 0;
    let mut far = Far {
        source,
        read: 0,
        index: None,
        absent: Vec::new(),
    };
    (0..shown.len())
        .map(|i| {
            let c = shown[i];
            // Near: the next chars of the source. Far: the next few shown chars, anywhere after, to
            // find the way again after a long piece of markup such as the URL of a link.
            // A space matches only where the source has one: it never jumps over a word.
            let look = if c.is_whitespace() { 1 } else { LOOK };
            let near = (j..source.len().min(j + look)).find(|k| source[*k] == c);
            let word = &shown[i..shown.len().min(i + 4)];
            let hit = near.or_else(|| {
                (word.len() == 4 && !c.is_whitespace())
                    .then(|| far.find(word, j))
                    .flatten()
            });
            if let Some(k) = hit {
                j = k + 1;
            }
            hit
        })
        .collect()
}

/// The far look of one call: the first place at or after `j` of a word of four chars. It scans
/// the source; once the scans of the call have read the source many times, an index of the places
/// of each four chars answers in place of the scan, with the same answer. An index costs as much
/// as hundreds of scans of a char, so it comes only for a source that is read again and again
/// (BUDGET-1).
struct Far<'a> {
    source: &'a [char],
    read: usize,
    index: Option<HashMap<&'a [char], Vec<usize>>>,
    /// Chars that the source does not have from a place on: a word that starts with one is not
    /// there (the bar of each row of a long quote).
    absent: Vec<(char, usize)>,
}

impl<'a> Far<'a> {
    fn find(&mut self, word: &[char], j: usize) -> Option<usize> {
        if self.absent.iter().any(|(c, at)| *c == word[0] && *at <= j) {
            return None;
        }
        if self.index.is_none() && self.read > 16 * self.source.len() {
            let mut map: HashMap<&'a [char], Vec<usize>> = Default::default();
            self.source
                .windows(4)
                .enumerate()
                .for_each(|(k, w)| map.entry(w).or_default().push(k));
            self.index = Some(map);
        }
        if let Some(index) = &self.index {
            return index
                .get(word)
                .and_then(|places| first_at_or_after(places, j));
        }
        let rest = &self.source[j.min(self.source.len())..];
        let at = rest.windows(4).position(|w| w == word);
        self.read += at.map_or(rest.len(), |k| k + 4);
        if at.is_none() && !rest.contains(&word[0]) {
            self.absent.push((word[0], j));
        }
        at.map(|k| j + k)
    }
}

/// The first of the sorted `places` at or after `j`.
fn first_at_or_after(places: &[usize], j: usize) -> Option<usize> {
    places.get(places.partition_point(|k| *k < j)).copied()
}

/// The source index of the shown char `i`: its own, or the next one that has one.
pub fn to_source(map: &[Option<usize>], i: usize, source_len: usize) -> usize {
    map.iter()
        .skip(i)
        .find_map(|m| *m)
        .or_else(|| map.iter().take(i).rev().find_map(|m| m.map(|k| k + 1)))
        .unwrap_or(0)
        .min(source_len)
}

/// `to_source` of shown chars at places that only grow, with two pointers that only move forward:
/// a long run of chars with no source char is not looked through again for each place (BUDGET-1).
pub struct ToSource<'a> {
    map: &'a [Option<usize>],
    source_len: usize,
    /// The next mapped char at or after the last place, and the char after the last mapped one
    /// before it.
    next: usize,
    before: Option<usize>,
    passed: usize,
}

impl<'a> ToSource<'a> {
    pub fn new(map: &'a [Option<usize>], source_len: usize) -> Self {
        ToSource {
            map,
            source_len,
            next: 0,
            before: None,
            passed: 0,
        }
    }

    /// `to_source` of the shown char `i`, not before the last one asked.
    pub fn at(&mut self, i: usize) -> usize {
        while self.passed < i.min(self.map.len()) {
            if let Some(k) = self.map[self.passed] {
                self.before = Some(k + 1);
            }
            self.passed += 1;
        }
        self.next = self.next.max(i);
        while self.next < self.map.len() && self.map[self.next].is_none() {
            self.next += 1;
        }
        self.map
            .get(self.next)
            .copied()
            .flatten()
            .or(self.before)
            .unwrap_or(0)
            .min(self.source_len)
    }
}

/// The shown index of the source char `j`: the shown char at it, or the first one after it.
pub fn to_shown(map: &[Option<usize>], j: usize) -> usize {
    map.iter()
        .position(|m| m.is_some_and(|k| k >= j))
        .unwrap_or(map.len())
}

/// The rows of one logical line joined with a space, where each starts in the joined chars, and the
/// chars of decoration that each row of prose after the first leaves out (the bar of a quote, the
/// hang of an item): no text of the source matches them. A row of code keeps its spaces and bars,
/// which are text.
pub fn joined_view<S: AsRef<str>>(rows: &[S], prose: bool) -> (Vec<char>, Vec<usize>, Vec<usize>) {
    let (mut chars, mut starts, mut skips) = (Vec::new(), Vec::new(), Vec::new());
    for (k, row) in rows.iter().enumerate() {
        if k > 0 {
            chars.push(' ');
        }
        let row = row.as_ref().trim_end();
        let skip = if k == 0 || !prose {
            0
        } else {
            row.chars().take_while(|c| *c == ' ' || *c == '│').count()
        };
        starts.push(chars.len());
        skips.push(skip);
        chars.extend(row.chars().skip(skip));
    }
    (chars, starts, skips)
}

/// The source lines of one logical line joined with a space, where each starts in the joined chars,
/// and the chars of continuation markup that each line after the first leaves out: what the join of
/// the lines in the view leaves out (its indent, the `>` marks of a quote, the space after them).
pub fn joined_source<S: AsRef<str>>(lines: &[S]) -> (Vec<char>, Vec<usize>, Vec<usize>) {
    let (mut chars, mut starts, mut skips) = (Vec::new(), Vec::new(), Vec::new());
    for (k, l) in lines.iter().enumerate() {
        if k > 0 {
            chars.push(' ');
        }
        let l = l.as_ref().trim_end();
        let kept = l.trim_start().trim_start_matches('>').trim_start();
        let skip = if k == 0 {
            0
        } else {
            l.chars().count() - kept.chars().count()
        };
        starts.push(chars.len());
        skips.push(skip);
        chars.extend(l.chars().skip(skip));
    }
    (chars, starts, skips)
}

/// The line and the char of an index into joined lines.
pub fn split(starts: &[usize], i: usize) -> (usize, usize) {
    let k = starts.iter().rposition(|s| *s <= i).unwrap_or(0);
    (k, i - starts.get(k).copied().unwrap_or(0).min(i))
}

#[cfg(test)]
#[path = "align_tests.rs"]
mod tests;
