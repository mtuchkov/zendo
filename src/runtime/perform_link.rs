//! The commands of the search of a link (docs/zendo/panes/links.md, ADR 0031): the comments of a
//! line of code from the cache of the highlight, the search of the target of a link on the disk,
//! and the web address for the program of the system.
use crate::core::app::Msg;
use crate::core::link_open::{Cmd as LinkOpenCmd, LinkAsk, News, Opening};
use crate::docs::link_find::Bases;
use std::env;
use std::path::{Path, PathBuf};

/// A command of the search of a link: the opener of the context gives a web address to the program
/// of the system (`text::clipboard::open_outside`, or the opener of a test), and its cache of the
/// view has the highlight of the code that the screen shows (LINK-5). The answer goes to the
/// search of the link (COMP-6).
pub(super) fn link_open(ask: LinkOpenCmd, context: &super::perform::Context) -> Vec<Msg> {
    let answer = match ask {
        LinkOpenCmd::Find { ticket, or, ask } => News::Found {
            ticket,
            or,
            opening: find_link(&ask),
        },
        LinkOpenCmd::Comments { ticket, code } => News::Comments {
            ticket,
            spans: context
                .decor
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .comments((&code.lang, code.every), &code.hashes, code.line),
        },
        LinkOpenCmd::Open(target) => {
            let failure = (context.opener)(Path::new(&target))
                .err()
                .map(|error| error.to_string());
            News::Opened { target, failure }
        }
    };
    vec![Msg::LinkOpen(answer)]
}

/// The first candidate of the link whose target is there, in the texts in their order (LINK-3).
/// The home folder is the one of the user of the process.
fn find_link(ask: &LinkAsk) -> Option<Opening> {
    let home = env::var_os("HOME").map(PathBuf::from);
    let bases = Bases {
        dirs: &ask.dirs,
        notes: &ask.notes,
        home: home.as_deref(),
        doc: ask.doc.as_deref(),
    };
    ask.found
        .iter()
        .find_map(|found| super::link_resolve::resolve(found, &bases))
}
