//! The keys of every one-line text field: find, search, the tree filter, a file name. The field
//! does the text; the app does the clipboard (TEXT-1, TEXT-2, TEXT-3).
use super::*;
use crate::text::field::Typed;

/// The field that a key goes to.
pub(crate) type FieldOf = crate::core::docs::FieldAt;

/// A key in a field: the keys of `[textbox]`, then typing, deleting and the arrows.
/// `Some(changed)` when the field took the key; `None` when the view of the field does it.
pub(crate) fn field_key(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    field: FieldOf,
) -> Option<bool> {
    field_action(app, cmds, k, field).or_else(|| match field_typed(app, cmds, field, None, k)? {
        Typed::Changed => Some(true),
        Typed::Not => None,
        _ => Some(false),
    })
}

/// A key of `[textbox]` in a field, with the clipboard. `None` when the key has no action there.
pub(crate) fn field_action(
    app: &mut App,
    cmds: &mut Commands,
    k: &KeyEvent,
    field: FieldOf,
) -> Option<bool> {
    let act = app.keys.get::<crate::keys::FieldAct>(k)?.name();
    let typed = field_typed(app, cmds, field, Some(act), k)?;
    if typed != Typed::Not {
        crate::core::app::count::did(app, cmds, crate::keys::Pane::Field, act);
    }
    match typed {
        Typed::Not => None,
        Typed::Changed => Some(true),
        Typed::Moved => Some(false),
        Typed::Copy(t) => {
            cmds.copy(t);
            Some(false)
        }
        Typed::Cut(t) => {
            cmds.copy(t);
            Some(true)
        }
        Typed::Paste => {
            // The text goes into the field when the runtime has read the clipboard.
            // The input that comes before the answer waits, so that it acts after the paste.
            app.held.update(held::Ask::Hold(app.now.instant));
            cmds.push(Cmd::ReadClipboard {
                into: PasteInto::Field,
            });
            Some(false)
        }
    }
}

/// A paste from the terminal into the field that has the keys now; false when no field has
/// them (TEXT-3).
pub(crate) fn paste_into_field(app: &mut App, cmds: &mut Commands, text: &str) -> bool {
    if super::base_pick::paste(app, cmds, text) {
        return true;
    }
    let Some(at) = field_now(app) else {
        return false;
    };
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Field {
            at,
            msg: crate::core::docs::FieldMsg::Paste(text.to_string()),
        },
    );
    match super::overlays::active(app) {
        super::overlays::Panel::Overlay(Overlay::Find) => {
            crate::core::app::find::run_again(app, cmds)
        }
        super::overlays::Panel::Overlay(_) => {}
        super::overlays::Panel::Pane(_) => drop(super::tree::tree(
            app,
            cmds,
            crate::core::app::TreeMsg::FilterChanged,
        )),
    }
    true
}

/// The clipboard came for the paste key. Without a clipboard of the system, the last text
/// that zendo copied goes (TEXT-2). `files`: the files that the text names, for the chat.
pub(crate) fn clipboard(
    app: &mut App,
    cmds: &mut Commands,
    into: PasteInto,
    image: Option<PathBuf>,
    text: Option<String>,
    files: Option<Vec<PathBuf>>,
) {
    let own = text.is_none();
    let text = crate::core::app::pointer::paste_text(app, cmds, text);
    match (into, image, text) {
        // An image on the clipboard is an attachment; text may be dropped files.
        (PasteInto::Chat, Some(path), _) => {
            crate::core::app::chat::attach_pasted_image(app, cmds, path)
        }
        // The text that zendo copied itself: the runtime tells whether it names files.
        (PasteInto::Chat, None, Some(text)) if own => {
            crate::core::app::chat::paste_into_chat(app, cmds, text)
        }
        (PasteInto::Chat, None, Some(text)) => {
            crate::core::app::chat::pasted_into_chat(app, cmds, &text, files)
        }
        (PasteInto::Chat, None, None) => {}
        // After write mode ended, a paste has no text to go into (DOC-1).
        (PasteInto::Editor, _, Some(_))
            if app.docs.writer().mode() != Mode::Write && app.docs.writer().float().is_none() => {}
        (PasteInto::Editor, _, Some(text)) => {
            crate::core::app::files_apply::docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Editor(crate::core::editor::Msg::TypeStr(text.to_string())),
            );
            crate::core::app::files_apply::docs_msg(
                app,
                cmds,
                crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)),
            );
        }
        (PasteInto::Field, _, Some(text)) => drop(paste_into_field(app, cmds, &text)),
        (_, _, None) => crate::core::app::info::flash(
            app,
            "the clipboard is empty, or zendo cannot read it here",
        ),
    }
    crate::core::app::undo::commit_edits(app, cmds);
    if matches!(app.held.update(held::Ask::Answered), held::Told::Play) {
        crate::core::app::held::play_held(app, cmds);
    }
}

/// The field of the active panel: a file name, the find panel, the tree filter; none for
/// another overlay on top, such as the float (OVERLAY-5).
fn field_now(app: &App) -> Option<FieldOf> {
    use super::overlays::Panel;
    match super::overlays::active(app) {
        Panel::Overlay(Overlay::FilePrompt) => Some(FieldOf::Prompt),
        Panel::Overlay(Overlay::Find) => Some(FieldOf::Find),
        Panel::Pane(_)
            if app.docs.files().tree_view().filter.is_some()
                && crate::core::app::input::key_pane(app) == crate::keys::Pane::Tree =>
        {
            Some(FieldOf::Filter)
        }
        _ => None,
    }
}

/// A key in the field `at`: what it did; none when the field is not there.
fn field_typed(
    app: &mut App,
    cmds: &mut Commands,
    at: FieldOf,
    act: Option<&'static str>,
    k: &KeyEvent,
) -> Option<Typed> {
    let outs = crate::core::app::docs_calls::docs_update(
        app,
        cmds,
        crate::core::docs::Msg::Field {
            at,
            msg: crate::core::docs::FieldMsg::Key { act, key: *k },
        },
    );
    outs.into_iter().find_map(|o| {
        if let crate::core::docs::Out::Typed(t) = o {
            Some(t)
        } else {
            None
        }
    })
}
