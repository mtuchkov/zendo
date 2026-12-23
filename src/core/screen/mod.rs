//! The Screen and input pillar of the core (ADR 0045, docs/zendo/internals/pillars.md): the
//! panes, the keys, the mouse, the status bar and the theme. It has no group (ADR 0048, rule 3):
//! the root holds the model of each of its components, and this module only declares them.
pub mod copies;
pub(in crate::core) mod help;
pub(in crate::core) mod key_seq;
pub(crate) mod look;
pub mod pointer;
pub mod rekey;
pub(in crate::core) mod side;
pub mod status;
pub mod tips;
