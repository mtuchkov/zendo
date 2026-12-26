//! The way of the unit tests of the core to a kept pillar: a test builds the world that no message
//! of the root makes, as `new::tests` builds the model (MODEL-3). Only this module of the tests
//! reaches the inner value of a `Kept`.
use crate::core::app::App;
use crate::core::{agent, docs};

/// A unit test of the core changes the agent group past the copy: a test of the pillar builds a
/// thread with chosen items, or gives the group a message and drops its out-messages, the world of
/// a test that no message of the root makes (MODEL-3).
pub(in crate::core) fn agent_in(app: &mut App) -> &mut agent::Agent {
    &mut app.agent.0
}

/// A unit test of the core changes the docs group past the copy: it gives the group a message and
/// drops its out-messages, the world of a test that no message of the root makes (MODEL-3).
pub(in crate::core) fn docs_in(app: &mut App) -> &mut docs::Docs {
    &mut app.docs.0
}
