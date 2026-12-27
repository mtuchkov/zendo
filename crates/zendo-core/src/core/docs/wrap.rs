//! The news and the commands of the children of the docs group as those of the group (COMP-5),
//! so that the root names only its child: `Msg::docs(library::News::..)` (issue #304). Each
//! `impl` is written by hand: the search of the code sees an `impl` as an item, not one that a
//! macro writes.
use super::{Cmd, News, PlainMsg};
use crate::core::shared::{backup_io, editor_io as editor, large_read as large, writes_io};
use crate::core::shared::{
    base_git as base_pick, find_io as find, library_io as library, link_io as link_open,
    tree_io as tree,
};
use crate::core::shared::{tabs_io as tabs, work_io as work};

impl From<editor::News> for News {
    fn from(news: editor::News) -> Self {
        News::Editor(news)
    }
}

impl From<large::News> for News {
    fn from(news: large::News) -> Self {
        News::Large(news)
    }
}

impl From<tabs::News> for News {
    fn from(news: tabs::News) -> Self {
        News::Tabs(news)
    }
}

impl From<writes_io::News> for News {
    fn from(news: writes_io::News) -> Self {
        News::Writes(news)
    }
}

impl From<work::News> for News {
    fn from(news: work::News) -> Self {
        News::Work(news)
    }
}

impl From<find::News> for News {
    fn from(news: find::News) -> Self {
        News::Find(news)
    }
}

impl From<tree::News> for News {
    fn from(news: tree::News) -> Self {
        News::Tree(news)
    }
}

impl From<library::News> for News {
    fn from(news: library::News) -> Self {
        News::Library(news)
    }
}

impl From<backup_io::News> for News {
    fn from(news: backup_io::News) -> Self {
        News::Conflicts(news)
    }
}

impl From<base_pick::Answer> for News {
    fn from(answer: base_pick::Answer) -> Self {
        News::Base(answer)
    }
}

impl From<link_open::News> for News {
    fn from(news: link_open::News) -> Self {
        News::Link(news)
    }
}

impl From<base_pick::Cmd> for Cmd {
    fn from(cmd: base_pick::Cmd) -> Self {
        Cmd::Base(cmd)
    }
}

impl From<link_open::Cmd> for Cmd {
    fn from(cmd: link_open::Cmd) -> Self {
        Cmd::Link(cmd)
    }
}

impl From<backup_io::Cmd> for Cmd {
    fn from(cmd: backup_io::Cmd) -> Self {
        Cmd::Conflicts(cmd)
    }
}

impl From<writes_io::Cmd> for Cmd {
    fn from(cmd: writes_io::Cmd) -> Self {
        Cmd::Writes(cmd)
    }
}

impl From<work::Cmd> for Cmd {
    fn from(cmd: work::Cmd) -> Self {
        Cmd::Work(cmd)
    }
}

impl From<editor::Cmd> for Cmd {
    fn from(cmd: editor::Cmd) -> Self {
        Cmd::Editor(cmd)
    }
}

impl From<find::Cmd> for Cmd {
    fn from(cmd: find::Cmd) -> Self {
        Cmd::Find(cmd)
    }
}

impl From<tree::Cmd> for Cmd {
    fn from(cmd: tree::Cmd) -> Self {
        Cmd::Tree(cmd)
    }
}

impl From<library::Cmd> for Cmd {
    fn from(cmd: library::Cmd) -> Self {
        Cmd::Library(cmd)
    }
}

impl From<large::Cmd> for Cmd {
    fn from(cmd: large::Cmd) -> Self {
        Cmd::Large(cmd)
    }
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;

impl From<PlainMsg> for News {
    fn from(msg: PlainMsg) -> Self {
        News::Plain(Box::new(msg))
    }
}
