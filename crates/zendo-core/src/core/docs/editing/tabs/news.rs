//! What the runtime tells the tabs of the agent sessions, as the message of the tabs of one
//! session, and the question whose files the tabs of a session show: the docs group routes them
//! and names no child of the tabs (COMP-2, ADR 0048).
use super::{Msg, News, SessionMsg, whose};
use crate::core::shared::tab_row::Files;

/// The agent session that the news is for, and the message that it gives the tabs of that
/// session (TABS-21, TABS-22, TABS-29).
pub fn for_session(news: News) -> (usize, SessionMsg) {
    match news {
        News::Whose {
            session,
            ticket,
            files,
            facts,
            rules,
        } => {
            let found = whose::Msg::Found {
                ticket,
                files,
                facts,
                rules,
            };
            (session, SessionMsg::Whose(found))
        }
        News::Files {
            session,
            ticket,
            files,
        } => (session, SessionMsg::Files { ticket, files }),
    }
}

impl Msg {
    /// The tabs of agent session `session` show the files `files` now: a question whose files
    /// they are, unless the latest one named them (TABS-21, TABS-22).
    pub(in crate::core::docs) fn follow(session: usize, files: Files) -> Msg {
        let msg = SessionMsg::Whose(whose::Msg::Follow(files));
        Msg::Of { session, msg }
    }
}
