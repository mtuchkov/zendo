//! The messages of the base window and of the search of a link as the navigation group takes
//! them, built here for the constructors of the docs group, so that the docs group names no
//! message of a child of the navigation group (COMP-2, COMP-5, D-S6-1). Each one is written by
//! hand: the search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::navigation::Msg;
use crate::core::docs::navigation::{base_pick, link_open};
use crate::core::shared::field_msg::FieldMsg;
use crate::core::shared::link_ask::{CodeLine, NoLink};
use crate::keys::{ListAct, QuestionAct};
use std::path::PathBuf;

impl Msg {
    /// A click: on the name of the worktree changed view of the checkout `dir` of the repository
    /// `root`, as `(root, dir)`, or elsewhere (none) (FILES-91).
    pub(in crate::core::docs) fn base_click(on: Option<(PathBuf, PathBuf)>) -> Msg {
        let label = on.map(|(root, dir)| base_pick::Label { root, dir });
        Msg::BasePick(base_pick::Msg::Click(label))
    }

    /// A key elsewhere, or a change of the view or of the session: the name of the view is no
    /// button any more (FILES-91).
    pub(in crate::core::docs) fn base_disarm() -> Msg {
        Msg::BasePick(base_pick::Msg::Disarm)
    }

    /// A click on the row `row` of the base window (FILES-92).
    pub(in crate::core::docs) fn base_row(row: usize) -> Msg {
        Msg::BasePick(base_pick::Msg::Row(row))
    }

    /// A click off the base window: it closes.
    pub(in crate::core::docs) fn base_close() -> Msg {
        Msg::BasePick(base_pick::Msg::Close)
    }

    /// A key or a paste in the base window: the key with its actions of `[textbox]`, `[list]` and
    /// `[question]` (KEYMAP-2, TEXT-1).
    pub(in crate::core::docs) fn base_key(
        field: FieldMsg,
        list: Option<ListAct>,
        answer: Option<QuestionAct>,
    ) -> Msg {
        Msg::BasePick(match field {
            FieldMsg::Key { act, key } => base_pick::Msg::Key {
                key,
                field: act,
                list,
                answer,
            },
            FieldMsg::Paste(text) => base_pick::Msg::Paste(text),
        })
    }

    /// Ask for the target of the link at the char of each text, while the user is `here`, in an
    /// agent session with a document on the screen: `doc` is the document of the texts, `checkout`
    /// the checkout of the session and `notes` the folder of the notes, `or` what the key does
    /// where no link is, and `code` the highlight of the line of the texts in a code file (LINK-1,
    /// LINK-5, LINK-7, LINK-8).
    pub(in crate::core::docs) fn link_ask(
        texts: Vec<(String, usize)>,
        doc: Option<PathBuf>,
        (checkout, notes): (PathBuf, PathBuf),
        or: NoLink,
        code: Option<CodeLine>,
        here: (usize, Option<PathBuf>),
    ) -> Msg {
        let msg = link_open::Msg::Ask {
            texts,
            doc,
            checkout,
            notes,
            or,
            code,
        };
        Msg::LinkOpen { msg, here }
    }

    /// An answer to the search of a link while the user is `here`, in an agent session with a
    /// document on the screen: it opens only where the user asked it (LINK-8, TICKET-1).
    pub(in crate::core::docs) fn link_news(
        news: link_open::News,
        here: (usize, Option<PathBuf>),
    ) -> Msg {
        Msg::LinkOpen {
            msg: link_open::Msg::News(news),
            here,
        }
    }
}
