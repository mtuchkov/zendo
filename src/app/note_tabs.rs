//! The tabs of the note pane (docs/zendo/panes/tabs.md, ADR 0031): a link opens its document in a
//! tab, the actions and a click change the active tab. The tabs are in the state of the repo, by
//! agent session; the tick writes the open document into the active tab (TABS-3, TABS-4, TABS-13).
use super::*;
use crate::setup::doc_tabs::Tabs;
use crate::setup::state::LastDoc;

impl App {
    /// The tabs of the active agent session.
    pub fn tabs(&self) -> Option<&Tabs> {
        self.state.session_tabs.get(&self.state.session)
    }

    pub(crate) fn tabs_mut(&mut self) -> &mut Tabs {
        self.state.session_tabs.entry(self.state.session).or_default()
    }

    /// The active tab holds the document that the note pane shows, also a preview of the tree, with
    /// its place in read mode; not the float, a session on the full screen or another version
    /// (TABS-4).
    pub(crate) fn sync_active_tab(&mut self) {
        let Some(path) = self.shown_tab() else { return };
        // A tab whose document is missing only in the checkout of this session stays: the document
        // goes into a tab of its own (FILES-51, TABS-19). A deleted document leaves its tab.
        if self.tabs().and_then(Tabs::active).is_some_and(|d| d.path != path && self.missing_here(&d.path)) {
            self.tabs_mut().open(&path);
        }
        let kept = self.tabs().and_then(Tabs::active).filter(|d| d.path == path).cloned();
        let mut doc = kept.unwrap_or(LastDoc { path, ..LastDoc::default() });
        if self.mode == Mode::Read {
            (doc.scroll, doc.row, doc.col) = (self.reader.scroll(), self.reader.row(), self.reader.col());
        }
        self.tabs_mut().sync(&doc);
    }

    /// A document opens: where another tab holds it, that tab becomes active, at its place. The
    /// opener moves the cursor to its line after this, as find and the file of a step do (TABS-4,
    /// TABS-16).
    pub(crate) fn show_tab_of_open(&mut self) {
        let Some(path) = self.files.current().map(|p| self.doc_key(p)) else { return };
        let other = |t: &&Tabs| t.active().is_none_or(|d| d.path != path);
        let Some((i, d)) = self.tabs().filter(other).and_then(|t| t.docs.iter().enumerate().find(|(_, d)| d.path == path)).map(|(i, d)| (i, d.clone())) else { return };
        self.tabs_mut().show(i);
        self.reader.set_place(d.scroll, d.row, d.col);
    }

    /// The document `path` is missing in the checkout of the session, but the main checkout has it.
    fn missing_here(&self, path: &str) -> bool {
        let main = self.cfg.root.join(path);
        !self.session_path(&main).exists() && main.exists()
    }

    /// The key of the document that the note pane shows for the active tab (TABS-4).
    pub fn shown_tab(&self) -> Option<String> {
        let shows = matches!(self.mode, Mode::Read | Mode::Write) && self.writer.float().is_none() && self.cli.view.is_none() && self.files.peek.on.is_none();
        let p = self.files.current().filter(|p| shows && p.exists())?;
        Some(self.doc_key(p))
    }

    /// A link opens a file: in its tab, or in a new tab right of the active one, then at the line
    /// of the link (TABS-1, TABS-2, LINK-2).
    pub fn open_in_tab(&mut self, p: PathBuf, line: Option<u32>) {
        if !self.saved_for_tab() {
            return;
        }
        // The tick writes the open document and its place into the active tab (TABS-4).
        self.track_recent();
        let key = self.doc_key(&p);
        self.tabs_mut().open(&key);
        self.show_active_tab();
        if let Some(l) = line {
            self.jump_to_line(l);
        }
        self.focus = Focus::Note;
        self.track_recent();
    }

    /// `global.next_tab`, `global.prev_tab`, `global.close_tab` and a click on a tab (TABS-8,
    /// TABS-9). True when the action ran.
    pub(crate) fn tab_action(&mut self, act: &str) -> bool {
        let change: Box<dyn Fn(&mut Tabs) -> bool> = match act {
            "next_tab" => Box::new(|t: &mut Tabs| t.docs.len() > 1 && { t.step(1); true }),
            "prev_tab" => Box::new(|t: &mut Tabs| t.docs.len() > 1 && { t.step(-1); true }),
            "close_tab" => Box::new(Tabs::close),
            _ => return false,
        };
        self.change_tab(change);
        true
    }

    /// A click on a tab of the tab row makes it active, on its `×` closes it (TABS-8, TABS-20). True
    /// when the click hit a tab.
    pub(crate) fn click_tab_at(&mut self, x: u16, y: u16) -> bool {
        // The float of a new note stands over the tab row and takes the press.
        if !matches!(self.mode, Mode::Read | Mode::Write) || self.writer.float().is_some() {
            return false;
        }
        let at = ratatui::layout::Position::new(x, y);
        let Some((i, close)) = self.frame.tab_buttons().iter().find(|(r, _, _)| r.contains(at)).map(|(_, i, c)| (*i, *c)) else { return false };
        let active = self.tabs().is_some_and(|t| t.index() == i);
        match (close, active) {
            // `×` of another tab: the document on the screen stays (TABS-20).
            (true, false) => {
                self.tabs_mut().close_at(i);
            }
            (true, true) => self.change_tab(Tabs::close),
            (false, _) => self.change_tab(|t: &mut Tabs| t.show(i)),
        }
        true
    }

    fn change_tab(&mut self, change: impl Fn(&mut Tabs) -> bool) {
        // Only a change of the tab saves and leaves write mode (TABS-11).
        let mut probe = self.tabs().cloned().unwrap_or_default();
        if !change(&mut probe) || !self.saved_for_tab() {
            return;
        }
        // The tick writes the open document and its place into the active tab (TABS-4).
        self.track_recent();
        if change(self.tabs_mut()) {
            self.show_active_tab();
            self.track_recent();
        }
    }

    /// In write mode the document saves before the tab changes; false when the save failed: the
    /// tab and the text stay, and the flash line says so (TABS-11, TABS-15).
    pub(crate) fn saved_for_tab(&mut self) -> bool {
        if self.mode != Mode::Write {
            return true;
        }
        self.save();
        // A new note with no text has nothing to save, as `write_note` says.
        let text = self.writer.editor().text();
        let empty = self.writer.path().is_none() && (text.trim().is_empty() || text.trim() == "#");
        let saved = empty || !self.writer.editor().dirty;
        if saved {
            // Write mode ends as `done` ends it; the tab keeps the place of the editor cursor, as
            // read mode shows it (TABS-16).
            self.ask_for_meta();
            self.mode = Mode::Read;
            self.cursor_to_read();
            self.reader.keep_screen_row();
        }
        saved
    }

    /// The document of the active tab at its place, in the version of the session; the state
    /// keeps the new tabs (TABS-8, TABS-13).
    fn show_active_tab(&mut self) {
        let Some(doc) = self.tabs().and_then(Tabs::active).cloned() else { return };
        let p = self.session_path(&self.cfg.root.join(&doc.path));
        if !p.is_file() {
            self.flash(format!("{} is not here", doc.path));
        }
        if self.files.current() != Some(&p) {
            self.open_file(p);
        }
        if self.mode == Mode::Read {
            self.reader.set_place(doc.scroll, doc.row, doc.col);
        }
        self.state.save(&self.cfg.root);
    }

    /// The cursor on the source line `line`, from 1; a line past the end goes to the last line,
    /// and the flash line says so once (LINK-10).
    pub(crate) fn jump_to_line(&mut self, line: u32) {
        let n = self.note().map_or(0, |n| n.body.lines().count());
        let at = (line as usize).saturating_sub(1);
        if n > 0 && at >= n {
            self.flash(format!("the file has no line {line}: it opens at its last line"));
        }
        let rows = crate::ui::source_rows(self, self.column_width() as usize);
        self.reader.jump(rows.get(at.min(n.saturating_sub(1))).copied().unwrap_or(0));
    }

    /// A tab of a file outside the checkout of the session and outside the notes folder (TABS-6).
    pub fn tab_outside(&self, path: &str) -> bool {
        let p = self.cfg.root.join(path);
        self.doc_rel(&p).is_none() && !p.starts_with(&self.files.store().dir)
    }
}
