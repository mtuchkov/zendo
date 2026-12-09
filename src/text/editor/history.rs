//! Undo and redo: the loglet of the editor (UNDO-1 to UNDO-16, ADR 0014).
//!
//! The chat input and the text fields keep their loglets in memory: the app commits after each
//! key, paste and mouse event, and the difference since the head of the loglet is one operation.
//! A document records only what zendo saved: each save is one operation (UNDO-16), and the text
//! that is not saved yet stays out of the loglet. A change of the file by another writer is
//! appended as one external operation (UNDO-6).
use super::*;
use crate::text::loglet::Loglet;
use crate::text::ot::Op;
use crate::text::shared::Shared;

/// The loglet of an editor, the text at its head, and whether the last operation can grow.
#[derive(Clone, Debug, Default)]
pub struct History {
    log: Loglet,
    /// The text after the last done operation. For a document: the file as zendo last saved or
    /// read it, which the store of the loglets shares (BUDGET-1).
    logged: Shared,
    /// The last operation is a typed char or one deleted char: the next one can join it (UNDO-7).
    open: bool,
    /// The cursor at the last commit: a move ends the group (UNDO-7).
    at: (usize, usize),
    /// The editor holds a document: only `flush` records (UNDO-16).
    document: bool,
    /// The version of the editor whose text `logged` is, when it is known: a document of that text
    /// takes it with no copy (BUDGET-1).
    logged_at: Option<u64>,
}

impl History {
    pub(super) fn of(text: &str) -> Self {
        Self { logged: text.into(), ..Default::default() }
    }

    /// The loglet of a new editor of `text`, whose version is 0.
    pub(super) fn of_editor(text: &str) -> Self {
        Self { logged_at: Some(0), ..Self::of(text) }
    }

    /// The editor of the version `old` has the version `new` now.
    pub(super) fn renumber(&mut self, old: u64, new: u64) {
        self.logged_at = (self.logged_at == Some(old)).then_some(new);
    }
}

/// The change is one typed char that is no new line, or one deleted char.
fn small(op: &Op) -> bool {
    matches!(op.single(), Some((_, i, d)) if i.chars().count() + d.chars().count() == 1 && i != "\n")
}

/// `next` goes on from `last`: the next char of a word, or the next `backspace` or `delete` of a
/// run. A word takes the whitespace after it; a char after that whitespace starts a new word.
fn joins(last: &Op, next: &Op) -> bool {
    let (Some((p, ins, del)), Some((q, i2, d2))) = (last.single(), next.single()) else { return false };
    let word = ins.contains(|c: char| !c.is_whitespace());
    let after_space = word && ins.ends_with(char::is_whitespace) && !i2.starts_with(char::is_whitespace);
    match (ins.is_empty(), i2.is_empty()) {
        (false, false) => q == p + ins.chars().count() && !after_space,
        (true, true) => !del.is_empty() && !d2.is_empty() && (q + 1 == p || q == p),
        _ => false,
    }
}

impl Editor {
    /// The editor holds a document whose file is `file`, empty for a new note: its loglet takes
    /// only the saved text (UNDO-16).
    pub fn as_document(&mut self, file: &str) {
        self.history = History { document: true, ..History::of(file) };
    }

    /// The editor holds a document whose file is its own text, as `as_document` with that text:
    /// the text is copied only when the loglet does not hold it already (UNDO-16, BUDGET-1).
    pub fn as_own_document(&mut self) {
        let held = self.history.logged_at == Some(self.version);
        debug_assert!(!held || self.history.logged.split('\n').eq(self.lines.iter().map(String::as_str)), "the loglet holds the text");
        let logged = if held { std::mem::take(&mut self.history.logged) } else { self.text().into() };
        self.history = History { document: true, logged, logged_at: Some(self.version), ..Default::default() };
    }

    /// The last operation can grow no more: the next change is an operation of its own, also one
    /// typed char right after it (UNDO-7).
    pub fn end_group(&mut self) {
        self.history.open = false;
    }

    /// Record the change since the last commit as an operation of the loglet (UNDO-2, UNDO-7).
    /// A new operation trims the undone ones (UNDO-3). A document records only at `flush`.
    pub fn commit(&mut self) {
        if self.history.document {
            return;
        }
        let now = self.text();
        let h = &mut self.history;
        if now == *h.logged {
            if h.at != (self.row, self.col) {
                h.open = false;
                h.at = (self.row, self.col);
            }
            return;
        }
        let op = Op::diff(&h.logged, &now);
        let start = h.log.last().filter(|last| h.open && small(&op) && joins(last, &op)).and_then(|last| last.invert().apply(&h.logged));
        h.open = small(&op);
        match start {
            Some(start) => h.log.replace_last(Op::diff(&start, &now)),
            None => h.log.record(op),
        }
        h.logged = now.into();
        h.at = (self.row, self.col);
    }

    /// The document is on disk as `saved`: the change since the last save is one operation
    /// (UNDO-16). A new operation trims the undone ones (UNDO-3). The loglet shares the text; with
    /// `whole`, the text of the editor is `saved`, and a document of it takes it with no copy
    /// (BUDGET-1).
    pub fn flush(&mut self, saved: Shared, whole: bool) {
        let h = &mut self.history;
        h.log.record(Op::diff(&h.logged, &saved));
        h.logged = saved;
        h.logged_at = whole.then_some(self.version);
    }

    /// A change made the text of the editor the text of the loglet, as the trim of its end after
    /// a save of the trimmed text: a document of it takes that text with no copy, and the store
    /// that shares it stays its head (BUDGET-1). Only an equal text is taken.
    pub fn logged_again(&mut self) {
        let len = self.lines.iter().map(|l| l.len() + 1).sum::<usize>() - 1;
        let h = &mut self.history;
        if h.logged.len() == len && h.logged.split('\n').eq(self.lines.iter().map(String::as_str)) {
            h.logged_at = Some(self.version);
        }
    }

    /// The text as a save writes it to its file: its end trimmed as `str::trim_end` trims it, then
    /// one new line, made once and shared (BUDGET-1). True when the trim took nothing: the text
    /// without the new line is the text of the editor.
    pub fn saved_text(&self) -> (Shared, bool) {
        let mut text = String::with_capacity(self.lines.iter().map(|l| l.len() + 1).sum());
        self.lines.iter().enumerate().for_each(|(i, line)| {
            text.push_str(if i == 0 { "" } else { "\n" });
            text.push_str(line);
        });
        let kept = text.trim_end().len();
        let whole = kept == text.len();
        text.truncate(kept);
        text.push('\n');
        (Shared::new(text), whole)
    }

    /// `ctrl-z`: take back the last change (UNDO-1). False when there is none (UNDO-9). In a
    /// document the app saves first, so the undo starts from the saved text.
    pub fn undo(&mut self) -> bool {
        self.commit();
        let Some(op) = self.history.log.undo() else { return false };
        self.apply_logged(&op)
    }

    /// `ctrl-y`: do the last undone change again (UNDO-1). False when there is none (UNDO-9).
    pub fn redo(&mut self) -> bool {
        self.commit();
        let Some(op) = self.history.log.redo() else { return false };
        self.apply_logged(&op)
    }

    /// Put the text after `op` into the editor, the cursor at the end of the change (UNDO-8). An
    /// operation that does not fit the text: the loglet goes, the text stays (UNDO-11).
    fn apply_logged(&mut self, op: &Op) -> bool {
        let Some(text) = op.apply(&self.history.logged) else {
            self.history = History { document: self.history.document, ..History::of(&self.history.logged) };
            return false;
        };
        self.set_lines(&text);
        (self.row, self.col) = self.position(op.end());
        self.anchor = None;
        let h = &mut self.history;
        (h.logged, h.open) = (text.into(), false);
        h.at = (self.row, self.col);
        self.touch(0..0);
        true
    }

    /// The file of the document is `disk` now. When it differs from the file of the last save,
    /// the change is appended to the loglet as one external operation (UNDO-6). The text that is
    /// not saved stays out of the loglet: it moves over the change, and so does the cursor
    /// (UNDO-13). True when the file changed.
    pub fn external(&mut self, disk: &str) -> bool {
        if *disk == *self.history.logged {
            return false;
        }
        let theirs = Op::diff(&self.history.logged, disk);
        // The changes merge by lines where they do not meet (S74-5); else OT moves the text.
        // The editor applies the changes of the merge itself, with no second diff (S74-16).
        let over = match crate::text::merge3::merge3_edits(&self.history.logged, &self.text(), disk) {
            Some((merged, edits)) => Some(Op::of_line_edits(&self.text(), &edits)).filter(|op| op.apply(&self.text()).as_deref() == Some(merged.as_str())).unwrap_or_else(|| Op::by_lines(&self.text(), &merged)),
            None => Op::transform(&Op::diff(&self.history.logged, &self.text()), &theirs).1,
        };
        let Some(text) = over.apply(&self.text()) else { return false };
        let at = over.map(self.offset());
        self.set_lines(&text);
        (self.row, self.col) = self.position(at);
        self.anchor = None;
        let h = &mut self.history;
        h.log.record_external(theirs);
        (h.logged, h.open, h.logged_at) = (disk.into(), false, None);
        true
    }

    /// The text of the last save, as the loglet has it.
    pub fn logged(&self) -> &str {
        &self.history.logged
    }

    /// The next undo takes back a change of another writer (UNDO-12).
    pub fn external_next(&self) -> bool {
        self.history.log.external_next()
    }

    /// Keep the external change before the head: the next undo takes back the change of the user
    /// before it (UNDO-14).
    pub fn keep_external(&mut self) {
        self.history.log.keep_external();
    }

    /// A document goes on with a stored loglet whose head is the file of its last save, `head`.
    /// The text of the editor is the file now: a change since then is one external operation
    /// (UNDO-4, UNDO-6, UNDO-15). A loglet that does not fit its head goes (UNDO-11). When the
    /// loglet of the editor holds its own text and the store shares that text, as after a save of
    /// it, the head is the text of the editor and the loglet fits it: nothing is joined, compared
    /// or copied (BUDGET-1).
    pub fn resume(&mut self, log: Loglet, head: Shared) {
        let own = self.history.logged_at == Some(self.version) && Shared::same(&self.history.logged, &head);
        let fits = own || log.last().is_none_or(|op| op.invert().apply(&head).is_some());
        let log = if fits { log } else { Loglet::default() };
        let now = if own { None } else { Some(self.text()).filter(|now| *now != *head) };
        self.history = History { log, logged: head, document: true, logged_at: Some(self.version), ..Default::default() };
        if let Some(now) = now {
            self.history.log.record_external(Op::diff(&self.history.logged, &now));
            self.history.logged = now.into();
        }
    }

    /// The loglet and the text at its head, for `.zendo/db.log.json` (UNDO-4).
    pub fn history(&mut self) -> (Loglet, Shared) {
        self.commit();
        (self.history.log.clone(), self.history.logged.clone())
    }

    /// A new text from the app, such as a title of the agent; the loglet stays.
    pub fn set_text(&mut self, text: &str) {
        self.set_lines(text);
        self.anchor = None;
        self.touch(0..0);
    }

    /// Empty the text and keep the loglet: the clear can be undone.
    pub fn clear_text(&mut self) {
        self.set_lines("");
        (self.row, self.col, self.anchor) = (0, 0, None);
        self.touch(0..0);
    }

    /// A new text: its lines that changed are found by a compare (DOC-7).
    fn set_lines(&mut self, text: &str) {
        let old = std::mem::replace(&mut self.lines, text.split('\n').map(str::to_string).collect());
        self.touch_compared(&old);
    }

    /// The char index of the cursor in the text.
    fn offset(&self) -> usize {
        self.lines[..self.row].iter().map(|l| l.chars().count() + 1).sum::<usize>() + self.col
    }

    /// The (line, char) of the char index `at` in the text.
    fn position(&self, at: usize) -> (usize, usize) {
        let mut left = at;
        for (row, line) in self.lines.iter().enumerate() {
            let n = line.chars().count();
            if left <= n {
                return (row, left);
            }
            left -= n + 1;
        }
        let last = self.lines.len() - 1;
        (last, self.len(last))
    }
}
