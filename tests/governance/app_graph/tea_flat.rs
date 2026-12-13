//! The TEA key `tea_flat_messages` of the app graph (issues #223, #243): a parent wraps the
//! message of each child (COMP-5). A variant of the `Msg` or the `Cmd` of a parent wraps a child
//! when one field carries a message of the child and no other field holds a type of another
//! component; any other variant is flat.

use std::collections::BTreeSet;

use syn::visit::Visit;

use super::edges::{EdgeKind, Paths};
use super::nodes::{Index, Kind, Source, inner_path, walk};
use super::tea::{children, enum_of, owner, parents};
use super::{Graph, Item};

/// The names that end the messages and the commands of a component. The `Out` of a child goes up
/// to its parent, so a variant of the parent that carries it is flat (COMP-5).
const MESSAGES: [&str; 2] = ["Msg", "Cmd"];

/// The messages of the components `kids`: each enum of a kid whose name ends with one of
/// `MESSAGES`, and each enum of the same kid that one of them carries directly, such as an answer
/// (`lsp::News` in `lsp::Msg::News`). A struct, a model too, is none. The limit of the measure:
/// any enum of a kid with such a name passes, a data enum too, and a variant of the parent that
/// carries it beside data of its own (`Foo { x: u32, _d: tips::Msg }`) has the shape of a command
/// with data of the root (`Cmd::Tips { ask, layers }`).
fn messages_of(graph: &Graph, kids: &BTreeSet<String>) -> BTreeSet<usize> {
    let kid = |n: usize| owner(&graph.nodes[n].module).filter(|c| kids.contains(*c));
    let an_enum = |n: usize| graph.nodes[n].kind == Kind::Enum && !graph.models.contains(&n);
    let named = |n: &usize| {
        MESSAGES
            .iter()
            .any(|end| graph.nodes[*n].name.ends_with(end))
    };
    let all = (0..graph.nodes.len()).filter(|&n| an_enum(n) && kid(n).is_some());
    let named: BTreeSet<usize> = all.filter(named).collect();
    let carried = graph.edges.keys().filter(|e| {
        let from_a_message = e.kind == EdgeKind::Has && named.contains(&e.from);
        from_a_message && an_enum(e.to) && kid(e.to) == kid(e.from)
    });
    let carried: Vec<usize> = carried.map(|e| e.to).collect();
    named.into_iter().chain(carried).collect()
}

/// COMP-5 (#243): true if the variant `v` of the enum of `parent` in `module` wraps a message of
/// a child: one field carries one of `messages`, also in a `Box`, an `Rc` or an `Arc`, and no other
/// field holds a type of a component other than `parent`, such as a model or a message of a
/// component; a type of `shared` is of no component. The other fields carry data of the parent
/// beside the message (`Cmd::Tips { ask, layers }`).
fn wraps_a_child(
    graph: &Graph,
    index: &Index,
    (module, parent): (&[String], &str),
    v: &syn::Variant,
    messages: &BTreeSet<usize>,
) -> bool {
    let carries = |f: &syn::Field| {
        let path = inner_path(&f.ty);
        let found = path.and_then(|p| index.resolve(module, &p, None));
        found.is_some_and(|n| messages.contains(&n))
    };
    let of_a_component = |f: &syn::Field| {
        let mut paths = Paths::default();
        paths.visit_type(&f.ty);
        let mut types = paths
            .0
            .iter()
            .filter_map(|(p, _)| index.resolve(module, p, None));
        types.any(|n| owner(&graph.nodes[n].module).is_some_and(|c| c != parent))
    };
    let Some(at) = v.fields.iter().position(carries) else {
        return false;
    };
    let others = v.fields.iter().enumerate().filter(|(i, _)| *i != at);
    !others.map(|(_, f)| f).any(of_a_component)
}

/// COMP-5: the variants of the `Msg` and the `Cmd` of each parent that wrap no message of a
/// child (`wraps_a_child`).
pub fn flat(graph: &Graph, index: &Index, sources: &[Source]) -> Vec<Item> {
    let parents = parents(graph);
    let mut found = Vec::new();
    let parent_names: BTreeSet<&String> = parents.values().flatten().collect();
    for p in parent_names {
        let messages = messages_of(graph, &children(&parents, p));
        let enums = ["Msg", "Cmd"].map(|name| enum_of(graph, index, p, name));
        for n in enums.into_iter().flatten() {
            let node = &graph.nodes[n];
            let holds = sources
                .iter()
                .filter(|s| node.module.starts_with(&s.module));
            let Some(source) = holds.max_by_key(|s| s.module.len()) else {
                continue;
            };
            walk(&source.tree.items, &source.module, &mut |item, module| {
                let syn::Item::Enum(e) = item else { return };
                if module != node.module.as_slice() || e.ident != node.name {
                    return;
                }
                let wraps =
                    |v: &&syn::Variant| wraps_a_child(graph, index, (module, p), v, &messages);
                for v in e.variants.iter().filter(|v| !wraps(v)) {
                    found.push(Item {
                        at: format!("{}:{}", source.file, v.ident.span().start().line),
                        what: format!("{}::{}", node.id(), v.ident),
                        detail: "flat".into(),
                        fix: format!(
                            "move `{}` into the `{}` of the child of `{p}` that handles it, and wrap that `{}` in one variant (COMP-5)",
                            v.ident, node.name, node.name
                        ),
                    });
                }
            });
        }
    }
    found
}
