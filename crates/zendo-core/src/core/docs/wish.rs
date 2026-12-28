//! What the root asks of the docs group, which the group decides with its own facts (ADR 0048,
//! rule 2): the root names the act, and the group chooses what its editors, its library and its
//! writes do, by write mode, the float, the document of the editor in front and the large document
//! that shows. Each act tells what the messages of the children that it gives tell.
use super::wish_fit::Fit;
use super::{Docs, Msg, Out};
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::large_doc::Step;
use crate::core::shared::{AfterWrite, At};
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// An act that the root asks of the docs group.
#[derive(Debug)]
pub enum Wish {
    /// The editor in front resumes the stored history of its document; with no file yet, nothing
    /// (UNDO-4, UNDO-6).
    ResumeLog,
    /// Write mode started: when the last write of the document of the editor in front failed, the
    /// editor marks its text as not saved, so that a save with no edit writes it again; else
    /// nothing (WRITE-3, NOTE-53).
    WriteStarted,
    /// `step` goes on when the writes of the document of the editor in front settle: the group
    /// tells `WritesWait` while one waits; with no file, nothing (UNDO-12).
    WritesThen(AfterWrite),
    /// A selection by rows goes on from its anchor, or starts at the cursor (NOTE-17).
    Anchor,
    /// The editor in front writes after a pause of `pause` since its last edit: the group tells
    /// `Autosave` with the time of that edit while write mode has changes (NOTE-3).
    Autosave(Duration),
    /// A paste of `text` that the runtime read for the editor: with no write mode and no float
    /// it goes nowhere (DOC-1).
    Paste(String),
    /// The chat takes the screen: the editor in front leaves for read mode, but write mode stays
    /// (PANES-15).
    ChatShows,
    /// `i` or enter on a large document that the note pane shows, with no held key: its write
    /// mode starts in a view of `height` rows, and the group tells `LargeWrites` (DOC-32).
    LargeStart { height: usize },
    /// The delta pane wants the diff of the input `key` at `width` for the document of the note
    /// pane (ASYNC-4, VIEW-4).
    WantDiff { key: u64, width: usize },
    /// Read → write: the editor cursor goes to the source char of the read cursor, as the rows of
    /// `key` map it (DOC-4, #290).
    CursorToEditor { key: Option<u64> },
    /// A click on the row `row` of the read view of `key`: on an annotation, the read view takes
    /// the click past the rows of the head; on another row, nothing (DOC-22, DOC-23).
    ClickRow { key: Option<u64>, row: usize },
    /// A key of read mode starts its action: the group marks the read cursor, where the soft stop
    /// of the key starts (PANES-42).
    ReadMark,
    /// The action `0` of a key of read mode ended: a long move stops softly from the mark
    /// (PANES-42).
    SoftStop(&'static str),
    /// An open of `0` is asked: the large document that the note pane shows is scanned again, so
    /// that the place of the open waits for that scan (A6W-120).
    LargeReopen(PathBuf),
    /// The action `0` needs the whole text, which the large document that shows does not hold: the
    /// group tells the words of the refusal of the library (DOC-32).
    LargeRefused(&'static str),
    /// A delete or a move of the file `0`: while a backup of it waits for the choice of the version
    /// that stays, the group shows the backup and tells `HeldBack`, and the op waits (WRITE-23,
    /// WRITE-26, S73-1).
    HoldsOp(PathBuf),
    /// The file `old` moved to `target`: the tree follows by their names in the repository; a
    /// move from or to outside the repository does not reach it (FILES-58).
    TreeMovedHere { old: PathBuf, target: PathBuf },
    /// The place of the open that waits goes to the read view: the group tells it, but none while
    /// the float has the view (FLOAT-3, DOC-12).
    TakePlace,
    /// A fit of the rows of the note pane or of the float, from the plan of the screen (DOC-10,
    /// DOC-25).
    Fit(Fit),
    /// The note pane shows the document `path` of agent session `session`: it goes into the
    /// active tab, with `own_tab` into a tab of its own; not while the screen follows the session
    /// that the user left (TABS-3, TABS-4, FILES-51).
    TabShown {
        session: usize,
        path: String,
        own_tab: bool,
    },
    /// The rect of the float over the note pane of the screen behind it, which the root gives at
    /// each fit: the float takes it, and the group tells `FloatFits`; with no float, nothing
    /// (FLOAT-8).
    FloatRect(Rect),
    /// `esc` in the float, after its save: the float closes, and the group tells `FloatClosed` with
    /// when it opened, the file of its note and its text; with no float, nothing (FLOAT-3,
    /// FLOAT-19).
    CloseFloat,
    /// The delta asks about the changes of the note against `label`: from the text `old` to the
    /// text `new` of the open document (WORK-8).
    AskChanges {
        label: String,
        old: String,
        new: String,
    },
    /// The recap of the file `0` is ready: the group names it by the title of its document
    /// (WORK-12).
    RecapReady(String),
    /// The open tree scans again: in a repository its views, with the notes folder `notes` when it
    /// is outside the repository, the worktree of agent session `session` and the Notes view;
    /// outside a repository the notes folder `under` of `root` alone (FILES-25, FILES-32,
    /// SESSIONS-23).
    ScanTree {
        root: PathBuf,
        notes: Option<PathBuf>,
        under: PathBuf,
        session: usize,
    },
    /// The popup before a file action in a worktree view got its key, `yes` or not: the action
    /// goes on in the folder of the tree (FILES-37).
    Confirm(bool),
    /// The runtime found the file `0` of the tab that the user chose: a file that the last look
    /// found missing is read again (TABS-4).
    TabThere(PathBuf),
}

impl Docs {
    /// The act that the root asks: the group decides it with its facts (ADR 0048, rule 2).
    pub(super) fn wish(&mut self, wish: Wish, at: At) -> Vec<Out> {
        match wish {
            Wish::ResumeLog => self
                .edit_rel()
                .map_or_else(Vec::new, |rel| self.route(Msg::editor_resume_log(rel), at)),
            Wish::WriteStarted => match self.edit_path().cloned() {
                Some(path) if self.storage.write_failed(&path) => {
                    self.route(Msg::editor_not_written(path), at)
                }
                _ => Vec::new(),
            },
            Wish::WritesThen(step) => match self.edit_path().cloned() {
                Some(path) => self.writes_then(path, step, at),
                None => Vec::new(),
            },
            Wish::Anchor => self.route(Msg::editor_anchor(self.edit_anchor()), at),
            Wish::Autosave(pause) => self.autosave(pause, at),
            Wish::Paste(text) => self.paste(text, at),
            Wish::ChatShows if self.writing() => Vec::new(),
            Wish::ChatShows => self.route(Msg::editor_mode(Mode::Read), at),
            Wish::LargeStart { height } => self.large_start(height, at),
            Wish::WantDiff { key, width } => {
                let path = self.library_view().current.cloned().unwrap_or_default();
                self.route(Msg::work_want_diff(path, key, width), at)
            }
            Wish::CursorToEditor { key } => {
                let (line, col) = self.read_to_source(key, self.edit_lines(), self.read_cursor());
                self.route(Msg::editor_cursor(line, col), at)
            }
            Wish::ClickRow { key, row } if self.read_row_is_note(key, row) => {
                let n = row - self.read_head_rows(key);
                self.route(Msg::read_click(n), at)
            }
            Wish::ClickRow { .. } => Vec::new(),
            Wish::ReadMark => {
                self.read_mark = Some(self.read_cursor());
                Vec::new()
            }
            Wish::SoftStop(act) => {
                let before = self.read_mark.take().unwrap_or_else(|| self.read_cursor());
                self.route(Msg::read_soft_stop(act, before), at)
            }
            Wish::LargeReopen(path) if self.large_shows() => {
                self.route(Msg::large_reopen(path), at)
            }
            Wish::LargeReopen(_) => Vec::new(),
            Wish::HoldsOp(path) => self.holds_op(path, at),
            Wish::TreeMovedHere { old, target } => self.tree_moved_here(&old, &target, at),
            Wish::TakePlace if self.float_open() => Vec::new(),
            Wish::TakePlace => self.route(Msg::library_take_place(), at),
            // The acts of the fit, the tabs, the asks of the agent and the tree (`wish_acts`).
            wish @ (Wish::Fit(_)
            | Wish::TabShown { .. }
            | Wish::TabThere(_)
            | Wish::FloatRect(_)
            | Wish::CloseFloat
            | Wish::AskChanges { .. }
            | Wish::RecapReady(_)
            | Wish::ScanTree { .. }
            | Wish::Confirm(_)) => self.act(wish, at),
            Wish::LargeRefused(act) => {
                let why = self.library_view().refused.unwrap_or_default().to_string();
                let act = act.replace('_', " ");
                vec![Out::Flash(format!("{act} does not work here: {why}"))]
            }
        }
    }

    /// The file of the editor in front in the repository, as the store of the history names it.
    fn edit_rel(&self) -> Option<String> {
        let path = self.edit_path()?;
        let root = self.library_view().root;
        Some(
            path.strip_prefix(root)
                .unwrap_or(path)
                .display()
                .to_string(),
        )
    }

    /// Write mode with changes and no edit for `pause`: the save is due.
    /// `step` waits for the writes of `path`; when none waits, for a look at the file, so that a
    /// change from outside that the disk did not tell yet comes into the loglet first; the group
    /// tells `WritesWait` (UNDO-12, UNDO-15).
    fn writes_then(&mut self, path: PathBuf, step: AfterWrite, at: At) -> Vec<Out> {
        let mut outs = self.route(Msg::writes_then(path.clone(), step), at);
        if !outs.iter().any(|out| matches!(out, Out::WritesWait)) {
            self.after_look.push((path, step));
            outs.extend(self.route(Msg::library_reload(), at));
            outs.push(Out::WritesWait);
        }
        outs
    }

    fn autosave(&self, pause: Duration, at: At) -> Vec<Out> {
        let due = self.writing() && self.edit_dirty() && self.idle(at.instant) > pause;
        if due {
            vec![Out::Autosave(self.last_edit())]
        } else {
            Vec::new()
        }
    }

    /// The text goes in at the cursor of write mode or of the float, and the autosave waits.
    fn paste(&mut self, text: String, at: At) -> Vec<Out> {
        if !self.writing() && !self.float_open() {
            return Vec::new();
        }
        let mut outs = self.route(Msg::editor_type_str(text), at);
        outs.extend(self.route(Msg::editor_touch(), at));
        outs
    }

    /// A backup of `path` waits for its choice: the op waits, and the backup shows.
    fn holds_op(&mut self, path: PathBuf, at: At) -> Vec<Out> {
        if !self.backup_holds(&path) {
            return Vec::new();
        }
        let mut outs = vec![Out::HeldBack(path.clone())];
        outs.extend(self.route(Msg::backup_show(path), at));
        outs
    }

    /// The tree follows a move inside the repository.
    fn tree_moved_here(&mut self, old: &Path, target: &Path, at: At) -> Vec<Out> {
        match (self.in_root(old), self.in_root(target)) {
            (Some(old), Some(new)) => self.route(Msg::tree_moved_here(old, new), at),
            _ => Vec::new(),
        }
    }

    /// Write mode on the large document that shows, while no key is held over it.
    fn large_start(&mut self, height: usize, at: At) -> Vec<Out> {
        if !self.large_shows() || self.library_view().peek.is_some() {
            return Vec::new();
        }
        let mut outs = self.route(Msg::large_write(Step::Start, height), at);
        outs.push(Out::LargeWrites);
        outs
    }
}

#[cfg(test)]
#[path = "wish_tests.rs"]
mod tests;
