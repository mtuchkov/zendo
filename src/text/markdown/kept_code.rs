//! The code of a document as the decoration finds it (DOC-3, DOC-8): a code file, and the runs of
//! code of the fences of a note, with their language. The blocks hold no highlight: the view takes
//! it from its cache.
use super::*;
use super::change::Change;
use crate::text::decor::{CHUNK, Chunks, Run, Text, hashes};
use std::ops::Range;

impl Kept {
    /// The lines of a code file in the language `lang`, the extension of the file or its name
    /// (DOC-8).
    pub fn code(lang: &str) -> Self {
        Kept { first: Parse::code_file(), lang: lang.to_string(), ..Kept::new(false) }
    }

    /// The document of the file `path`: its identity names the last kinds of its lines in the
    /// cache of the view (VIEW-7).
    pub fn named(mut self, path: &std::path::Path) -> Self {
        self.id = crate::core::ui::stamp(path);
        self
    }

    /// The identity of the document.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Whether the document is a code file.
    pub fn is_code(&self) -> bool {
        self.first.is_code()
    }

    /// The lines of the document.
    pub fn source(&self) -> &[(String, Mark)] {
        &self.src
    }

    /// The hash of each chunk of the lines of the run `run` up to the chunk of its line `upto`: of
    /// a code file, as the model keeps them (D25-6); of a fence, made now.
    pub fn run_hashes(&self, run: &Run, upto: usize) -> std::borrow::Cow<'_, [u64]> {
        let n = upto.min(run.len.saturating_sub(1)) / CHUNK + 1;
        match self.is_code() && self.text.hashes().len() >= n {
            true => std::borrow::Cow::Borrowed(&self.text.hashes()[..n]),
            false => std::borrow::Cow::Owned(hashes(&self.src[run.first..run.first + run.len], upto)),
        }
    }

    /// The text of the run `run` up to the chunk of its line `upto` at least: of a code file, the
    /// one that the model keeps, shared with no copy (D25-6, BUDGET-1); of a fence, made now.
    pub fn run_text(&self, run: &Run, upto: usize) -> Text {
        let n = upto.min(run.len.saturating_sub(1)) / CHUNK + 1;
        match self.is_code() && self.text.hashes().len() >= n {
            true => std::sync::Arc::clone(&self.text),
            false => std::sync::Arc::new(Chunks::of(&self.src[run.first..run.first + run.len], upto)),
        }
    }

    /// The text of a code file after the change `change` of its lines: the chunks that it touched,
    /// and all after them when it moved lines (D25-6). The chunks of the text that an ask still
    /// holds stay as they are: the model makes a new list.
    pub(super) fn rehash(&mut self, change: &Change) {
        if !self.is_code() {
            return;
        }
        let n = self.src.len().div_ceil(CHUNK);
        let moved = change.old_end - change.same() != change.new_end - change.same() || self.text.hashes().len() != n;
        let first = change.same() / CHUNK;
        let end = if moved { n } else { change.new_end.div_ceil(CHUNK).clamp(first + 1, n.max(first + 1)).min(n) };
        std::sync::Arc::make_mut(&mut self.text).redo(&self.src, first..end);
    }

    /// The runs of code whose lines meet the blocks of the rows `rows`, with the lines of each that
    /// they meet: the code file, or the front matter as YAML and each fence with a language (DOC-3).
    pub fn code_runs(&self, rows: Range<usize>) -> Vec<Run> {
        let blocks = self.blocks_in(rows);
        let (Some(a), Some(b)) = (self.view(blocks.start), blocks.end.checked_sub(1).and_then(|i| self.view(i))) else { return Vec::new() };
        let lines = a.line..b.line + b.lines;
        if self.is_code() {
            return (!lines.is_empty()).then(|| Run { lang: self.lang.clone(), every: true, first: 0, len: self.src.len(), want: lines }).into_iter().collect();
        }
        let front = self.front_end();
        let body = self.front_lines();
        let want = lines.start.max(body.start) - body.start..lines.end.min(body.end).saturating_sub(body.start);
        let yaml = (!want.is_empty()).then(|| Run { lang: "yaml".into(), every: false, first: body.start, len: body.len(), want });
        let is_fence = |i: &usize| *i >= front && self.src[*i].0.trim_start().starts_with("```");
        // A fence is open at the first block after an odd number of fence lines: the last one opens it.
        let (above, last) = (front..lines.start).filter(is_fence).fold((0, None), |(n, _), i| (n + 1, Some(i)));
        let mut heads: Vec<usize> = last.filter(|_| above % 2 == 1).into_iter().collect();
        let mut at = heads.last().map_or(lines.start, |h| self.fence_end(*h) + 1);
        while let Some(head) = (at..lines.end).find(is_fence) {
            heads.push(head);
            at = self.fence_end(head) + 1;
        }
        yaml.into_iter().chain(heads.into_iter().filter_map(|head| self.run_of(head, &lines))).collect()
    }

    /// The lines of the body of the front matter: between its two `---`, or to the end of a front
    /// matter that no line closes; none without front matter.
    pub fn front_lines(&self) -> Range<usize> {
        let front = self.front_end();
        let closed = front > 1 && self.src[front - 1].0.trim() == "---";
        if front == 0 { 0..0 } else { 1..front - usize::from(closed) }
    }

    /// The run of the fence that the line `head` opens, with the lines of `lines` that it has; none
    /// with no language or no such line.
    fn run_of(&self, head: usize, lines: &Range<usize>) -> Option<Run> {
        let (lang, every) = fence_info(&self.src[head].0);
        let (first, end) = (head + 1, self.fence_end(head));
        let want = lines.start.max(first) - first..lines.end.min(end).saturating_sub(first);
        (!lang.is_empty() && !want.is_empty()).then_some(Run { lang, every, first, len: end - first, want })
    }

    /// The line that closes the fence that the line `head` opens, or the end of the document.
    fn fence_end(&self, head: usize) -> usize {
        (head + 1..self.src.len()).find(|i| self.src[*i].0.trim_start().starts_with("```")).unwrap_or(self.src.len())
    }

    /// The first line after the front matter, where a fence can start.
    fn front_end(&self) -> usize {
        if !self.first.front || self.src.first().is_none_or(|l| l.0.trim() != "---") {
            return 0;
        }
        (1..self.src.len()).find(|i| self.src[*i].0.trim() == "---").map_or(self.src.len(), |i| i + 1)
    }
}
