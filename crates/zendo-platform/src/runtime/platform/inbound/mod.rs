//! All that comes into the queue of the loop: the sources of the subscriptions, the writer of the
//! documents, which answers through the queue, and the outlet of a mechanism.
pub mod outlet;
pub mod sources;
pub mod writer;

#[cfg(test)]
use super::test_route;
use super::{folder_watch, route, tree_walk, tree_watch, tree_watcher};
