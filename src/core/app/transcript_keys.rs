//! The keys of the chat transcript that need more than the transcript: `y` copies, and `a` adds
//! the text to the chat input as a chip of its own color.
use super::*;
use crate::keys::TranscriptAct;

/// The keys of the transcript. A key without an action of the transcript can be a key of the tabs of
/// the second row of `[chat]`: they work wherever the focus is in the chat (ASIDE-4, ASIDE-11).
pub(crate) fn key_transcript(app: &mut App, cmds: &mut Commands, act: Option<TranscriptAct>, chat: Option<crate::keys::ChatAct>) {
    let page = crate::core::app::fit::view_height(app).saturating_sub(3).max(1) as isize;
    let Some(act) = act else {
        crate::core::app::side_chat::tab_key(app, cmds, chat);
        return;
    };
    // `bottom` takes the new rows into the frozen transcript (PANES-54).
    if act == TranscriptAct::Bottom {
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Refreeze(Refreeze::End)));
    }
    // `enter` opens the link under the cursor; elsewhere it goes back to the input (LINK-8).
    let act = match act {
        TranscriptAct::OpenLink if crate::core::app::link_open::open_link_at_transcript(app, cmds, crate::core::app::NoLink::Input) => return,
        TranscriptAct::OpenLink => TranscriptAct::Input,
        other => other,
    };
    let key = crate::core::agent::Msg::View(crate::core::app::ViewMsg::Key { act: act.name(), page, now: app.now.instant });
    let outs = crate::core::app::events::agent_update(app, cmds, key);
    let unused = outs.iter().any(|o| matches!(o, crate::core::agent::Out::View(crate::core::app::ViewOut::Unused)));
    crate::core::app::agent_said(app, cmds, outs);
    if !unused {
        return;
    }
    match act {
        TranscriptAct::Copy => copy_transcript(app, cmds),
        TranscriptAct::AddToChat if crate::core::app::steps::step_to_chat(app, cmds) => {}
        TranscriptAct::AddToChat => transcript_to_chat(app, cmds),
        TranscriptAct::OpenStep => {
            crate::core::app::steps::toggle_step(app, cmds);
        }
        _ => {}
    }
}

fn copy_transcript(app: &mut App, cmds: &mut Commands) {
    let text = crate::core::app::selection::transcript_text(app);
    if !text.is_empty() {
        cmds.copy(text);
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unselect));
    }
}

/// `a`: the selected text of the chat goes to the input as a chip of its own color.
fn transcript_to_chat(app: &mut App, cmds: &mut Commands) {
    let text = crate::core::app::selection::transcript_text(app);
    if text.is_empty() {
        return crate::core::app::info::flash(app, "nothing to add here");
    }
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let ctx = format!("Text from this chat:\n{quoted}");
    let label = super::chat::label_of(super::chat::input(app, cmds, crate::core::app::ComposerMsg::AddChip { base: format!("{CHAT_MARK} {}", chips::text_label(&text)), context: Some(ctx), attach: None, at_end: true }));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unselect));
    crate::core::app::info::flash(app, format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
}
