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
                float.swap(self);
                self.writer.set_float(float);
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
        self.rekey.follow(self.focus, self.mode);
        // The cursor of the reader stays in the text, and the view follows it, with a margin.
        if let Some(area) = lay.note_area().filter(|_| self.sized && self.mode != Mode::Write) {
            let plan = crate::ui::read_plan(self, area);
            if let Some(shown) = &plan.shown {
                self.reader.fit(&shown.text, usize::from(plan.col.height));
            }
        }
    }

    /// The read view of the open document as the screen has it now: its rows for the keys and
    /// the mouse. While the note pane does not show, the rows are the ones of the main area.
    pub(crate) fn shown(&self) -> std::rc::Rc<crate::ui::ReadRows> {
        let lay = crate::ui::layout(self);
        let area = lay.note_area().unwrap_or_else(|| lay.main());
        crate::ui::read_plan(self, area).shown.unwrap_or_default()
    }
}
