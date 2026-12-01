//! The chip window: what a chip of the chat input brings, after a double-click (CLAUDE-48 to
//! CLAUDE-53); and the choice of the open document above the input (CLAUDE-54 to CLAUDE-56).
use super::Composer;
use super::super::*;
use super::chips;
use crate::docs::disk::Opened;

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

impl App {
    /// A click on a chip of the chat input; the second one of a double-click opens it.
    pub(crate) fn click_chip(&mut self, label: String) {
        self.focus = Focus::Claude;
        let now = self.now.instant;
        if self.composer_mut().double_click(&label, now) {
            self.open_chip(&label);
        }
    }

    /// A click on a chip of a message in the transcript; the second one of a double-click opens it
    /// (CLAUDE-63).
    pub(crate) fn click_message_chip(&mut self, content: String) {
        let now = self.now.instant;
        if self.composer_mut().double_click(&content, now) {
            self.open_message_chip(&content);
        }
    }

    /// What a chip of a message brings, from the text in its marks: `@` and a file, or its text;
    /// a chip with only a label says that zendo does not know (CLAUDE-65).
    pub(crate) fn open_message_chip(&mut self, content: &str) {
        let name = chips::label_of(content);
        if chips::unknown(content) {
            let lines = vec![("zendo does not know what this chip brought".to_string(), true)];
            return self.composer_mut().view = Some(ChipView { label: name, lines, scroll: 0, style: 0 });
        }
        let body = chips::body_of(content);
        match chips::unescape(body).strip_prefix('@').filter(|p| !p.contains('\n')) {
            Some(p) => self.open_source(name, Some(Attachment::of(PathBuf::from(p))), None),
            None => self.open_source(name, None, Some(body.to_string())),
        }
    }

    /// What the chip brings: its text in the window, or its file in the program of the system.
    pub(crate) fn open_chip(&mut self, label: &str) {
        let Some(chip) = self.composer().chips().iter().find(|c| c.label == label).cloned() else { return };
        let name = label.trim_matches([chips::OPEN, chips::CLOSE]).to_string();
        self.open_source(name, chip.attach, chip.context);
    }

    /// The window of a chip with its text; the runtime opens its file, and the window or the
    /// program of the system shows it with the answer. The text shows without its escapes
    /// (CLAUDE-61).
    fn open_source(&mut self, name: String, attach: Option<Attachment>, context: Option<String>) {
        if let Some(a) = attach {
            let (session, image) = (self.state.session, matches!(a, Attachment::Image(_)));
            let ticket = self.composer_mut().open_view();
            return self.out.push(Cmd::OpenChip { session, ticket, label: name, path: a.path().to_path_buf(), image });
        }
        let style = usize::from(name.starts_with(CHAT_MARK));
        let lines = context.map(|ctx| context_lines(&chips::unescape(&ctx))).unwrap_or_default();
        self.composer_mut().view = Some(ChipView { label: name, lines, scroll: 0, style });
    }

    /// The file of a chip gave its text, opened in the program of the system, or did neither
    /// (CLAUDE-49, CLAUDE-52, CLAUDE-53).
    pub(crate) fn chip_opened(&mut self, session: usize, ticket: Ticket, label: String, opened: Opened) {
        if !self.chat.composer_mut(session).view_opened(ticket) {
            return;
        }
        let view = |lines, style| Some(ChipView { label: label.clone(), lines, scroll: 0, style });
        match opened {
            Opened::Text(text) => {
                let lines = text.lines().map(|l| (l.to_string(), false)).collect();
                self.chat.composer_mut(session).view = view(lines, usize::from(label.starts_with(CHAT_MARK)));
            }
            Opened::Outside => self.flash(format!("{label} opens in the program of the system")),
            Opened::Failed(text) => self.chat.composer_mut(session).view = view(vec![(text, false)], 2),
        }
    }

    /// The keys while the chip window is open: the scroll keys and `esc`; the others do nothing
    /// (CLAUDE-50, CLAUDE-51).
    pub(crate) fn key_chip_view(&mut self, k: KeyEvent) {
        let page = 10;
        use crate::keys::ListAct;
        if k.code == KeyCode::Esc {
            return self.composer_mut().close_view();
        }
        let by = match self.keys.get::<ListAct>(&k) {
            Some(ListAct::Up) => -1,
            Some(ListAct::Down) => 1,
            Some(ListAct::PageUp) => -page,
            Some(ListAct::PageDown) => page,
            Some(ListAct::Top) => isize::MIN / 2,
            Some(ListAct::Bottom) => isize::MAX / 2,
            _ => return,
        };
        self.composer_mut().scroll_view(by);
    }

    /// The open document of the question and the stamp of its text; None when the line of the
    /// open document does not show: all notes, a slash command, no document (CLAUDE-54).
    fn doc_id(&self) -> Option<(String, u64)> {
        let scope = self.scope();
        if scope == ALL_KEY || self.composer().input().text().starts_with('/') {
            return None;
        }
        if scope == NEW_KEY {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.writer.editor().lines.hash(&mut h);
            return Some((NEW_KEY.to_string(), h.finish()));
        }
        // The stamp is of the text of the model: it changes when the file changes.
        let p = self.files.current().map(|p| self.session_path(p))?;
        let stamp = text_stamp(self.files.body_of(&p)?);
        Some((p.display().to_string(), stamp))
    }

    /// The line of the open document: Some(true) for `[x]`, Some(false) for `[ ]`, None for no line.
    pub fn doc_line(&self) -> Option<bool> {
        let (id, stamp) = self.doc_id()?;
        Some(self.composer().doc_selected(&id, stamp))
    }

    /// A click on the line of the open document (CLAUDE-55).
    pub(crate) fn toggle_doc(&mut self) {
        if let Some((id, stamp)) = self.doc_id() {
            self.composer_mut().toggle_doc(&id, stamp);
        }
    }

    /// Each tick: another document or another text selects the open document again (CLAUDE-56).
    pub(crate) fn doc_tick(&mut self) {
        if let Some((id, stamp)) = self.doc_id() {
            self.composer_mut().sync_doc(&id, stamp);
        }
    }
}

#[cfg(test)]
#[path = "chip_view_tests.rs"]
mod tests;
