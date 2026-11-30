//! The corrections that follow the geometry of the screen. They run at the end of each `update`,
//! with the same `layout` that the view draws into, so the model is correct before the draw
//! (LAYOUT-3).
use super::*;

impl App {
    /// Correct the model for the screen as it is now. With a float open, the screen behind it
    /// has a state of its own, which gets the same corrections.
    pub fn fit(&mut self) {
        match self.writer.take_float() {
            Some(mut float) => {
                float.swap(self);
                self.fit_screen();
                // The float stands over the note pane of the screen behind it (FLOAT-8).
                float.rect = crate::ui::float_rect(self, &crate::ui::layout(self));
                float.swap(self);
                self.writer.set_float(float);
                self.fit_editor(&crate::ui::layout(self));
            }
            None => self.fit_screen(),
        }
    }

    fn fit_screen(&mut self) {
        // FILES-58: while the tree shows, it shows the open document, whatever changed it.
        if self.state.tree {
            self.files.follow_current();
        }
        self.drop_old_review();
        // The focus stays on a pane that is on the screen; the panes can depend on the focus.
        let visible: Vec<Focus> = crate::ui::layout(self).panes().iter().map(|(pane, _)| *pane).collect();
        if !visible.is_empty() {
            self.keep_focus_in(&visible);
        }
        let lay = crate::ui::layout(self);
        let (rows, cols) = lay.terminal_size();
        self.cli.resize(rows, cols);
        // The terminal in the chat pane has the size of its area (TERM-40).
        if let Some(area) = lay.pane(Focus::Claude) {
            let terminal = crate::ui::chat_places(self, area).terminal;
            self.cli.resize_pane(terminal.height, terminal.width);
        }
        self.rekey.follow(self.focus, self.mode);
        // The cursor of the reader stays in the text, and the view follows it, with a margin.
        if let Some(area) = lay.note_area().filter(|_| self.sized && self.mode != Mode::Write) {
            let plan = crate::ui::read_plan(self, area);
            if let Some(shown) = &plan.shown {
                self.reader.fit(&shown.text, usize::from(plan.col.height));
            }
        }
        if self.mode == Mode::Write {
            self.fit_editor(&lay);
        }
    }

    /// The view of write mode follows the cursor of the editor.
    fn fit_editor(&mut self, lay: &crate::ui::ScreenLayout) {
        let Some(area) = lay.editor_area().filter(|_| self.sized) else { return };
        let plan = crate::ui::write_plan(self, area);
        self.reader.follow(plan.vrow, usize::from(plan.col.height), plan.shown.r.lines.len());
    }

    /// The rows of the main area: the keys that move by a page take them.
    pub(crate) fn view_height(&self) -> usize {
        usize::from(crate::ui::layout(self).main().height)
    }

    /// The panes on the screen, left to right.
    pub(crate) fn visible(&self) -> Vec<Focus> {
        crate::ui::layout(self).panes().iter().map(|(pane, _)| *pane).collect()
    }

    /// The width of the text of the chat input, for the moves up and down in it.
    pub(crate) fn input_width(&self) -> usize {
        let chat = crate::ui::layout(self).pane(Focus::Claude).map(|area| crate::ui::chat_places(self, area));
        chat.and_then(|places| places.rows).map_or(40, |rows| rows.in_w)
    }

    /// Write mode of the editor as the screen has it now: its rows for the keys and the mouse.
    pub(crate) fn written(&self) -> crate::ui::WritePlan {
        let lay = crate::ui::layout(self);
        crate::ui::write_plan(self, lay.editor_area().unwrap_or_else(|| lay.main()))
    }

    /// The width of the text column of the document on the screen.
    pub(crate) fn text_width(&self) -> usize {
        let lay = crate::ui::layout(self);
        let area = lay.note_area().unwrap_or_else(|| lay.main());
        let read = self.mode != Mode::Write && self.writer.float().is_none();
        usize::from(if read { crate::ui::read_plan(self, area).col.width } else { self.written().col.width })
    }

    /// The words of the document on the screen, its word limit, and the row of the word after
    /// the limit.
    pub(crate) fn words(&self) -> (usize, usize, Option<usize>) {
        if self.mode == Mode::Write {
            let plan = self.written();
            return (plan.word_count, plan.word_limit, plan.over_limit);
        }
        let lay = crate::ui::layout(self);
        let plan = crate::ui::read_plan(self, lay.note_area().unwrap_or_else(|| lay.main()));
        (plan.word_count, plan.word_limit, plan.over_limit)
    }

    /// The read view of the open document as the screen has it now: its rows for the keys and
    /// the mouse. While the note pane does not show, the rows are the ones of the main area.
    pub(crate) fn shown(&self) -> std::rc::Rc<crate::ui::ReadRows> {
        let lay = crate::ui::layout(self);
        let area = lay.note_area().unwrap_or_else(|| lay.main());
        crate::ui::read_plan(self, area).shown.unwrap_or_default()
    }
}
