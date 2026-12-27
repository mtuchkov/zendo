//! The messages of the children of the editing group that only the docs group sends: what the
//! storage group and the navigation group ask of the editors, of the work and of the large
//! documents, and the news of the runtime for them (COMP-3, COMP-6, COMP-7).
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::{editor, large, tabs, work};
use crate::core::shared::own_text::Kept;
use crate::core::shared::{editor_io, large_read, tabs_io, work_io};
use crate::text::markdown;
use crate::text::shared::Shared;
use std::path::PathBuf;

impl Msg {
    /// Read mode: zendo wrote `text` to `path`; the note pane that holds it takes it.
    pub(in crate::core::docs) fn editor_rebase(path: PathBuf, text: Shared) -> Msg {
        Msg::Editor(editor::Msg::Rebase { path, text })
    }

    /// The user chose the version `text` of the document `path` over the text of zendo (WRITE-29).
    pub(in crate::core::docs) fn editor_take(path: PathBuf, text: String) -> Msg {
        Msg::Editor(editor::Msg::Take { path, text })
    }

    /// The stored history `kept` of the document goes on (UNDO-4, UNDO-6, UNDO-15).
    pub(in crate::core::docs) fn editor_resume(kept: Kept) -> Msg {
        let (log, text) = (kept.log, kept.text);
        Msg::Editor(editor::Msg::Resume { log, text })
    }

    /// The history goes to the store: the editor gives it (UNDO-4).
    pub(in crate::core::docs) fn editor_history() -> Msg {
        Msg::Editor(editor::Msg::History)
    }

    /// The blocks of the document `path` that its open made (DOC-9): the rows of the model take
    /// them as they are.
    pub(in crate::core::docs) fn editor_blocks(path: PathBuf, kept: Box<markdown::Kept>) -> Msg {
        Msg::Editor(editor::Msg::Blocks { path, kept })
    }

    /// The file `old` is `new` now: the editors that hold it follow it.
    pub(in crate::core::docs) fn editor_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Editor(editor::Msg::Moved { old, new })
    }

    /// What the runtime tells the editor (COMP-6).
    pub(in crate::core::docs) fn editor_news(news: editor_io::News) -> Msg {
        Msg::Editor(editor::Msg::News(news))
    }

    /// The file `old` is `new` now: the visit follows it.
    pub(in crate::core::docs) fn work_visit_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Work(work::Msg::VisitMoved { old, new })
    }

    /// What the runtime tells the work (COMP-6).
    pub(in crate::core::docs) fn work_news(news: work_io::News) -> Msg {
        Msg::Work(work::Msg::News(news))
    }

    /// What the runtime tells the large documents (COMP-6).
    pub(in crate::core::docs) fn large_news(news: large_read::News) -> Msg {
        Msg::Large(large::Msg::News(news))
    }

    /// What the runtime tells the tabs (COMP-6).
    pub(in crate::core::docs) fn tabs_news(news: tabs_io::News) -> Msg {
        Msg::Tabs(tabs::Msg::News(news))
    }
}
