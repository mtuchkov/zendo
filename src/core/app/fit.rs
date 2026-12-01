//! The corrections that follow the geometry of the screen. They run at the end of each `update`,
//! with the same `layout` that the view draws into, so the model is correct before the draw
//! (LAYOUT-3).
use super::*;

impl App {
    /// Draw the screen at the time `at`, which the runtime reads for each frame (VIEW-2, VIEW-8).
    /// The result names the elements of the frame for the mouse: the runtime keeps them, and
    /// the model holds no place of a frame (MOUSE-2). A frame of another size than the model
    /// has stays empty: the message with the new size is on its way (LAYOUT-4).
    pub fn draw(&mut self, f: &mut ratatui::Frame, at: At) -> Vec<(Rect, Target)> {
        if f.area().as_size() != self.screen {
            return Vec::new();
        }
        // The screen behind a float shows with its own state, which the float holds while it is
        // open, and without the mouse selection of the float. The view itself changes nothing.
        let Some(mut float) = self.writer.take_float() else { return crate::ui::draw(f, self, at).hits() };
        let aside = self.pointer.set_aside();
        float.swap(self);
        let behind = crate::ui::draw(f, self, at);
        float.swap(self);
        self.pointer.bring_back(aside);
        self.writer.set_float(float);
        crate::ui::draw_over(f, self, behind).hits()
    }

    /// Correct the model for the screen as it is now. With a float open, the screen behind it
    /// has a state of its own, which gets the same corrections.
    pub fn fit(&mut self) {
        // A test changes the model with no message: the stack follows it before the draw.
        let open = overlays::open_now(self);
        self.overlays.follow(&open);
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
        // The button of a key follows the focus and the mode of the screen in front, also with a
        // float open (REKEY-30).
        self.rekey.follow((self.focus, self.writer.mode(), self.overlays.top()));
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
        // The terminals have the size of their areas (TERM-40), once the size of the screen is
        // known: a terminal does not start in a size that the screen does not have.
        let (rows, cols) = lay.terminal_size();
        let pane = lay.pane(Focus::Claude).map(|area| crate::ui::chat_places(self, area).terminal);
        if self.sized {
            self.cli.resize(rows, cols);
            pane.into_iter().for_each(|terminal| self.cli.resize_pane(terminal.height, terminal.width));
        }
        // The cursor of the reader stays in the text, and the view follows it, with a margin.
        if let Some(area) = lay.note_area().filter(|_| self.sized && self.writer.mode() != Mode::Write) {
            let plan = crate::ui::read_plan(self, area);
            if let Some(shown) = &plan.shown {
                self.writer.view_mut().fit(&shown.text, usize::from(plan.col.height));
            }
        }
        if self.writer.mode() == Mode::Write {
            self.fit_editor(&lay);
        }
        self.fit_panes(&lay);
    }

    /// The tree keeps its selection in its rows and in its view, the delta keeps its scroll in
    /// its rows, and the transcript freezes its rows while it has the keys and follows its
    /// cursor.
    fn fit_panes(&mut self, lay: &crate::ui::ScreenLayout) {
        if let Some(plan) = lay.pane(Focus::Tree).map(|area| crate::ui::tree_plan(self, area)).filter(|plan| !plan.rows.is_empty()) {
            self.files.fit_tree(plan.rows.len(), usize::from(plan.body.height));
        }
        if let Some(plan) = lay.pane(Focus::Delta).map(|area| crate::ui::delta_plan(self, area)).filter(|plan| plan.shown.lines.is_some()) {
            self.work.fit_delta(plan.max());
        }
        let chat = lay.pane(Focus::Claude).map(|area| crate::ui::chat_places(self, area));
        if let Some(body) = chat.and_then(|places| places.rows.map(|rows| rows.body)) {
            let (w, hold) = (usize::from(body.width), crate::ui::transcript_holds(self));
            let live = crate::ui::transcript_live(self, self.theme(), w, self.now);
            let (rows, _) = self.threads.view_rows(&self.key(), w, hold, live);
            self.threads.fit(rows.lines.len(), usize::from(body.height), hold);
        }
    }

    /// The view of write mode follows the cursor of the editor.
    fn fit_editor(&mut self, lay: &crate::ui::ScreenLayout) {
        let Some(area) = lay.editor_area().filter(|_| self.sized) else { return };
        let plan = crate::ui::write_plan(self, area);
        self.writer.view_mut().follow(plan.vrow, usize::from(plan.col.height), plan.shown.r.lines.len());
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
    pub fn text_width(&self) -> usize {
        let lay = crate::ui::layout(self);
        let area = lay.note_area().unwrap_or_else(|| lay.main());
        let read = self.writer.mode() != Mode::Write && self.writer.float().is_none();
        usize::from(if read { crate::ui::read_plan(self, area).col.width } else { self.written().col.width })
    }

    /// The words of the document on the screen, its word limit, and the row of the word after
    /// the limit.
    pub(crate) fn words(&self) -> (usize, usize, Option<usize>) {
        if self.writer.mode() == Mode::Write {
            let plan = self.written();
            return (plan.word_count, plan.word_limit, plan.over_limit);
        }
        let lay = crate::ui::layout(self);
        let plan = crate::ui::read_plan(self, lay.note_area().unwrap_or_else(|| lay.main()));
        (plan.word_count, plan.word_limit, plan.over_limit)
    }

    /// The read view of the open document as the screen has it now: its rows for the keys and
    /// the mouse. While the note pane does not show, the rows are the ones of the main area.
    pub fn shown(&self) -> std::rc::Rc<crate::ui::ReadRows> {
        let lay = crate::ui::layout(self);
        let area = lay.note_area().unwrap_or_else(|| lay.main());
        crate::ui::read_plan(self, area).shown.unwrap_or_default()
    }
}
