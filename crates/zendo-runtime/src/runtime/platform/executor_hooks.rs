//! The hooks of the tests of a program over the executor (ADR 0049): the test reaches the
//! workers and the sources of the executor, to give them a fake agent, a slow walk or a hold of
//! the looks. The platform holds no model; only the tests turn the hooks on.
use super::Executor;
use crate::runtime::platform::route::Route;
use crate::runtime::platform::sources::Sources;
use std::cell::RefMut;

impl<R: Route> Executor<R> {
    /// The workers of the executor, for a hook of a test.
    pub fn services_mut(&self) -> RefMut<'_, R::Services> {
        self.services.borrow_mut()
    }

    /// The sources of the executor, for a hook of a test.
    pub fn sources_mut(&self) -> RefMut<'_, Sources<R::Sub>> {
        self.sources.borrow_mut()
    }
}
