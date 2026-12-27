//! The messages of the chat input of a slot, built here from the data of each kind (COMP-5, step
//! S6): the root changes and edits an input with these constructors, and builds a message of the
//! chat input itself only where it carries a type of `text` (below). A slot is an agent session,
//! or the tab of a side chat or a fork after them (ASIDE-12). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use super::Msg;
use super::conversation::{self, ComposerMsg, EditMsg};
use crate::core::shared::agent::Attachment;
use crate::core::shared::history::Sent;
use crate::keys::{ChatAct, KeyEvent};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The root still builds two messages of the input itself, with `input` and `edit`: the key of the
/// date selector and the typed char with the format of the date. Each carries a type of `text`
/// (`DateKey`, `DateFormat`): a constructor would name it in the group, a new pair of
/// the group across two top modules (step S6).
impl Msg {
    /// A message of the chat input of slot `n`: its changes.
    pub fn input(n: usize, msg: ComposerMsg) -> Msg {
        Msg::Conversation(conversation::Msg::input(n, msg))
    }

    /// A message of the edits of the chat input of slot `n`.
    pub fn edit(n: usize, msg: EditMsg) -> Msg {
        Msg::Conversation(conversation::Msg::edit(n, msg))
    }
}

/// The edits of the input: an action, a move by one row (TEXT-1 to TEXT-5).
impl Msg {
    /// An action of `[chat]` on the input of slot `n`, `width` chars wide; `history`: the messages
    /// before (HISTORY-5).
    pub fn edit_act(n: usize, act: ChatAct, width: usize, history: Vec<Sent>) -> Msg {
        Msg::edit(
            n,
            EditMsg::Act {
                act,
                width,
                history,
            },
        )
    }

    /// The cursor of the input of slot `n` goes up or down by one row, `width` chars wide, without
    /// the history (TEXT-1, HISTORY-5).
    pub fn edit_move(n: usize, up: bool, width: usize) -> Msg {
        Msg::edit(n, EditMsg::Move { up, width })
    }
}

/// The text, the chips and the context of the input.
impl Msg {
    /// A chip of `base` in the input of slot `n`, at the cursor or at the end (`at_end`): the
    /// context that it brings, its file or image (CLAUDE-20, CLAUDE-57).
    pub fn input_chip(
        n: usize,
        base: String,
        context: Option<String>,
        attach: Option<Attachment>,
        at_end: bool,
    ) -> Msg {
        let msg = ComposerMsg::AddChip {
            base,
            context,
            attach,
            at_end,
        };
        Msg::input(n, msg)
    }

    /// A long paste as a chip of the input of slot `n` (CLAUDE-42).
    pub fn input_paste_chip(n: usize, text: String) -> Msg {
        Msg::input(n, ComposerMsg::PasteChip(text))
    }

    /// `text` at the cursor of the input of slot `n`.
    pub fn input_type(n: usize, text: String) -> Msg {
        Msg::input(n, ComposerMsg::TypeStr(text))
    }

    /// `text` goes back into the input of slot `n`, before what it holds.
    pub fn input_put_back(n: usize, text: String) -> Msg {
        Msg::input(n, ComposerMsg::PutBack(text))
    }

    /// The input of slot `n` gets `text` first, with a chip of `label` that brings `context`.
    pub fn input_put_first(n: usize, text: String, label: String, context: String) -> Msg {
        let msg = ComposerMsg::PutFirst {
            text,
            label,
            context,
        };
        Msg::input(n, msg)
    }

    /// The context of the next question of the input of slot `n`.
    pub fn input_context(n: usize, context: String) -> Msg {
        Msg::input(n, ComposerMsg::Context(context))
    }

    /// The context of the input of slot `n` goes.
    pub fn input_drop_context(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::DropContext)
    }

    /// The default question of an action into the input of slot `n`, as selected text; the context
    /// is about `about` (CLAUDE-71).
    pub fn input_default(n: usize, question: String, about: &'static str) -> Msg {
        Msg::input(n, ComposerMsg::Default { question, about })
    }

    /// The text of the input of slot `n` goes; it comes back as the out of the input.
    pub fn input_take_text(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::TakeText)
    }

    /// The chips of the input of slot `n` go.
    pub fn input_clear_chips(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::ClearChips)
    }

    /// All of the input of slot `n` goes: its text, its chips and its context.
    pub fn input_clear(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::Clear)
    }

    /// The edits of the input of slot `n` become one step of its history.
    pub fn input_commit(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::Commit)
    }

    /// `c` or `x` on the selection of the input of slot `n`: it is copied, and cut (PANES-37).
    pub fn input_copy(n: usize, cut: bool) -> Msg {
        Msg::input(n, ComposerMsg::Selected { cut })
    }
}

/// The picks of the input: the file suggestions, the slash commands, the outputs.
impl Msg {
    /// The pick of the suggestions or of the outputs of the input of slot `n` goes.
    pub fn input_drop_pick(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::DropPick)
    }

    /// All picks of the input of slot `n` close.
    pub fn input_close_picks(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::ClosePicks)
    }

    /// The next pick of the input of slot `n`, of `pick`.
    pub fn input_next_pick(n: usize, pick: usize) -> Msg {
        Msg::input(n, ComposerMsg::NextPick(pick))
    }

    /// The file suggestions of the input of slot `n` follow its text; `named`: the templates
    /// that project-structure.toml names (CLAUDE-62).
    pub fn input_update_at(n: usize, named: Vec<PathBuf>) -> Msg {
        Msg::input(n, ComposerMsg::UpdateAt(named))
    }

    /// The files of the repository came for the suggestions of the input of slot `n`.
    pub fn input_files_listed(n: usize, files: Vec<PathBuf>, named: Vec<PathBuf>) -> Msg {
        Msg::input(n, ComposerMsg::FilesListed { files, named })
    }

    /// A key in the file suggestions of the input of slot `n`; `take`: the key of the next pane.
    pub fn input_key_at(n: usize, key: KeyEvent, act: Option<ChatAct>, take: bool) -> Msg {
        Msg::input(n, ComposerMsg::KeyAt { key, act, take })
    }

    /// The file suggestions of the input of slot `n` show the templates only (CLAUDE-62).
    pub fn input_pick_template(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::PickTemplate)
    }

    /// The slash commands of the input of slot `n` follow its text.
    pub fn input_update_slash(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::UpdateSlash)
    }

    /// A key in the slash commands of the input of slot `n`; `take`: the key of the next pane.
    pub fn input_key_slash(n: usize, key: KeyEvent, act: Option<ChatAct>, take: bool) -> Msg {
        Msg::input(n, ComposerMsg::KeySlash { key, act, take })
    }
}

/// What goes out of the input: the question, the message, the context, the files.
impl Msg {
    /// The question of the input of slot `n` goes out; `absent`: the files that are gone.
    pub fn input_take_question(n: usize, absent: BTreeSet<PathBuf>) -> Msg {
        Msg::input(n, ComposerMsg::TakeQuestion(absent))
    }

    /// The message for Claude Code of the input of slot `n` goes out (SESSIONS-4).
    pub fn input_take_message(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::TakeMessage)
    }

    /// The context of the input of slot `n` goes out.
    pub fn input_take_context(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::TakeContext)
    }

    /// The files and images of the input of slot `n` go out.
    pub fn input_take_attach(n: usize) -> Msg {
        Msg::input(n, ComposerMsg::TakeAttach)
    }

    /// Files and images from another input for the question that goes now from the input of slot
    /// `n` (ASIDE-7).
    pub fn input_give_attach(n: usize, attach: Vec<Attachment>) -> Msg {
        Msg::input(n, ComposerMsg::GiveAttach(attach))
    }
}
