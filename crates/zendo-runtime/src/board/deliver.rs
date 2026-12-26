//! The claim of a delivery and the text of a message for the agent (BOARD-1, BOARD-8, BOARD-11).

use super::Journal;
use crate::core::shared::board::{Event, How};
use crate::text::session_ids::owner_of;

impl Journal {
    /// Claim the delivery of `id` to session `r`. True when this claim is the first of the pair;
    /// a named channel of the sender in `reply_to` takes `r` in (BOARD-8).
    pub fn claim(&self, id: &str, r: usize, how: How) -> bool {
        let r = self.transact(|st| {
            if st.claimed(id, r).is_some() {
                return Err(());
            }
            let mut ev = vec![Event::Claim {
                msg: id.to_string(),
                to: r,
                how,
            }];
            if let Some(m) = st.msg(id)
                && let Some(ch) = m.reply_to.as_ref().filter(|c| owner_of(c) == Some(m.from))
            {
                ev.push(Event::Invite {
                    repo: m.repo.clone(),
                    channel: ch.clone(),
                    session: r,
                });
            }
            Ok(ev)
        });
        matches!(r, Ok(Ok(_)))
    }

    /// The turn of session `r` that took the initiations `ids` ended (BOARD-9).
    pub fn land(&self, ids: &[String], r: usize) {
        let ev: Vec<Event> = ids
            .iter()
            .map(|id| Event::Landed {
                msg: id.clone(),
                to: r,
            })
            .collect();
        if !ev.is_empty() {
            let _ = self.append(&ev);
        }
    }
}
