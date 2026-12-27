//! The messages of the base window and of the search of a link that the root sends, built here so
//! that it names no message of a child of the group (COMP-5, step S6, D-S6-1): each one calls the
//! constructor of the navigation group (COMP-2). Each one is written by hand: the search of the
//! code sees a function as an item, not one that a macro writes.
use crate::core::docs::navigation;
use crate::core::docs::{Msg, News};
use crate::core::shared::field_msg::FieldMsg;
use crate::core::shared::link_ask::{CodeLine, NoLink};
use crate::keys::{ListAct, QuestionAct};
use std::path::PathBuf;

impl Msg {
    /// A click: on the name of the worktree changed view of the checkout `dir` of the repository
    /// `root`, as `(root, dir)`, or elsewhere (none) (FILES-91).
    pub fn base_click(on: Option<(PathBuf, PathBuf)>) -> Msg {
        Msg::Navigation(navigation::Msg::base_click(on))
    }

    /// A key elsewhere, or a change of the view or of the session: the name of the view is no
    /// button any more (FILES-91).
    pub fn base_disarm() -> Msg {
        Msg::Navigation(navigation::Msg::base_disarm())
    }

    /// A click on the row `row` of the base window (FILES-92).
    pub fn base_row(row: usize) -> Msg {
        Msg::Navigation(navigation::Msg::base_row(row))
    }

    /// A click off the base window: it closes.
    pub fn base_close() -> Msg {
        Msg::Navigation(navigation::Msg::base_close())
    }

    /// A key or a paste in the base window: the key with its actions of `[textbox]`, `[list]` and
    /// `[question]` (KEYMAP-2, TEXT-1).
    pub fn base_key(field: FieldMsg, list: Option<ListAct>, answer: Option<QuestionAct>) -> Msg {
        Msg::Navigation(navigation::Msg::base_key(field, list, answer))
    }

    /// Ask for the target of the link at the char of each text, while the user is `here`, in an
    /// agent session with a document on the screen: `doc` is the document of the texts, `checkout`
    /// the checkout of the session and `notes` the folder of the notes, `or` what the key does
    /// where no link is, and `code` the highlight of the line of the texts in a code file (LINK-1,
    /// LINK-5, LINK-7, LINK-8).
    pub fn link_ask(
        texts: Vec<(String, usize)>,
        doc: Option<PathBuf>,
        (checkout, notes): (PathBuf, PathBuf),
        or: NoLink,
        code: Option<CodeLine>,
        here: (usize, Option<PathBuf>),
    ) -> Msg {
        Msg::Navigation(navigation::Msg::link_ask(
            texts,
            doc,
            (checkout, notes),
            or,
            code,
            here,
        ))
    }

    /// What the runtime tells the group while the user is `here`, in an agent session with a
    /// document on the screen: an answer to the search of a link opens only where the user asked
    /// it (LINK-8, TICKET-1).
    pub fn news_here(news: News, here: (usize, Option<PathBuf>)) -> Msg {
        match news {
            News::Link(news) => Msg::Navigation(navigation::Msg::link_news(news, here)),
            news => Msg::News(news),
        }
    }
}
