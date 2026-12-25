//! "Here is what I want to say": `ctrl-shift-s` marks a place in the note with an arrow, and the chat asks
//! the agent to turn the idea of the user into text that connects with the paragraphs around it.
//! With a selection, the agent writes the selection again.
use super::{App, Commands, Focus, Pass, Say};
use crate::core::app::{ComposerMsg, chat, docs_calls, events, files_apply, fit, info, side_info};
use crate::core::docs::{SayStart, editor};
use crate::core::{agent, docs, ui};

/// `ctrl-shift-s` in read mode or write mode: the docs group takes the place, the context and the
/// question (seam 1); the root opens the chat, sets the mark with the key of the thread, and gives
/// the chip to the agent. The float keeps the keys, and the screen behind its focus (FLOAT-3,
/// FLOAT-10).
pub(in crate::core) fn start_say(app: &mut App, cmds: &mut Commands) {
    let (shown, lines) = shown_lines(app);
    let outs = docs_calls::docs_update(app, cmds, docs::Msg::Say { shown, lines });
    for out in outs {
        match out {
            docs::Out::Say(start) => started(app, cmds, *start),
            out => files_apply::docs_said(app, cmds, out),
        }
    }
}

/// The key of the rows of read mode and the source lines that the screen shows: facts of the
/// screen for the place of the mark in read mode (NOTE-28).
fn shown_lines(app: &App) -> (Option<u64>, Vec<String>) {
    let lines = info::note_facts(app)
        .map(|note| ui::doc_lines(app, &note).into_owned())
        .unwrap_or_default();
    (fit::shown_key(app, Pass::Front), lines)
}

/// The docs group started "say it here": the chat opens, the mark takes the key of the thread of
/// the chat input, and the chip goes into the input with the start of the sentence.
fn started(app: &mut App, cmds: &mut Commands, start: SayStart) {
    chat::open_panel(app, cmds);
    let say = Say {
        key: info::key(app),
        ..start.say
    };
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::StartSay(say)));
    let default = ComposerMsg::Default {
        question: start.question,
        about: start.about,
    };
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(side_info::input_slot(app), default),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(side_info::input_slot(app), ComposerMsg::Clear),
    );
    // The chip brings the place and the task; the user writes the idea after it.
    super::chat::label_of(super::chat::input(
        app,
        cmds,
        ComposerMsg::AddChip {
            base: start.label,
            context: Some(start.context),
            attach: None,
            at_end: false,
        },
    ));
    if !start.keeps {
        app.focus = Focus::Claude;
    }
}
