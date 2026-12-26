//! The hooks of the tests of a program over the loop of the platform (ADR 0049): a test of the
//! program above the platform tells the loop what watches it, and the loop tells it each wait and
//! each step. Only the tests turn the hooks on; a hook names std and the platform only.
use std::any::Any;
use std::sync::RwLock;
use tokio::time::Instant;

/// What watches the loop in a test of a program.
pub trait Watch: Send + Sync {
    /// The loop begins to wait: the times of its timers, the time when it last did the work of
    /// the services, and whether a frame is on its way to the terminal.
    fn waits(&self, timers: [Option<Instant>; 4], kept: Instant, on_way: bool);
    /// The test records the steps of the loop.
    fn recording(&self) -> bool;
    /// The subscriptions of the model, as text, while the test records.
    fn subs(&self, subs: Vec<String>);
    /// What the record keeps of the program `app`: its state, as text.
    fn state_of(&self, app: &dyn Any) -> Vec<String>;
    /// `update` ran; `seen` is its message and the state before it, while the test records.
    fn updated(&self, app: &dyn Any, seen: Option<(String, Vec<String>)>, kind: &'static str);
    /// A step of the program returned `commands`, as text, while the test records.
    fn asked(&self, commands: Vec<String>);
}

/// What watches the loops of the tests of this process.
static WATCH: RwLock<Option<&'static dyn Watch>> = RwLock::new(None);

/// The loops of the tests of this process tell `watch` what they do.
pub fn watch(watch: &'static dyn Watch) {
    *WATCH.write().unwrap() = Some(watch);
}

/// What watches the loop, if a test set it.
pub(crate) fn watcher() -> Option<&'static dyn Watch> {
    *WATCH.read().unwrap()
}

/// What watches the loop while a test records its steps.
pub(crate) fn recorder() -> Option<&'static dyn Watch> {
    watcher().filter(|watch| watch.recording())
}
