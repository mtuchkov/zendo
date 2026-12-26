//! The chat input of the active agent session: what goes into it, as messages, pastes, dropped
//! files and attachments, and the outs that come back. The other modules of the root wait for
//! these outs, and only this module reads them, each as the plain value that its caller needs.
use crate::core::agent;
use crate::core::agent::ComposerMsg;
use crate::core::app::{
    App, AtKey, Attachment, Chip, Commands, KeyEvent, PathBuf, Question, chips, events, held, info,
    side_info, undo,
};
use crate::core::shared::input_out::InputOut;
use crate::keys::ChatAct;
use crate::text::editor::DateKey;
use std::collections::BTreeSet;

/// Put a file or an image into the chat input as a chip; it goes with the next prompt.
pub fn attach(app: &mut App, cmds: &mut Commands, a: Attachment) {
    let label = chips::file_label(a.path());
    attach_as(app, cmds, label, a);
}

/// Put an image from the clipboard into the chat input as the chip `Image #n`, with the lowest
/// number that no chip in the input has (CLAUDE-17).
pub fn attach_pasted_image(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    let labels = app.agent.chip_labels(side_info::input_slot(app));
    let free = |n: &usize| !labels.contains(&format!("{}Image #{n}{}", chips::OPEN, chips::CLOSE));
    let n = (1..).find(free).expect("a free number");
    attach_as(
        app,
        cmds,
        format!("Image #{n}"),
        Attachment::Image(path.clone()),
    );
    // The group chooses how the name model names it (CLAUDE-37, CLAUDE-39, NAMES-15).
    events::agent_msg(app, cmds, agent::Msg::image_pasted(path));
}

/// Text pasted into the chat: the chat input asks the runtime whether it is dropped files, and
/// the input that comes before its answer waits.
pub(in crate::core) fn paste_into_chat(app: &mut App, cmds: &mut Commands, text: String) {
    app.held.update(held::Ask::Hold(app.now.instant));
    events::agent_msg(app, cmds, agent::Msg::chat_pasted(text));
}

/// The answer to a paste into the chat: the text or its files go into the input, the edits
/// become one step of the history, and the input that waited for the answer plays (TEXT-18).
pub(in crate::core) fn dropped(
    app: &mut App,
    cmds: &mut Commands,
    text: &str,
    files: Option<Vec<PathBuf>>,
) {
    pasted_into_chat(app, cmds, text, files);
    undo::commit_edits(app, cmds);
    if matches!(app.held.update(held::Ask::Answered), held::Told::Play) {
        held::play_held(app, cmds);
    }
}

/// The text of a paste into the chat, with the files that it names: dropped files become
/// chips, a long text is a chip (CLAUDE-42), the rest is text. A terminal sends each line end of
/// a paste as `\r` (xterm, GNOME Terminal): it is a line end, so the chip counts and quotes the
/// lines of the paste (CLAUDE-20, CLAUDE-41).
pub(in crate::core) fn pasted_into_chat(
    app: &mut App,
    cmds: &mut Commands,
    s: &str,
    files: Option<Vec<PathBuf>>,
) {
    let text = s.replace("\r\n", "\n").replace('\r', "\n");
    let s = text.as_str();
    match files {
        Some(paths) => paths
            .into_iter()
            .for_each(|p| attach(app, cmds, Attachment::of(p))),
        None if chips::paste_is_chip(s) => {
            input(app, cmds, |n| {
                agent::Msg::input_paste_chip(n, s.to_string())
            });
        }
        // The marks in a pasted text are text, not chips (CLAUDE-61).
        None => drop(input(app, cmds, |n| {
            agent::Msg::input_type(n, chips::escape_marks(s))
        })),
    }
}

/// The chat inputs of the sessions go to the state with the rest of it (CLAUDE-45).
pub(in crate::core) fn save_drafts(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, agent::Msg::chat_save());
}

fn attach_as(app: &mut App, cmds: &mut Commands, label: String, a: Attachment) {
    let label = label_of(input(app, cmds, |n| {
        agent::Msg::input_chip(n, label, None, Some(a), false)
    }));
    info::flash(
        app,
        format!(
            "attached {}",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
}

/// A chip of the text `context` goes to the end of the active input, with the label `base`; the
/// label that the chip got comes back.
pub(in crate::core) fn add_text_chip(
    app: &mut App,
    cmds: &mut Commands,
    base: String,
    context: String,
) -> String {
    label_of(input(app, cmds, |n| {
        agent::Msg::input_chip(n, base, Some(context), None, true)
    }))
}

/// A message of the chat input of the active slot, which `msg` builds for that slot with a
/// constructor of the agent group; its outs come back to the caller.
pub(in crate::core) fn input(
    app: &mut App,
    cmds: &mut Commands,
    msg: impl FnOnce(usize) -> agent::Msg,
) -> Vec<agent::Out> {
    let session = side_info::input_slot(app);
    input_of(app, cmds, msg(session))
}

/// A message of the chat input of a slot, built with a constructor of the agent group; its outs
/// come back to the caller. The agent group lifts the list of the files for the suggestions,
/// which the runtime gives, as its command (COMP-6).
pub(in crate::core) fn input_of(
    app: &mut App,
    cmds: &mut Commands,
    msg: agent::Msg,
) -> Vec<agent::Out> {
    events::agent_update(app, cmds, msg)
}

/// The label that a chip got, from the outs of the chat input.
pub(in crate::core) fn label_of(outs: Vec<agent::Out>) -> String {
    outs.into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Label(l)) = o {
                Some(l)
            } else {
                None
            }
        })
        .unwrap_or_default()
}

/// What a key did in the file suggestions of the active input; `take`: the key of the next pane.
pub(in crate::core) fn at_key(
    app: &mut App,
    cmds: &mut Commands,
    key: KeyEvent,
    act: Option<ChatAct>,
    take: bool,
) -> AtKey {
    input(app, cmds, |n| agent::Msg::input_key_at(n, key, act, take))
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::At(v)) = o {
                Some(v)
            } else {
                None
            }
        })
        .unwrap_or(AtKey::Unused)
}

/// Whether the slash commands of the active input took the key; `take`: the key of the next pane.
pub(in crate::core) fn slash_key(
    app: &mut App,
    cmds: &mut Commands,
    key: KeyEvent,
    act: Option<ChatAct>,
    take: bool,
) -> bool {
    input(app, cmds, |n| {
        agent::Msg::input_key_slash(n, key, act, take)
    })
    .iter()
    .any(|o| matches!(o, agent::Out::Chat(InputOut::Slash)))
}

/// Whether the date selector of the active input took the key (TEXT-16, TEXT-17).
pub(in crate::core) fn date_key(app: &mut App, cmds: &mut Commands, key: DateKey) -> bool {
    input(app, cmds, |n| agent::Msg::input(n, ComposerMsg::Date(key)))
        .iter()
        .any(|o| matches!(o, agent::Out::Chat(InputOut::Took)))
}

/// The selected text of the active input, copied, and cut with `cut` (PANES-37).
pub(in crate::core) fn selected(app: &mut App, cmds: &mut Commands, cut: bool) -> Option<String> {
    input(app, cmds, |n| agent::Msg::input_copy(n, cut))
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Copied(t)) = o {
                Some(t)
            } else {
                None
            }
        })
}

/// The next pick of `n` in the active input.
pub(in crate::core) fn next_pick(app: &mut App, cmds: &mut Commands, n: usize) -> usize {
    input(app, cmds, |slot| agent::Msg::input_next_pick(slot, n))
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Pick(v)) = o {
                Some(v)
            } else {
                None
            }
        })
        .unwrap_or(0)
}

/// The text that leaves the active input.
pub(in crate::core) fn take_text(app: &mut App, cmds: &mut Commands) -> String {
    input(app, cmds, agent::Msg::input_take_text)
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Text(v)) = o {
                Some(v)
            } else {
                None
            }
        })
        .unwrap_or_default()
}

/// The context of the next question, which leaves the active input.
pub(in crate::core) fn take_context(app: &mut App, cmds: &mut Commands) -> Option<String> {
    input(app, cmds, agent::Msg::input_take_context)
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Context(v)) = o {
                Some(v)
            } else {
                None
            }
        })
        .flatten()
}

/// The files and images that leave the active input.
pub(in crate::core) fn take_attach(app: &mut App, cmds: &mut Commands) -> Vec<Attachment> {
    input(app, cmds, agent::Msg::input_take_attach)
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Attach(v)) = o {
                Some(v)
            } else {
                None
            }
        })
        .unwrap_or_default()
}

/// The message for Claude Code and its chips, which leave the input of slot `slot`.
pub(in crate::core) fn take_message(
    app: &mut App,
    cmds: &mut Commands,
    slot: usize,
) -> Option<(String, Vec<Chip>)> {
    input_of(app, cmds, agent::Msg::input_take_message(slot))
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Message(q, chips)) = o {
                Some((q, chips))
            } else {
                None
            }
        })
}

/// The question that leaves the active input; `absent`: the paths that the last look did not find.
pub(in crate::core) fn take_question(
    app: &mut App,
    cmds: &mut Commands,
    absent: BTreeSet<PathBuf>,
) -> Option<Question> {
    input(app, cmds, |n| agent::Msg::input_take_question(n, absent))
        .into_iter()
        .find_map(|o| {
            if let agent::Out::Chat(InputOut::Question(v)) = o {
                Some(v)
            } else {
                None
            }
        })
}

/// The suggestions of the active input close.
pub(in crate::core) fn close_picks(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input_close_picks(side_info::input_slot(app)),
    );
}
