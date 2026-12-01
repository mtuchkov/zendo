//! The edit actions that the rich editors share: the note in write mode, the float and the chat
//! input (TEXT-4, TEXT-5, TEXT-6), and undo and redo (UNDO-1). Paste stays with each of them: the chat takes images and files.
use super::Pointer;
use crate::text::editor::Editor;

/// An action of the keymap on a rich editor: `Some(true)` when the text changed, `Some(false)`
/// when only the cursor or the clipboard did, `None` when it is no shared action.
pub(crate) fn rich_action(e: &mut Editor, a: &str, pointer: &mut Pointer) -> Option<bool> {
    let (changed, copied) = rich_edit(e, a)?;
    if let Some(text) = copied {
        pointer.copy(text);
    }
    Some(changed)
}

/// A shared action on a rich editor, and the text that it copies: `Some((changed, copied))`;
/// `None` when it is no shared action, or copies with no selection.
pub fn rich_edit(e: &mut Editor, a: &str) -> Option<(bool, Option<String>)> {
    let changed = match a {
        "copy" => return Some((false, Some(e.selected_text()?))),
        "cut" => {
            let text = e.selected_text()?;
            return Some((e.delete_selection(), Some(text)));
        }
        "bold" => mark(e, |e| e.wrap_marks("**", "**")),
        "italic" => mark(e, |e| e.wrap_marks("*", "*")),
        "underline" => mark(e, |e| e.wrap_marks("<u>", "</u>")),
        "delete_word" => mark(e, |e| e.delete_selection_or(Editor::delete_word_back)),
        "undo" => e.undo(),
        "redo" => e.redo(),
        _ => return e.line_move(a).then_some((false, None)),
    };
    Some((changed, None))
}

fn mark(e: &mut Editor, f: impl FnOnce(&mut Editor)) -> bool {
    f(e);
    true
}
