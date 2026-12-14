//! The constructor of the message of the docs group (COMP-5).
use crate::core::app::Msg;
use crate::core::{docs, editor, work};

// COMP-5: the root wraps the news of a child of the docs group, or the news of the group, into
// its message for the group.
#[test]
fn the_news_of_the_docs_group_is_a_message_of_the_root() {
    assert!(matches!(
        Msg::docs(work::News::DiffFailed(3)),
        Msg::Docs(docs::News::Work(work::News::DiffFailed(3)))
    ));
    let news = docs::News::Editor(editor::News::Spare("room".to_string()));
    assert!(matches!(
        Msg::docs(news),
        Msg::Docs(docs::News::Editor(editor::News::Spare(_)))
    ));
}
