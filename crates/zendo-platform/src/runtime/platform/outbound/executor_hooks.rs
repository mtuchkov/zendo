//! The hooks of the tests of a program over the executor (ADR 0049): the look at the disk of its
//! sources, slow or held at a point that the test knows. A test gives its services at the start
//! (`Executor::start_serving`). The platform holds no model; only the tests turn the hooks on.
use super::Executor;
use crate::core::shared::disk::{Look, Seen};
use crate::runtime::platform::route::Route;
use crate::runtime::platform::sources::Around;

impl<R: Route> Executor<R> {
    /// The look at the disk of the sources is `look`: a slow one of a test (`Sources::set_look`).
    pub fn set_look(&self, look: fn(&Look) -> Seen) {
        self.sources.borrow_mut().set_look(look);
    }

    /// Each look of the core runs inside `around`, which holds it at a point that the test knows
    /// (`Sources::hold_looks`).
    pub fn hold_looks(&self, around: Around) {
        self.sources.borrow_mut().hold_looks(around);
    }
}
