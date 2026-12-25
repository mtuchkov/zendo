//! The keys of the chat transcript that need more than the transcript: `y` copies, and `a` adds
//! the text to the chat input as a chip of its own color.
use super::{App, CHAT_MARK, Commands, Refreeze, chips};
use crate::core::app::{
    ComposerMsg, ViewMsg, ViewOut, chat_keys, count, events, fit, info, link_open, selection, steps,
};
use crate::core::shared::link_ask::NoLink;
use crate::core::{agent, app};
use crate::keys::{ChatAct, TranscriptAct};

/// The keys of the transcript. A key without an action of the transcript can be a key of the tabs
/// of the second row of `[chat]`: they work wherever the focus is in the chat (ASIDE-4, ASIDE-11).
pub(in crate::core) fn key_transcript(
    app: &mut App,
    cmds: &mut Commands,
    act: Option<TranscriptAct>,
    chat: Option<ChatAct>,
) {
    let page = fit::view_height(app).saturating_sub(3).max(1) as isize;
    let Some(act) = act else {
        // The action counts under `[chat]`, the pane of its binding (USAGE-1).
        if let Some(c) = chat.filter(|_| chat_keys::tab_key(app, cmds, chat)) {
            count::did_in_chat(app, cmds, c.name());
        }
        return;
    };
    // `bottom` takes the new rows into the frozen transcript (PANES-54).
    if act == TranscriptAct::Bottom {
        return events::agent_msg(
            app,
            cmds,
            agent::Msg::View(ViewMsg::Refreeze(Refreeze::End)),
        );
    }
    // `enter` opens the link under the cursor; elsewhere it goes back to the input (LINK-8).
    let act = match act {
        TranscriptAct::OpenLink if link_open::open_link_at_transcript(app, cmds, NoLink::Input) => {
            return;
        }
        TranscriptAct::OpenLink => TranscriptAct::Input,
        other => other,
    };
    let key = agent::Msg::View(ViewMsg::Key {
        act: act.name(),
        page,
        now: app.now.instant,
    });
    let outs = events::agent_update(app, cmds, key);
    let unused = outs
        .iter()
        .any(|o| matches!(o, agent::Out::View(ViewOut::Unused)));
    app::agent_said(app, cmds, outs);
    if !unused {
        return;
    }
    match act {
        TranscriptAct::Copy => copy_transcript(app, cmds),
        TranscriptAct::AddToChat if steps::step_to_chat(app, cmds) => {}
        TranscriptAct::AddToChat => transcript_to_chat(app, cmds),
        TranscriptAct::OpenStep => {
            steps::toggle_step(app, cmds);
        }
        _ => {}
    }
}

fn copy_transcript(app: &mut App, cmds: &mut Commands) {
    let text = selection::transcript_text(app);
    if !text.is_empty() {
        cmds.copy(text);
        events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unselect));
    }
}

/// `a`: the selected text of the chat goes to the input as a chip of its own color.
fn transcript_to_chat(app: &mut App, cmds: &mut Commands) {
    let text = selection::transcript_text(app);
    if text.is_empty() {
        return info::flash(app, "nothing to add here");
    }
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let ctx = format!("Text from this chat:\n{quoted}");
    let label = super::chat::label_of(super::chat::input(
        app,
        cmds,
        ComposerMsg::AddChip {
            base: format!("{CHAT_MARK} {}", chips::text_label(&text)),
            context: Some(ctx),
            attach: None,
            at_end: true,
        },
    ));
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unselect));
    info::flash(
        app,
        format!(
            "{} is in the chat",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
}
