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
        // The screen behind a float shows with its own editor, without the float and the mouse
        // selection of the float. The view itself changes nothing.
        let Some(float) = self.docs.writer.take_float() else { return crate::ui::draw(f, self, at).hits() };
        let aside = self.pointer.set_aside();
        let behind = crate::ui::draw(f, self, at);
        self.pointer.bring_back(aside);
        self.docs.writer.set_float(float);
        crate::ui::draw_over(f, self, behind).hits()
    }

    /// Correct the model for the screen as it is now. With a float open, the screen behind it
    /// has a state of its own, which gets the same corrections.
    pub fn fit(&mut self) {
        // A test changes the model with no message: the stack follows it before the draw.
        let open = overlays::open_now(self);
        self.overlays.follow(&open);
        self.side.update(crate::core::side::Msg::Follow(overlays::sides_now(self)));
        match self.docs.writer.take_float() {
            Some(mut float) => {
                fit_screen(self);
                // The float stands over the note pane of the screen behind it (FLOAT-8).
                float.rect = crate::ui::float_rect(self, &crate::ui::layout(self));
                self.docs.writer.set_float(float);
                fit_editor(self, &crate::ui::layout(self));
            }
            None => fit_screen(self),
        }
        // The button of a key follows the focus and the mode of the screen in front, also with a
        // float open (REKEY-30).
        self.rekey.follow((self.focus, self.docs.writer.mode(), self.overlays.top()));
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
        let read = self.docs.writer.mode() != Mode::Write && self.docs.writer.float().is_none();
        usize::from(if read { crate::ui::read_plan(self, area).col.width } else { self.written().col.width })
    }

    /// The words of the document on the screen, its word limit, and the row of the word after
    /// the limit.
    pub(crate) fn words(&self) -> (usize, usize, Option<usize>) {
        if self.docs.writer.mode() == Mode::Write {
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

fn fit_screen(app: &mut App) {
    // FILES-58: while the tree shows, it shows the open document, whatever changed it.
    if app.state.tree {
        app.docs.files.follow_current();
    }
    crate::agent::work::review::drop_old_review(app);
    // The focus stays on a pane that is on the screen; the panes can depend on the focus.
    let visible: Vec<Focus> = crate::ui::layout(app).panes().iter().map(|(pane, _)| *pane).collect();
    if !visible.is_empty() {
        crate::app::input::keep_focus_in(app, &visible);
    }
    let lay = crate::ui::layout(app);
    // The terminals have the size of their areas (TERM-40), once the size of the screen is
    // known: a terminal does not start in a size that the screen does not have.
    let (rows, cols) = lay.terminal_size();
    let pane = lay.pane(Focus::Claude).map(|area| crate::ui::chat_places(app, area).terminal);
    if app.sized {
        crate::app::events::agent_msg(app, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Resize { rows, cols }));
        pane.into_iter().for_each(|terminal| crate::app::events::agent_msg(app, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::ResizePane { rows: terminal.height, cols: terminal.width })));
    }
    // The cursor of the reader stays in the text, and the view follows it, with a margin.
    if let Some(area) = lay.note_area().filter(|_| app.sized && app.docs.writer.mode() != Mode::Write) {
        let plan = crate::ui::read_plan(app, area);
        if let Some(shown) = &plan.shown {
            app.docs.writer.view_mut().fit(&shown.text, usize::from(plan.col.height));
        }
    }
    if app.docs.writer.mode() == Mode::Write {
        fit_editor(app, &lay);
    }
    fit_panes(app, &lay);
}

/// The tree keeps its selection in its rows and in its view, the delta keeps its scroll in
/// its rows, and the transcript freezes its rows while it has the keys and follows its
/// cursor.
fn fit_panes(app: &mut App, lay: &crate::ui::ScreenLayout) {
    if let Some(plan) = lay.pane(Focus::Tree).map(|area| crate::ui::tree_plan(app, area)).filter(|plan| !plan.rows.is_empty()) {
        app.docs.files.fit_tree(plan.rows.len(), usize::from(plan.body.height));
    }
    if let Some(plan) = lay.pane(Focus::Delta).map(|area| crate::ui::delta_plan(app, area)).filter(|plan| plan.shown.lines.is_some()) {
        app.docs.work.fit_delta(plan.max());
    }
    let chat = lay.pane(Focus::Claude).map(|area| crate::ui::chat_places(app, area));
    if let Some(body) = chat.and_then(|places| places.rows.map(|rows| rows.body)) {
        let (w, hold) = (usize::from(body.width), crate::ui::transcript_holds(app));
        let live = crate::ui::transcript_live(app, app.theme(), w, app.now);
        let (rows, _) = app.agent.view.view_rows(&app.key(), w, hold, live);
        app.agent.view.fit(rows.lines.len(), usize::from(body.height), hold);
    }
}

/// The view of write mode follows the cursor of the editor.
fn fit_editor(app: &mut App, lay: &crate::ui::ScreenLayout) {
    let Some(area) = lay.editor_area().filter(|_| app.sized) else { return };
    let plan = crate::ui::write_plan(app, area);
    app.docs.writer.view_mut().follow(plan.vrow, usize::from(plan.col.height), plan.shown.r.lines.len());
}
