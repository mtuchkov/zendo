//! The syntaxes that a plugin refers to and that zendo does not have (SYNTAX-9). Without them, the
//! parse of a file stops in the middle, and the colors stop with it.

use std::collections::BTreeSet;
use syntect::parsing::syntax_definition::{ContextReference, MatchOperation, Pattern};
use syntect::parsing::{SyntaxDefinition, SyntaxSet};

/// The references of `def` to a syntax that `set` does not have, as the plugin file writes them.
pub fn missing(def: &SyntaxDefinition, set: &SyntaxSet) -> BTreeSet<String> {
    def.contexts
        .values()
        .flat_map(|c| c.patterns.iter())
        .flat_map(refs)
        .filter_map(|r| absent(r, set))
        .collect()
}

fn refs(p: &Pattern) -> Vec<&ContextReference> {
    match p {
        Pattern::Include(r) => vec![r],
        Pattern::Match(m) => {
            let ops: &[ContextReference] = match &m.operation {
                MatchOperation::Push(v) | MatchOperation::Set(v) => v,
                _ => &[],
            };
            ops.iter().chain(m.with_prototype.iter()).collect()
        }
    }
}

fn absent(r: &ContextReference, set: &SyntaxSet) -> Option<String> {
    match r {
        ContextReference::ByScope { scope, .. } => set
            .find_syntax_by_scope(*scope)
            .is_none()
            .then(|| format!("scope:{}", scope.build_string())),
        ContextReference::File { name, .. } => set
            .find_syntax_by_name(name)
            .is_none()
            .then(|| name.clone()),
        _ => None,
    }
}
