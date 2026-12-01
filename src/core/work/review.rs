//! The review on request in the app: the parent saves the file, starts the agent and sends the
//! prompt of the reviews component (COMP-3, COMP-7).
use super::*;
use crate::core::reviews::{Msg as ReviewMsg, Out as ReviewOut, REVIEW_PROMPT};
pub use crate::core::reviews::{REVIEW_CHORD, REVIEW_LINES, Review, Reviews, parse_review};

impl App {
    /// `ctrl-r`, or the review key of the keymap: the first press waits for the second; the
    /// second asks for the review.
    pub fn review_key(&mut self) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Key(self.now.instant))));
    }

    /// Ask Claude to review the open file now.
    pub fn review_now(&mut self) {
        let Some(path) = crate::app::info::active_doc(self).cloned() else { return };
        if self.cfg.offline {
            return self.flash("offline: start zendo without --offline to use Claude");
        }
        if self.docs.writer.mode() == Mode::Write && self.docs.writer.editor().dirty {
            self.save();
        }
        let rel = self.rel(&path);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Ask(rel))));
        self.flash("Claude reads the file for confusing lines");
    }

    /// The review of a file, while it is the open file.
    pub fn review_of(&self, rel: &str) -> Option<&Review> {
        self.agent.jobs.reviews().shown.as_ref().filter(|r| r.rel == rel)
    }

    /// The user opened another file: the review goes.
    pub fn drop_old_review(&mut self) {
        let here = self.docs.files.current_path().map(|p| self.rel(p));
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Here(here))));
    }
}

/// The review of `rel` starts: the agent gets the file with line numbers. True also when the text
/// What the reviews tell the root: ask now, hint, start the agent, start a review (COMP-3). True
/// when a review started.
pub(crate) fn reviews_said(app: &mut App, out: ReviewOut) -> bool {
    match out {
        ReviewOut::Now => app.review_now(),
        ReviewOut::Hint => {
            let pane = if app.docs.writer.mode() == crate::app::Mode::Write { crate::keys::Pane::Write } else { crate::keys::Pane::Read };
            if let Some(k) = app.keys.key(pane, "review") {
                app.flash(format!("{k} again: Claude marks the confusing lines"));
            }
        }
        ReviewOut::Asked => app.ensure_agent(),
        ReviewOut::Start(rel) => return start_review(app, rel),
        ReviewOut::Flash(text) => app.flash(text),
    }
    false
}

/// is gone: the review does not wait.
fn start_review(app: &mut App, rel: String) -> bool {
    // The text of the model: the review is of a document that was open in this run.
    let Some(text) = app.docs.files.body_of(&app.cfg.root.join(&rel)).map(str::to_string) else { return true };
    let numbered: String = text.lines().enumerate().map(|(i, l)| format!("{:>4}| {l}\n", i + 1)).collect();
    let prompt = format!("{REVIEW_PROMPT}File: {rel}\n--- the file, with line numbers ---\n{numbered}");
    let key = format!("{RECAP_PREFIX}review {rel}");
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob { rel, hash: state::hash(&text), text, buf: String::new(), auto: false, failed: None, meta: None, review: true, name: None, title: None }))));
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(Cmd::Prompt { key, known: None, text: prompt, attach: vec![] })));
    true
}
