//! Whether every shortest diff pairs a line of the base with one line of a side (S74-24): the
//! lines that two texts have in common, as tables of the longest runs of their starts and of
//! their ends. A pair is in every longest run when each path of the edit graph that leaves it out
//! is shorter: the paths through the antidiagonal that the pair jumps, and the paths that jump it
//! with another pair.
use super::Hunk;
use std::cell;
use std::ops::Range;

/// The most cells of the tables of the longest common runs of two texts; larger texts keep no
/// anchor, so their changes form one chunk, which asks where both sides change it into other texts
/// (S74-32, S74-35).
const MOST: usize = 2_000_000;

/// The longest common runs of the starts and of the ends of `a` and `b`, in the band of the
/// diagonals that a path of a longest run can reach: it has `n + m - 2 * all` steps off the
/// diagonal, so a path outside the band is shorter, and the band gives each answer about the
/// longest runs exactly (S74-32).
struct Runs {
    /// The lowest diagonal `x - y` of the band, and its width.
    low: isize,
    width: usize,
    all: u32,
    starts: Vec<u32>,
    ends: Vec<u32>,
}

impl Runs {
    /// None when the band would be larger than `MOST` cells.
    /// `all`: the lines of a longest common run, as the shortest diff of the hunks counts them.
    fn of(a: &[&str], b: &[&str], all: usize) -> Option<Self> {
        let (n, m) = (a.len(), b.len());
        let off = n + m - 2 * all;
        let (low, high) = (
            -(((off + m - n) / 2) as isize),
            ((off + n - m) / 2) as isize,
        );
        let width = (high - low + 1) as usize;
        if (n + 1).saturating_mul(width) > MOST {
            return None;
        }
        let mut runs = Self {
            low,
            width,
            all: all as u32,
            starts: vec![0; (n + 1) * width],
            ends: vec![0; (n + 1) * width],
        };
        // The columns of the row `x` in the band: x - y from `low` to `low + width - 1`.
        let band = |x: usize| {
            (x as isize - (low + width as isize - 1)).max(0) as usize
                ..=(x as isize - low).min(m as isize) as usize
        };
        for x in 1..=n {
            for y in band(x).filter(|&y| y > 0) {
                let value = if a[x - 1] == b[y - 1] {
                    runs.start(x - 1, y - 1) + 1
                } else {
                    runs.start(x - 1, y).max(runs.start(x, y - 1))
                };
                let at = runs.index(x, y).expect("in the band");
                runs.starts[at] = value;
            }
        }
        for x in (0..n).rev() {
            for y in band(x)
                .filter(|&y| y < m)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                let value = if a[x] == b[y] {
                    runs.end(x + 1, y + 1) + 1
                } else {
                    runs.end(x + 1, y).max(runs.end(x, y + 1))
                };
                let at = runs.index(x, y).expect("in the band");
                runs.ends[at] = value;
            }
        }
        Some(runs)
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        runs_has(self.low, self.width, x, y)
            .then(|| x * self.width + (x as isize - y as isize - self.low) as usize)
    }

    /// The longest common run of the starts `a[..x]` and `b[..y]` in the band; 0 outside it.
    fn start(&self, x: usize, y: usize) -> u32 {
        self.index(x, y).map_or(0, |at| self.starts[at])
    }

    /// The longest common run of the ends `a[x..]` and `b[y..]` in the band; 0 outside it.
    fn end(&self, x: usize, y: usize) -> u32 {
        self.index(x, y).map_or(0, |at| self.ends[at])
    }

    /// The longest path through the point `(x, y)`, none outside the band.
    fn through(&self, x: usize, y: usize) -> Option<u32> {
        self.index(x, y).map(|at| self.starts[at] + self.ends[at])
    }

    /// The rows `x` of the points `(x, s - x)` of the grid of `n` by `m` lines in the band.
    fn antidiagonal(&self, s: usize, (n, m): (usize, usize)) -> Range<usize> {
        let high = self.low + self.width as isize - 1;
        let first = ((s as isize + self.low + 1).div_euclid(2))
            .max(s as isize - m as isize)
            .max(0);
        let last = ((s as isize + high).div_euclid(2)).min(s.min(n) as isize);
        // An empty range when the band misses the antidiagonal.
        first as usize..(last + 1).max(first) as usize
    }

    /// Every longest common run of `a` and `b` pairs `a[i]` with `b[j]`.
    fn pairs(&self, a: &[&str], b: &[&str], (i, j): (usize, usize)) -> bool {
        let (n, m) = (a.len(), b.len());
        let with = |x: usize, y: usize| {
            self.index(x, y)
                .map(|_| self.start(x, y) + 1 + self.end(x + 1, y + 1))
        };
        // A pair of two lines that differ, or that some longest run leaves out, fails below: that
        // run is a path that leaves it out.
        // The paths through the antidiagonal x + y = i + j + 1, which the pair jumps.
        let s = i + j + 1;
        let through = self
            .antidiagonal(s, (n, m))
            .filter_map(|x| self.through(x, s - x))
            .max()
            .unwrap_or(0);
        // The paths that jump it with another pair.
        let jump = self
            .antidiagonal(i + j, (n, m))
            .filter(|&p| p != i && p < n && i + j - p < m && a[p] == b[i + j - p])
            .filter_map(|p| with(p, i + j - p))
            .max()
            .unwrap_or(0);
        through.max(jump) < self.all
    }
}

/// The point `(x, y)` lies in the band of the diagonals from `low`, `width` wide.
fn runs_has(low: isize, width: usize, x: usize, y: usize) -> bool {
    (0..width as isize).contains(&(x as isize - y as isize - low))
}

/// The lines of the base and of one side, the hunks of the side, and the tables of their longest
/// common runs; none when they are too large.
pub(super) struct Side<'a> {
    base: &'a [&'a str],
    other: &'a [&'a str],
    hunks: &'a [Hunk<'a>],
    runs: Option<Runs>,
    /// The hunks before the last gap, and the shift of the lines that they make.
    passed: cell::Cell<(usize, isize)>,
}

impl<'a> Side<'a> {
    pub(super) fn new(base: &'a [&'a str], other: &'a [&'a str], hunks: &'a [Hunk<'a>]) -> Self {
        let all = base.len() - hunks.iter().map(|h| h.end - h.start).sum::<usize>();
        Self {
            base,
            other,
            hunks,
            runs: Runs::of(base, other, all),
            passed: cell::Cell::new((0, 0)),
        }
    }

    /// The side has tables: else no gap can be apart (S74-32, S74-33, S74-35).
    pub(super) fn checks(&self) -> bool {
        self.runs.is_some()
    }

    /// For each base line of `gap`, which no hunk of the side changes: every shortest diff of the
    /// side pairs it with its line in the side. The gaps come in their order: the hunks before
    /// them are counted once (S74-33). All false for texts too large for the tables.
    pub(super) fn kept(&self, gap: Range<usize>) -> Vec<bool> {
        let (mut before, mut shift) = self.passed.get();
        while let Some(h) = self.hunks.get(before).filter(|h| h.end <= gap.start) {
            (before, shift) = (
                before + 1,
                shift + h.new.len() as isize - (h.end - h.start) as isize,
            );
        }
        self.passed.set((before, shift));
        let Some(runs) = &self.runs else {
            return vec![false; gap.len()];
        };
        gap.map(|i| {
            runs.pairs(
                self.base,
                self.other,
                (
                    i,
                    i.checked_add_signed(shift)
                        .expect("a line of the other text"),
                ),
            )
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "merge3_pairs_tests.rs"]
mod tests;
