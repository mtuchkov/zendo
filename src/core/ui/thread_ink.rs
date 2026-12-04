//! The rows of the items of a chat thread with no theme (MODEL-7): the transcript lays them
//! (`transcript::lay`), and the view gives the rows their colors and the time of a run.
pub(crate) use crate::core::transcript::lay::question_of;
#[cfg(test)]
pub(crate) use crate::core::transcript::lay::{agent_inked, user_inked};
