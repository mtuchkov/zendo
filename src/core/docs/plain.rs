//! The messages of the docs group in plain data, which cross the threads of the runtime: the root
//! `Msg` is `Send`, and a message of the read view can carry rows in an `Rc` (CORE-3, issue #188).
//! The group takes a plain message as the message that it names (COMP-5).
use super::{FieldAt, FieldMsg, Follow, Msg, News, large};
use crate::core::{conflicts, editor, find, library, logs, tabs, tree, work, writes};
use crate::text::shared as text_shared;
use std::path::PathBuf;

/// A message of the docs group in plain data: each variant is the one of `Msg` with its name; a
/// message of the read view goes to the editor in plain data (`editor::Msg::Read`).
#[derive(Debug)]
pub enum PlainMsg {
    Library(library::Msg),
    Editor(editor::Msg),
    Find(find::Msg),
    Tree(tree::Msg),
    Work(work::Msg),
    Writes(writes::Msg),
    Logs(logs::Msg),
    Tabs(tabs::Msg),
    MoveRefused(String),
    Large(large::Msg),
    News(News),
    TreeMove {
        old: PathBuf,
        target: PathBuf,
        asked: bool,
    },
    Field {
        at: FieldAt,
        msg: FieldMsg,
    },
    Write {
        path: PathBuf,
        body: text_shared::Shared,
        new: bool,
    },
    Conflicts(conflicts::Msg),
    KeepLog {
        rel: String,
    },
    Moved {
        old: PathBuf,
        new: PathBuf,
        follow: Follow,
    },
}

impl From<Msg> for PlainMsg {
    fn from(msg: Msg) -> Self {
        match msg {
            Msg::Library(msg) => PlainMsg::Library(msg),
            Msg::Editor(msg) => PlainMsg::Editor(msg),
            Msg::Reader(msg) => PlainMsg::Editor(editor::Msg::Read(Box::new(msg.into()))),
            Msg::Find(msg) => PlainMsg::Find(msg),
            Msg::Tree(msg) => PlainMsg::Tree(msg),
            Msg::Work(msg) => PlainMsg::Work(msg),
            Msg::Writes(msg) => PlainMsg::Writes(msg),
            Msg::Logs(msg) => PlainMsg::Logs(msg),
            Msg::Tabs(msg) => PlainMsg::Tabs(msg),
            Msg::MoveRefused(words) => PlainMsg::MoveRefused(words),
            Msg::Large(msg) => PlainMsg::Large(msg),
            Msg::News(news) => PlainMsg::News(news),
            Msg::TreeMove { old, target, asked } => PlainMsg::TreeMove { old, target, asked },
            Msg::Field { at, msg } => PlainMsg::Field { at, msg },
            Msg::Write { path, body, new } => PlainMsg::Write { path, body, new },
            Msg::Conflicts(msg) => PlainMsg::Conflicts(msg),
            Msg::KeepLog { rel } => PlainMsg::KeepLog { rel },
            Msg::Moved { old, new, follow } => PlainMsg::Moved { old, new, follow },
        }
    }
}

impl From<PlainMsg> for Msg {
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Library(msg) => Msg::Library(msg),
            PlainMsg::Editor(msg) => Msg::Editor(msg),
            PlainMsg::Find(msg) => Msg::Find(msg),
            PlainMsg::Tree(msg) => Msg::Tree(msg),
            PlainMsg::Work(msg) => Msg::Work(msg),
            PlainMsg::Writes(msg) => Msg::Writes(msg),
            PlainMsg::Logs(msg) => Msg::Logs(msg),
            PlainMsg::Tabs(msg) => Msg::Tabs(msg),
            PlainMsg::MoveRefused(words) => Msg::MoveRefused(words),
            PlainMsg::Large(msg) => Msg::Large(msg),
            PlainMsg::News(news) => Msg::News(news),
            PlainMsg::TreeMove { old, target, asked } => Msg::TreeMove { old, target, asked },
            PlainMsg::Field { at, msg } => Msg::Field { at, msg },
            PlainMsg::Write { path, body, new } => Msg::Write { path, body, new },
            PlainMsg::Conflicts(msg) => Msg::Conflicts(msg),
            PlainMsg::KeepLog { rel } => Msg::KeepLog { rel },
            PlainMsg::Moved { old, new, follow } => Msg::Moved { old, new, follow },
        }
    }
}
