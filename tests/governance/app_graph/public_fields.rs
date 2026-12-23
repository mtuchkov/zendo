//! The key `graph_public_model_fields` of the app graph
//! ([ADR 0048](../../../docs/architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md),
//! rule 1: opaque modules). A module that owns state keeps the fields of its model private and
//! exposes `pub fn`s, so that Rust privacy makes the model an opaque type of Elm (PILLAR-4).
//!
//! An item is a field of a struct of `src/core` that is state (`decisions::state`: a model, a type
//! with an `update`, or a struct of its component or of `shared` that the state holds in a field
//! and that owns behaviour or keeps a private field; a plain value record, a message and what only
//! an enum or a message holds are no state), without the unit tests, whose visibility reaches
//! outside the module that declares the struct: `pub`, `pub(crate)`, `pub(super)` or `pub(in
//! <path>)`, also where it reaches no further than the component, since rule 1 holds for each
//! module. `pub(self)` and `pub(in <that module>)` reach only the module and its children and do
//! not count. The goal is 0: the key only goes down.

use std::collections::BTreeSet;

use super::nodes::{Index, Source, walk};
use super::{Graph, Item, top};

/// The visibility of a field of a struct of `module` as the code writes it, with its line; none
/// for a field that the module keeps: private, `pub(self)`, or `pub(in <the module>)`.
fn visible(vis: &syn::Visibility, module: &[String]) -> Option<(String, usize)> {
    match vis {
        syn::Visibility::Public(token) => Some(("pub".to_string(), token.span.start().line)),
        syn::Visibility::Restricted(r) => {
            let path: Vec<String> = r
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            let from_crate = path.strip_prefix(&["crate".to_string()]).unwrap_or(&path);
            if path == ["self"] || from_crate == module {
                return None;
            }
            let within = if r.in_token.is_some() { "in " } else { "" };
            let text = format!("pub({within}{})", path.join("::"));
            Some((text, r.pub_token.span.start().line))
        }
        _ => None,
    }
}

/// The name of the field `n` of a struct: its name, or its index in a tuple struct.
fn name(field: &syn::Field, n: usize) -> String {
    field
        .ident
        .as_ref()
        .map_or_else(|| n.to_string(), ToString::to_string)
}

/// The structs of `src/core` in `sources` that keep a field from the rest of the code: a field
/// that `visible` does not open (`decisions::state`).
pub fn closed(index: &Index, sources: &[Source]) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    for source in sources.iter().filter(|s| top(&s.module) == "core") {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Struct(s) = item else {
                return;
            };
            let kept = s.fields.iter().any(|f| visible(&f.vis, module).is_none());
            let node = index.place(module, &s.ident.to_string());
            found.extend(node.filter(|_| kept));
        });
    }
    found
}

/// The items of `graph_public_model_fields` in `sources`: the open fields of the state.
pub fn public_model_fields(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let state = &graph.state;
    let mut found = Vec::new();
    for source in sources.iter().filter(|s| top(&s.module) == "core") {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Struct(model) = item else {
                return;
            };
            let Some(node) = index.place(module, &model.ident.to_string()) else {
                return;
            };
            if !state.contains(&node) {
                return;
            }
            let fields = model.fields.iter().enumerate();
            let open =
                fields.filter_map(|(n, field)| Some((n, field, visible(&field.vis, module)?)));
            found.extend(open.map(|(n, field, (vis, line))| Item {
                at: format!("{}:{line}", source.file),
                what: format!("{}.{}", graph.nodes[node].id(), name(field, n)),
                detail: vis,
                fix: format!(
                    "make the field private, and give the readers a `pub fn` of `{}` (ADR 0048, rule 1)",
                    model.ident
                ),
            }));
        });
    }
    found
}
