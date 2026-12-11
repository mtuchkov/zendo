//! The models of the agents that zendo uses for small jobs: `[name_models]` and `[hint_models]`.
use super::profile::Kind;
use std::collections::BTreeMap;

/// The model of `models` for an agent of `kind`, else `haiku` for Claude and `luna` for Codex.
pub(super) fn model_of(models: &BTreeMap<String, String>, kind: Kind) -> Option<String> {
    let (id, default) = match kind {
        Kind::Claude => ("claude", Some("haiku")),
        Kind::Codex => ("codex", Some("luna")),
        Kind::Other => ("other", None),
    };
    let name = models.get(id).map(String::as_str).or(default)?;
    (!name.trim().is_empty()).then(|| name.trim().to_string())
}
