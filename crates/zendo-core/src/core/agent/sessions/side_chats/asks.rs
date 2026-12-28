//! The forks that the tabs ask for: the ticket and the session of each ask, and the check of the
//! copy that comes (TICKET-1, FORK-25).
use super::{Out, SideChats};
use crate::core::shared::agent::{ForkParent, SentTexts};

/// The last fork that a tab asked for: its ticket, the session that it copies, and the texts that
/// the thread sent last, one of which the copy ends with (TICKET-1, FORK-25).
#[derive(Clone, Debug)]
pub(super) struct Asked {
    ticket: u64,
    from: String,
    last: SentTexts,
}

impl SideChats {
    /// The fork of the session `from` for the tab `key`, with a new ticket that the tab keeps as
    /// its last ask with the texts `last` that the thread sent last; none for a tab that is not
    /// open (FORK-13, TICKET-1).
    pub(super) fn ask_fork(
        &mut self,
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
        last: SentTexts,
    ) -> Option<Out> {
        let ticket = self.tickets + 1;
        let side = self.get_mut(&key)?;
        side.asked = Some(Asked {
            ticket,
            from: from.clone(),
            last,
        });
        self.tickets = ticket;
        Some(Out::Fork {
            key,
            from,
            servers_of,
            read_only,
            ticket,
        })
    }

    /// The copy of the session `from` came for the tab `key` as the answer `ticket`: it opens when
    /// it answers the last ask of the tab and copies the session of that ask, and, where the agent
    /// tells its parent, when that is the session of the ask and the copy ends with a text that the
    /// thread sent (FORK-25); none for an answer that the tab waits for no more, of a closed tab or
    /// an earlier ask (TICKET-1).
    pub(super) fn forked(
        &self,
        key: &str,
        ticket: u64,
        from: &str,
        told: Option<&ForkParent>,
    ) -> Option<Out> {
        let asked = self
            .get(key)?
            .asked
            .as_ref()
            .filter(|a| a.ticket == ticket)?;
        let key = key.to_string();
        let parent = told.is_none_or(|t| t.parent == asked.from && ends_with_sent(t, &asked.last));
        Some(if asked.from == from && parent {
            Out::ForkCame(key)
        } else {
            Out::ForkOfOther(key)
        })
    }
}

/// The last user message that the agent told of a copy matches one of the texts `sent` that the
/// thread sent last, with the whitespace collapsed: one starts the other, as the agent cuts the
/// message to 200 code points and adds to a text the links of its files and the texts that went
/// with it in one message; a replayed user message holds it anywhere, as the replay joins the
/// messages that come one after the other. A message that the agent could not read, or a thread
/// that knows no text, checks nothing (FORK-25).
fn ends_with_sent(told: &ForkParent, sent: &SentTexts) -> bool {
    let words = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(last) = told.last_user.as_deref().map(words) else {
        return true;
    };
    let same = |t: &String| {
        let t = words(t);
        let starts = t.starts_with(&last) || last.starts_with(&t);
        !t.is_empty() && (starts || sent.replayed && t.contains(&last))
    };
    sent.texts.is_empty() || sent.texts.iter().any(same)
}
