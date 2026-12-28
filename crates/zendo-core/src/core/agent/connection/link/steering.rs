//! What the agent can do with a message during a turn, from the profile of the agent and from
//! what it announced (INTER-1, CLAUDE-78, CLAUDE-79): a decision of the link, which knows both.
use crate::core::shared::agent::Steering;
use crate::core::shared::profile::Kind;

/// The steering of the agent of the profile kind `kind`, named `name`, that announced the hold of
/// the adapter of zendo in the version `zendo`, and steering requests at all with `steers`. The
/// profile decides; for an agent command of the user, its name and `steers` do (CLAUDE-14).
pub fn steering_of(kind: Kind, name: Option<&str>, zendo: Option<u32>, steers: bool) -> Steering {
    let name = name.unwrap_or_default().to_lowercase();
    // The pinned adapter of Codex takes a steering request (CLAUDE-79); the adapter of an agent
    // command of the user named `codex` must announce it.
    let (kind, steers) = match kind {
        Kind::Other if name.contains("codex") => (Kind::Codex, steers),
        Kind::Other if name.contains("claude") => (Kind::Claude, steers),
        Kind::Codex => (Kind::Codex, true),
        kind => (kind, steers),
    };
    match kind {
        _ if zendo.is_some_and(|v| v >= 1) => Steering::Hold,
        Kind::Claude => Steering::NoAdapter,
        Kind::Codex if steers => Steering::NextStep,
        _ => Steering::Cannot,
    }
}

#[cfg(test)]
#[path = "steering_tests.rs"]
mod tests;
