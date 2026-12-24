//! The rows of the items of a chat thread with no theme (MODEL-7): the transcript lays them
//! (`transcript::lay`), and the view gives the rows their colors and the time of a run.
#[cfg(test)]
pub(in crate::core) use crate::core::agent::transcript::lay::{
    agent_inked, question_of, user_inked,
};
