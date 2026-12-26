//! The outlet of a mechanism of the platform: where it sends what it found, so that it names no
//! owner of the answer (PILLAR-18). The runtime root gives the sink of the owner, which wraps the
//! answer into the message of the root once (ADR 0043, COMP-6).

/// Where a mechanism sends its answers `T`.
pub trait Outlet<T>: Send + Sync {
    /// The answer goes on; false when no one reads it any more.
    fn send(&self, answer: T) -> bool;

    /// No one reads the answers any more: a source that tells into this outlet ends.
    fn is_closed(&self) -> bool;
}
