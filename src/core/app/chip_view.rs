//! The chip window: what a chip of the chat input brings, after a double-click (CLAUDE-48 to
//! CLAUDE-53); and the choice of the open document above the input (CLAUDE-54 to CLAUDE-56).
use super::Composer;
use super::super::*;

/// Two clicks on one chip within this time are a double-click.
pub const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The chip window: the label of the chip, its lines (the text, and true for a dim line), the
/// scroll, and the style of the chip: 0 a text or a file, 1 text from the chat, 2 an error.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipView {
    pub label: String,
    pub lines: Vec<(String, bool)>,
    pub scroll: usize,
    pub style: usize,
}

/// The lines of a context: the quoted text plain, without `> `; the line of its source dim.
pub fn context_lines(ctx: &str) -> Vec<(String, bool)> {
    ctx.lines().map(|l| match l.strip_prefix("> ").or((l == ">").then_some("")) {
        Some(q) => (q.to_string(), false),
        None => (l.to_string(), true),
    }).collect()
}

/// A stamp of a text: it changes when the text changes.
fn text_stamp(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl Composer {
    pub fn view(&self) -> Option<&ChipView> {
        self.view.as_ref()
    }

    pub fn close_view(&mut self) {
        self.view = None;
    }

    /// The ticket for the file of a chip that the runtime opens now (TICKET-4).
    pub(crate) fn open_view(&mut self) -> Ticket {
        self.opening.start().0
    }

    /// The answer for the file of a chip: true when it is for the chip that was opened last
    /// (TICKET-5).
    pub(crate) fn view_opened(&mut self, ticket: Ticket) -> bool {
        self.opening.resolve(ticket, ())
    }

    /// Scroll the text of the chip window by `by` lines.
    pub fn scroll_view(&mut self, by: isize) {
        if let Some(v) = &mut self.view {
            v.scroll = v.scroll.saturating_add_signed(by).min(v.lines.len().saturating_sub(1));
        }
    }

    /// A click on the chip `label` at `now`: true when it is the second one of a double-click.
    pub fn double_click(&mut self, label: &str, now: Instant) -> bool {
        let double = self.last_click.as_ref().is_some_and(|(l, t)| l == label && now.duration_since(*t) < DOUBLE_CLICK);
        self.last_click = (!double).then(|| (label.to_string(), now));
        double
    }

    /// The open document `id` with the stamp of its text goes with the question (CLAUDE-55).
    pub fn doc_selected(&self, id: &str, stamp: u64) -> bool {
        self.doc_skip.as_ref().is_none_or(|(i, s)| i != id || *s != stamp)
    }

    pub fn toggle_doc(&mut self, id: &str, stamp: u64) {
        self.doc_skip = if self.doc_selected(id, stamp) { Some((id.to_string(), stamp)) } else { None };
    }

    /// Another document or another text: the choice goes, and the document is selected again
    /// (CLAUDE-56).
    pub fn sync_doc(&mut self, id: &str, stamp: u64) {
        if self.doc_selected(id, stamp) {
            self.doc_skip = None;
        }
    }
}

/// A message of the chip window of the chat input of session `session`: the runtime opens
/// the file of a chip, and a line goes to the status bar (COMP-3).
pub(crate) fn chip_msg(app: &mut App, cmds: &mut crate::app::Commands, session: usize, msg: crate::core::chip_window::Msg) {
    use crate::core::chip_window::Out;
    let outs = crate::app::events::agent_update(app, cmds, crate::core::agent::Msg::Window { session, msg });
    let outs: Vec<Out> = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Window { out, .. } = o { Some(out) } else { None }).collect();
    for out in outs {
        match out {
            Out::Fetch { ticket, label, path, image } => cmds.push(Cmd::OpenChip { session, ticket, label, path, image }),
            Out::Flash(text) => crate::app::info::flash(app, text),
        }
    }
}

/// The line of the open document: Some(true) for `[x]`, Some(false) for `[ ]`, None for no line.
pub fn doc_line(app: &App) -> Option<bool> {
    let (id, stamp) = doc_id(app)?;
    Some(crate::app::info::composer(app).doc_selected(&id, stamp))
}

/// The open document of the question, for the chip window: a click on its line, or a check
/// after a message (CLAUDE-55, CLAUDE-56).
pub(crate) fn doc_msg(app: &mut App, cmds: &mut crate::app::Commands, toggle: bool) {
    use crate::core::chip_window::Msg;
    if let Some((id, stamp)) = doc_id(app) {
        chip_msg(app, cmds, app.state.session, if toggle { Msg::ToggleDoc { id, stamp } } else { Msg::SyncDoc { id, stamp } });
    }
}

/// The keys while the chip window is open: the scroll keys and `esc`; the others do nothing
/// (CLAUDE-50, CLAUDE-51).
pub(crate) fn key_chip_view(app: &mut App, cmds: &mut crate::app::Commands, k: KeyEvent) {
    use crate::core::chip_window::Msg;
    use crate::keys::ChipAct;
    let page = 10;
    let msg = match app.keys.get::<ChipAct>(&k) {
        _ if k.code == KeyCode::Esc => Msg::Close,
        Some(ChipAct::Up) => Msg::Scroll(-1),
        Some(ChipAct::Down) => Msg::Scroll(1),
        Some(ChipAct::PageUp) => Msg::Scroll(-page),
        Some(ChipAct::PageDown) => Msg::Scroll(page),
        Some(ChipAct::Top) => Msg::Scroll(isize::MIN / 2),
        Some(ChipAct::Bottom) => Msg::Scroll(isize::MAX / 2),
        _ => return,
    };
    chip_msg(app, cmds, app.state.session, msg);
}

/// The open document of the question and the stamp of its text; None when the line of the
/// open document does not show: all notes, a slash command, no document (CLAUDE-54).
fn doc_id(app: &App) -> Option<(String, u64)> {
    let scope = crate::app::info::scope(app);
    if scope == ALL_KEY || crate::app::info::composer(app).input().text().starts_with('/') {
        return None;
    }
    if scope == NEW_KEY {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        app.docs.writer.editor().lines.hash(&mut h);
        return Some((NEW_KEY.to_string(), h.finish()));
    }
    // The stamp is of the text of the model: it changes when the file changes.
    let p = app.docs.files.current().map(|p| crate::app::version::session_path(app, p))?;
    let stamp = text_stamp(app.docs.files.body_of(&p)?);
    Some((p.display().to_string(), stamp))
}

#[cfg(test)]
#[path = "chip_view_tests.rs"]
mod tests;
