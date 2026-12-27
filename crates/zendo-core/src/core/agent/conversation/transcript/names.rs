//! The names of the agent sessions, as the threads see them (NAMES-1, NAMES-2, NAMES-10, COMP-8):
//! the conversation of a session is the question for its name, and a session is due for a name
//! once its conversation has a question of the user and a complete agent message. The threads
//! decide both on their own items; the names of the sessions decide when the question goes.
use super::Threads;
use crate::core::shared::agent::{NameMsg, NameOut, name_prompt, session_key};

impl Threads {
    /// The answer of the threads to `msg`: the question for a name, with no thread none; the
    /// sessions that are due for a name.
    pub fn names(&self, msg: NameMsg) -> Option<NameOut> {
        match msg {
            NameMsg::Question { n, id, taken } => {
                let t = self.get(&session_key(n))?;
                let prompt = name_prompt(&taken, &t.items);
                Some(NameOut::Ask { n, id, prompt })
            }
            NameMsg::Due(unnamed) => {
                let due = unnamed.into_iter().filter_map(|(n, id)| {
                    let t = self.get(&session_key(n))?;
                    let size = t.items.told(t.busy.is_some()).size_to_name()?;
                    Some((n, id, size, t.busy))
                });
                Some(NameOut::Due(due.collect()))
            }
        }
    }
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
