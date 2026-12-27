//! The edits of a large document (A6b, the user 2026-12-09): the document is editable while its
//! text stays on disk. The edits are a piece list over the lines of the file as its index counted
//! them: a piece is a run of lines of the file, which the windows hold or a read brings, or a run of
//! lines that an edit added, which only memory holds. An edit replaces a range of lines with new
//! lines, as the editor tells its changes; an insert replaces no line, and a delete puts in none.
//! The save reads the whole file under its lock and applies the pieces to it (`apply`).
use std::borrow::Cow;
use std::ops::Range;

use super::{Line, Windows};
use std::{iter, mem};

/// A run of lines of the edited document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Lines of the file, in its order, with their line ends.
    File(Range<usize>),
    /// Lines that an edit put in, without line ends.
    Added(Vec<String>),
}

impl Piece {
    fn len(&self) -> usize {
        match self {
            Piece::File(lines) => lines.len(),
            Piece::Added(lines) => lines.len(),
        }
    }

    /// The first `at` lines of the piece and the rest.
    fn split(self, at: usize) -> (Piece, Piece) {
        match self {
            Piece::File(lines) => (
                Piece::File(lines.start..lines.start + at),
                Piece::File(lines.start + at..lines.end),
            ),
            Piece::Added(mut lines) => {
                let rest = lines.split_off(at);
                (Piece::Added(lines), Piece::Added(rest))
            }
        }
    }

    /// The memory that the piece holds besides its place in the list.
    fn memory(&self) -> usize {
        match self {
            Piece::File(_) => 0,
            Piece::Added(lines) => {
                lines.capacity() * mem::size_of::<String>()
                    + lines.iter().map(String::capacity).sum::<usize>()
            }
        }
    }
}

/// Where a line of the edited document is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source<'a> {
    /// The line of the file with this number.
    File(usize),
    /// A line that an edit put in.
    Added(&'a str),
}

/// The edits over the lines of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edits {
    /// The lines of the file that the edits are over.
    file: usize,
    /// The pieces, in their order; none is empty, no two added pieces are neighbours, and no two
    /// neighbours are lines of the file in a row.
    pieces: Vec<Piece>,
    /// The lines of the edited document up to the end of each piece.
    ends: Vec<usize>,
}

impl Edits {
    /// No edit over a file of `lines` lines, as `LineIndex::lines` counts them.
    pub fn new(lines: usize) -> Self {
        let pieces = if lines == 0 {
            Vec::new()
        } else {
            vec![Piece::File(0..lines)]
        };
        Self {
            file: lines,
            ends: pieces.iter().map(Piece::len).collect(),
            pieces,
        }
    }

    /// The lines of the file that the edits are over.
    pub fn file_lines(&self) -> usize {
        self.file
    }

    /// The lines of the edited document.
    pub fn lines(&self) -> usize {
        self.ends.last().copied().unwrap_or(0)
    }

    /// Whether an edit changed the lines of the file: a replace with the same lines of the file
    /// is a change too.
    pub fn edited(&self) -> bool {
        self.pieces != Self::new(self.file).pieces
    }

    /// The pieces of the edited document, in their order.
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// Puts `with` in the place of the lines `lines` of the edited document. A range that does not
    /// end inside the document, or at its end, changes nothing: false.
    pub fn replace(&mut self, lines: Range<usize>, with: Vec<String>) -> bool {
        if lines.start > lines.end || lines.end > self.lines() {
            return false;
        }
        let (before, rest) = cut(mem::take(&mut self.pieces), lines.start);
        let (_, after) = cut(rest, lines.end - lines.start);
        self.pieces = before
            .into_iter()
            .chain([Piece::Added(with)])
            .chain(after)
            .filter(|piece| piece.len() > 0)
            .fold(Vec::new(), merge);
        self.ends = self
            .pieces
            .iter()
            .scan(0, |end, piece| {
                *end += piece.len();
                Some(*end)
            })
            .collect();
        true
    }

    /// Where `line` of the edited document is; none past its end.
    pub fn source(&self, line: usize) -> Option<Source<'_>> {
        let at = self.ends.partition_point(|&end| end <= line);
        let start = at.checked_sub(1).map_or(0, |before| self.ends[before]);
        match self.pieces.get(at)? {
            Piece::File(lines) => Some(Source::File(lines.start + line - start)),
            Piece::Added(lines) => Some(Source::Added(&lines[line - start])),
        }
    }

    /// The text of `line` of the edited document: a line of the file as `windows` hold it, an
    /// added line from memory.
    pub fn line<'a>(&'a self, windows: &'a Windows, line: usize) -> Line<'a> {
        match self.source(line) {
            None => Line::Past,
            Some(Source::File(n)) => windows.line(n),
            Some(Source::Added(text)) => Line::Held(Cow::Borrowed(text)),
        }
    }

    /// The text of each line of `lines`, in a row: the lines of the file in a row of one piece are
    /// one walk of the windows.
    pub fn lines_of<'a>(
        &'a self,
        windows: &'a Windows,
        lines: Range<usize>,
    ) -> impl Iterator<Item = Line<'a>> + 'a {
        let past = lines.end.saturating_sub(self.lines().max(lines.start));
        let starts = iter::once(0).chain(self.ends.iter().copied());
        let parts = self
            .pieces
            .iter()
            .zip(starts)
            .filter_map(move |(piece, start)| {
                let from = lines.start.max(start) - start;
                let to = lines.end.min(start + piece.len()).saturating_sub(start);
                (from < to).then_some((piece, from..to))
            });
        parts
            .flat_map(
                move |(piece, part)| -> Box<dyn Iterator<Item = Line<'a>> + 'a> {
                    match piece {
                        Piece::File(file) => {
                            Box::new(windows.lines(file.start + part.start..file.start + part.end))
                        }
                        Piece::Added(added) => Box::new(
                            added[part]
                                .iter()
                                .map(|text| Line::Held(Cow::Borrowed(text.as_str()))),
                        ),
                    }
                },
            )
            .chain(iter::repeat_n(Line::Past, past))
    }

    /// The memory that the edits hold: the added lines, and the list of the pieces.
    pub fn memory(&self) -> usize {
        let list = self.pieces.capacity() * mem::size_of::<Piece>()
            + self.ends.capacity() * mem::size_of::<usize>();
        list + self.pieces.iter().map(Piece::memory).sum::<usize>()
    }

    /// The bytes of `file` with the edits: the lines of the file keep their bytes and their line
    /// ends; an added line ends as the first line of the file does (`\r\n` or `\n`); the last line
    /// ends with a newline when the file did. None when `file` has not the lines that the edits are
    /// over. The result is in memory with the file: the memory peaks during a save only.
    pub fn apply(&self, file: &[u8]) -> Option<Vec<u8>> {
        let open = file.last().is_some_and(|byte| *byte != b'\n');
        if file.iter().filter(|byte| **byte == b'\n').count() + usize::from(open) != self.file {
            return None;
        }
        let first = file.iter().position(|byte| *byte == b'\n');
        let newline: &[u8] = if first.is_some_and(|at| at > 0 && file[at - 1] == b'\r') {
            b"\r\n"
        } else {
            b"\n"
        };
        let added = self
            .pieces
            .iter()
            .map(|piece| {
                if let Piece::Added(lines) = piece {
                    lines.iter().map(|line| line.len() + newline.len()).sum()
                } else {
                    0
                }
            })
            .sum::<usize>();
        let mut out = Out {
            bytes: Vec::with_capacity(file.len() + added),
            end: 0,
            newline,
        };
        let mut cursor = Cursor {
            file,
            line: 0,
            at: 0,
        };
        for piece in &self.pieces {
            match piece {
                Piece::File(lines) => {
                    let from = cursor.to(lines.start);
                    out.file(&file[from..cursor.to(lines.end)]);
                }
                Piece::Added(lines) => lines.iter().for_each(|line| out.added(line)),
            }
        }
        Some(out.end(!open && !file.is_empty()))
    }
}

/// The pieces of the first `at` lines of `pieces`, and the rest.
fn cut(pieces: Vec<Piece>, at: usize) -> (Vec<Piece>, Vec<Piece>) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    let mut start = 0;
    for piece in pieces {
        let len = piece.len();
        match at.checked_sub(start) {
            Some(left) if left >= len => before.push(piece),
            Some(left) if left > 0 => {
                let (head, rest) = piece.split(left);
                before.push(head);
                after.push(rest);
            }
            _ => after.push(piece),
        }
        start += len;
    }
    (before, after)
}

/// `pieces` with `piece` at its end, one piece with the last when the two are added lines or lines
/// of the file in a row.
fn merge(mut pieces: Vec<Piece>, piece: Piece) -> Vec<Piece> {
    match (pieces.last_mut(), piece) {
        (Some(Piece::Added(last)), Piece::Added(more)) => last.extend(more),
        (Some(Piece::File(last)), Piece::File(more)) if last.end == more.start => {
            last.end = more.end
        }
        (_, piece) => pieces.push(piece),
    }
    pieces
}

/// A walk over the lines of a file: the byte where each line starts, in their order.
struct Cursor<'f> {
    file: &'f [u8],
    line: usize,
    at: usize,
}

impl Cursor<'_> {
    /// The byte where `line` starts, the end of the file for the line after the last; the walk
    /// goes on from there.
    fn to(&mut self, line: usize) -> usize {
        while self.line < line {
            self.at = self.file[self.at..]
                .iter()
                .position(|byte| *byte == b'\n')
                .map_or(self.file.len(), |at| self.at + at + 1);
            self.line += 1;
        }
        self.at
    }
}

/// The bytes of the edited document on their way, and the bytes of the line end of its last line.
struct Out<'n> {
    bytes: Vec<u8>,
    end: usize,
    newline: &'n [u8],
}

impl Out<'_> {
    /// A line that ends with no line end is the last line of the file: when lines follow it, it
    /// gets one.
    fn ends_line(&mut self) {
        if self.end == 0 && !self.bytes.is_empty() {
            self.bytes.extend_from_slice(self.newline);
        }
    }

    fn file(&mut self, lines: &[u8]) {
        self.ends_line();
        self.bytes.extend_from_slice(lines);
        self.end = if lines.ends_with(b"\r\n") {
            2
        } else {
            usize::from(lines.ends_with(b"\n"))
        };
    }

    fn added(&mut self, line: &str) {
        self.ends_line();
        self.bytes.extend_from_slice(line.as_bytes());
        self.bytes.extend_from_slice(self.newline);
        self.end = self.newline.len();
    }

    /// The bytes, with the line end of the last line only when the file ended with one, or when
    /// the last line is empty: without it the file would have one line less than the document,
    /// and the scan of the saved file would count other lines than the edits (A6W-133).
    fn end(mut self, newline_at_end: bool) -> Vec<u8> {
        let kept = self.bytes.len() - self.end;
        let empty_last = self.end > 0 && (kept == 0 || self.bytes[kept - 1] == b'\n');
        if !newline_at_end && !empty_last {
            self.bytes.truncate(self.bytes.len() - self.end);
        }
        self.bytes
    }
}

#[cfg(test)]
#[path = "edits_tests.rs"]
mod tests;
