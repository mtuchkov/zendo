//! What the runtime tells the tabs of the agent sessions, as the message of the tabs of one
//! session: the docs group routes it and names no child of the tabs (COMP-2, ADR 0048).
use super::{News, SessionMsg, whose};

impl News {
    /// The agent session that the news is for, and the message that it gives the tabs of that
    /// session (TABS-21, TABS-22).
    pub fn for_session(self) -> (usize, SessionMsg) {
        let News::Whose {
            session,
            ticket,
            files,
            facts,
            rules,
        } = self;
        let found = whose::Msg::Found {
            ticket,
            files,
            facts,
            rules,
        };
        (session, SessionMsg::Whose(found))
    }
}
