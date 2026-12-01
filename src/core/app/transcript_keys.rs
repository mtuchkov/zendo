//! The keys of the chat transcript that need more than the transcript: `y` copies, and `a` adds
//! the text to the chat input as a chip of its own color.
use super::*;
use crate::keys::TranscriptAct;

impl App {
    /// The keys of the transcript.
    pub(crate) fn key_transcript(&mut self, act: Option<TranscriptAct>) {
        let page = self.view_height().saturating_sub(3).max(1) as isize;
        let Some(act) = act else { return };
        // `bottom` takes the new rows into the frozen transcript (PANES-54).
        if act == TranscriptAct::Bottom {
            return self.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Refreeze(Refreeze::End)));
        }
        let key = crate::core::agent::Msg::View(crate::app::ViewMsg::Key { act: act.name(), page, now: self.now.instant });
        let outs = self.agent.update(key, self.now.instant);
        let unused = outs.iter().any(|o| matches!(o, crate::core::agent::Out::View(crate::app::ViewOut::Unused)));
        crate::core::app::agent_said(self, outs);
        if !unused {
            return;
        }
        match act {
            TranscriptAct::Copy => copy_transcript(self),
            TranscriptAct::AddToChat if self.step_to_chat() => {}
            TranscriptAct::AddToChat => transcript_to_chat(self),
            TranscriptAct::OpenStep => {
                self.toggle_step();
            }
            _ => {}
        }
    }
}

fn copy_transcript(app: &mut App) {
    let text = app.agent.view.transcript().text();
    if !text.is_empty() {
        app.pointer.copy(text);
        app.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Unselect));
    }
}

/// `a`: the selected text of the chat goes to the input as a chip of its own color.
fn transcript_to_chat(app: &mut App) {
    let text = app.agent.view.transcript().text();
    if text.is_empty() {
        return app.flash("nothing to add here");
    }
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let ctx = format!("Text from this chat:\n{quoted}");
    let label = super::chat::label_of(super::chat::input(app, crate::app::ComposerMsg::AddChip { base: format!("{CHAT_MARK} {}", chips::text_label(&text)), context: Some(ctx), attach: None, at_end: true }));
    app.agent_msg(crate::core::agent::Msg::View(crate::app::ViewMsg::Unselect));
    app.flash(format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
}
