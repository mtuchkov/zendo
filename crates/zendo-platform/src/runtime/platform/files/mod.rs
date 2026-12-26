//! The shared mechanisms of the files: the watches of the folders and of the tree, the walks, the
//! given paths of the events, and the load of the plugin syntaxes.
pub(in crate::runtime) mod folder_watch;
pub(in crate::runtime) mod given_paths;
pub mod syntax_load;
pub mod tree_walk;
pub mod tree_watch;
#[cfg(any(test, feature = "testing"))]
pub(crate) mod tree_watch_hooks;
pub(crate) mod tree_watcher;
pub(in crate::runtime) mod tree_watching;

use super::{outlet, sources};
