//! The news of the runtime for the children of the navigation group, as the messages that the
//! docs group gives it (COMP-6). Each one is written by hand: the search of the code sees a
//! function as an item, not one that a macro writes.
use crate::core::docs::navigation::{Msg, base_pick, find, tree};

impl Msg {
    /// What the runtime tells the find panel: the answers of its worker, the titles of files, the
    /// file of its preview (FIND-36).
    pub(in crate::core::docs) fn find_news(news: find::News) -> Msg {
        Msg::Find(find::Msg::News(news))
    }

    /// What the runtime tells the file tree: the answer of a scan, `project-structure.toml`
    /// (ADR 0009).
    pub(in crate::core::docs) fn tree_news(news: tree::News) -> Msg {
        Msg::Tree(tree::Msg::News(news))
    }

    /// What git told the base window (FILES-91 to FILES-95).
    pub(in crate::core::docs) fn base_answer(answer: base_pick::Answer) -> Msg {
        Msg::BasePick(base_pick::Msg::Answer(answer))
    }
}
