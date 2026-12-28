//! The Machine setup pillar of the core (ADR 0045, docs/zendo/internals/pillars.md): the questions
//! about the machine, such as the trust of the hooks, the syntaxes, a newer zendo, the limit of the
//! watches, and the settings of the run with the question at the quit. It has no group (ADR 0048,
//! rule 3): the root holds the model of each of its components, and this module only declares
//! them.
pub mod codex_trust;
pub mod run_settings;
pub mod syntax_ask;
pub mod version;
pub mod watch_limit;
