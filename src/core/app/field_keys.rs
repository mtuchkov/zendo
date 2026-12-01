//! The keys of every one-line text field: find, search, the tree filter, a file name. The field
//! does the text; the app does the clipboard (TEXT-1, TEXT-2, TEXT-3).
use super::*;
use crate::text::field::Typed;

/// The field that a key goes to.
pub(crate) type FieldOf = crate::core::docs::FieldAt;

impl App {
    /// A key in a field: the keys of `[textbox]`, then typing, deleting and the arrows.
    /// `Some(changed)` when the field took the key; `None` when the view of the field does it.
    pub(crate) fn field_key(&mut self, k: &KeyEvent, field: FieldOf) -> Option<bool> {
        self.field_action(k, field).or_else(|| match field_typed(self, field, None, k)? {
            Typed::Changed => Some(true),
            Typed::Not => None,
            _ => Some(false),
        })
    }

    /// A key of `[textbox]` in a field, with the clipboard. `None` when the key has no action there.
    pub(crate) fn field_action(&mut self, k: &KeyEvent, field: FieldOf) -> Option<bool> {
        let act = self.keys.get::<crate::keys::FieldAct>(k)?.name();
        let typed = field_typed(self, field, Some(act), k)?;
        if typed != Typed::Not {
            self.did(crate::keys::Pane::Field, act);
        }
        match typed {
            Typed::Not => None,
            Typed::Changed => Some(true),
            Typed::Moved => Some(false),
            Typed::Copy(t) => {
                self.pointer.copy(t);
                Some(false)
            }
            Typed::Cut(t) => {
                self.pointer.copy(t);
                Some(true)
            }
            Typed::Paste => {
                // The text goes into the field when the runtime has read the clipboard.
                // The input that comes before the answer waits, so that it acts after the paste.
                self.held.hold(self.now.instant);
                self.out.push(Cmd::ReadClipboard { into: PasteInto::Field });
                Some(false)
            }
        }
    }

    /// A paste from the terminal into the field that has the keys now; false when no field has
    /// them (TEXT-3).
    pub(crate) fn paste_into_field(&mut self, text: &str) -> bool {
        let Some(at) = field_now(self) else { return false };
        self.docs_msg(crate::core::docs::Msg::Field { at, msg: crate::core::docs::FieldMsg::Paste(text.to_string()) });
        match super::overlays::active(self) {
            super::overlays::Panel::Overlay(Overlay::Find) => self.docs_msg(crate::core::docs::Msg::Find(crate::app::FindMsg::Run)),
            super::overlays::Panel::Overlay(_) => {}
            super::overlays::Panel::Pane(_) => drop(super::tree::tree(self, crate::app::TreeMsg::FilterChanged)),
        }
        true
    }

    /// The clipboard came for the paste key. Without a clipboard of the system, the last text
    /// that zendo copied goes (TEXT-2). `files`: the files that the text names, for the chat.
    pub(crate) fn clipboard(&mut self, into: PasteInto, image: Option<PathBuf>, text: Option<String>, files: Option<Vec<PathBuf>>) {
        let own = text.is_none();
        let text = text.or_else(|| self.pointer.last_copy());
        match (into, image, text) {
            // An image on the clipboard is an attachment; text may be dropped files.
            (PasteInto::Chat, Some(path), _) => self.attach_pasted_image(path),
            // The text that zendo copied itself: the runtime tells whether it names files.
            (PasteInto::Chat, None, Some(text)) if own => self.paste_into_chat(text),
            (PasteInto::Chat, None, Some(text)) => self.pasted_into_chat(&text, files),
            (PasteInto::Chat, None, None) => {}
            (PasteInto::Editor, _, Some(text)) => {
                self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::TypeStr(text.to_string())));
                self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(self.now.instant)));
            }
            (PasteInto::Field, _, Some(text)) => drop(self.paste_into_field(&text)),
            (_, _, None) => self.flash("the clipboard is empty, or zendo cannot read it here"),
        }
        self.commit_edits();
        if self.held.answered() {
            crate::app::held::play_held(self);
        }
    }
}

/// The field of the active panel: a file name, the find panel, the tree filter; none for
/// another overlay on top, such as the float (OVERLAY-5).
fn field_now(app: &App) -> Option<FieldOf> {
    use super::overlays::Panel;
    match super::overlays::active(app) {
        Panel::Overlay(Overlay::FilePrompt) => Some(FieldOf::Prompt),
        Panel::Overlay(Overlay::Find) => Some(FieldOf::Find),
        Panel::Pane(_) if app.docs.files.filtering() && app.key_pane() == crate::keys::Pane::Tree => Some(FieldOf::Filter),
        _ => None,
    }
}

/// A key in the field `at`: what it did; none when the field is not there.
fn field_typed(app: &mut App, at: FieldOf, act: Option<&'static str>, k: &KeyEvent) -> Option<Typed> {
    let outs = app.docs.update(crate::core::docs::Msg::Field { at, msg: crate::core::docs::FieldMsg::Key { act, key: *k } });
    outs.into_iter().find_map(|o| if let crate::core::docs::Out::Typed(t) = o { Some(t) } else { None })
}
