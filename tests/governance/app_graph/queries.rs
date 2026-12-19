//! The queries of the models (pattern 4 of docs/guides/elm-refactoring.md): the methods through
//! which a parent reads its direct child (decision of 2026-12-18). A query gives a fact, not a
//! model: a value of std, or a value of a type of the component of the child that holds no
//! borrow and reaches no model and no type outside the component. A read through a method that
//! gives a part of the model, or a type of another component, stays a read: the graph does not
//! follow the value of a method, so the read of the method is the only edge that shows it.

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::edges::EdgeKind;
use super::nodes::{Index, Source, inner_path, walk};
use super::tea::owner;
use super::tea_paths::changes;

/// The value types of std that a query may give: a flag, a number, a char, a text, a path, an
/// instant and a duration.
const FACTS: [&str; 22] = [
    "bool", "char", "str", "String", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16",
    "i32", "i64", "i128", "isize", "f32", "f64", "Path", "PathBuf", "Instant", "Duration",
];

/// The types of std that a query may give when each type that they carry is a fact.
const HOLDERS: [&str; 3] = ["Option", "Result", "Vec"];

/// The methods of the program that `keep` takes, each with its type: `keep` gets the module of
/// the `impl`, the type and the signature.
pub fn methods(
    index: &Index,
    sources: &[Source],
    keep: &dyn Fn(&[String], usize, &syn::Signature) -> bool,
) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let syn::Item::Impl(block) = item else { return };
            let resolved = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
            let Some(node) = resolved else { return };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if keep(module, node, &f.sig) => Some(f.sig.ident.to_string()),
                _ => None,
            });
            found.extend(fns.map(|name| (node, name)));
        });
    }
    found
}

/// What decides whether the value of a method of the model `model` in `module` is a fact.
struct Facts<'g> {
    graph: &'g Graph,
    index: &'g Index,
    module: &'g [String],
    model: usize,
    /// The types that each type holds in a field or in a variant.
    has: &'g BTreeMap<usize, Vec<usize>>,
    /// The types with a lifetime: they hold a borrow.
    borrowed: &'g BTreeSet<usize>,
}

impl Facts<'_> {
    /// True if `ty` is a fact; `behind` is true behind a reference, where only std may be.
    fn fact(&self, ty: &syn::Type, behind: bool) -> bool {
        match ty {
            syn::Type::Reference(r) => self.fact(&r.elem, true),
            syn::Type::Paren(p) => self.fact(&p.elem, behind),
            syn::Type::Group(g) => self.fact(&g.elem, behind),
            syn::Type::Tuple(t) => t.elems.iter().all(|e| self.fact(e, behind)),
            syn::Type::Slice(s) => self.fact(&s.elem, behind),
            syn::Type::Array(a) => self.fact(&a.elem, behind),
            syn::Type::Path(p) if p.qself.is_none() => self.path(&p.path, behind),
            _ => false,
        }
    }

    /// True if the type `path` is a fact: a type of the component of the model by value, a fact
    /// of std, or a holder of std of facts.
    fn path(&self, path: &syn::Path, behind: bool) -> bool {
        let Some(last) = path.segments.last() else {
            return false;
        };
        let carried: Vec<&syn::GenericArgument> = match &last.arguments {
            syn::PathArguments::None => Vec::new(),
            syn::PathArguments::AngleBracketed(a) => a.args.iter().collect(),
            syn::PathArguments::Parenthesized(_) => return false,
        };
        let facts = carried.iter().all(|arg| match arg {
            syn::GenericArgument::Type(t) => self.fact(t, behind),
            _ => false,
        });
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let name = last.ident.to_string();
        match self.index.resolve(self.module, &names, Some(self.model)) {
            Some(node) => !behind && facts && self.own_value(node),
            None if FACTS.contains(&name.as_str()) => carried.is_empty(),
            None => HOLDERS.contains(&name.as_str()) && facts,
        }
    }

    /// True if `node` and each type that it holds, also through other types, is a type of the
    /// component of the model, no model, and holds no borrow.
    fn own_value(&self, node: usize) -> bool {
        let own = owner(&self.graph.nodes[self.model].module);
        let (mut seen, mut next) = (BTreeSet::from([node]), vec![node]);
        while let Some(n) = next.pop() {
            let fits = owner(&self.graph.nodes[n].module) == own
                && !self.graph.models.contains(&n)
                && !self.borrowed.contains(&n);
            if !fits {
                return false;
            }
            let held = self.has.get(&n).into_iter().flatten().copied();
            next.extend(held.filter(|h| seen.insert(*h)));
        }
        true
    }

    /// True if `sig` is a query: it takes `&self`, changes nothing that it gets, and gives a
    /// fact.
    fn query(&self, sig: &syn::Signature) -> bool {
        let by_ref = sig
            .receiver()
            .is_some_and(|r| r.reference.is_some() && r.mutability.is_none());
        let gives = match &sig.output {
            syn::ReturnType::Type(_, ty) => self.fact(ty, false),
            syn::ReturnType::Default => false,
        };
        by_ref && !changes(sig) && gives
    }
}

/// The types of the program that `keep` takes from their item, by their name in their module.
fn types(
    index: &Index,
    sources: &[Source],
    keep: &dyn Fn(&syn::Item) -> Vec<String>,
) -> BTreeSet<(usize, String)> {
    let mut found = BTreeSet::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            let name = match item {
                syn::Item::Struct(s) => &s.ident,
                syn::Item::Enum(e) => &e.ident,
                _ => return,
            };
            let Some(node) = index.resolve(module, &[name.to_string()], None) else {
                return;
            };
            found.extend(keep(item).into_iter().map(|kept| (node, kept)));
        });
    }
    found
}

/// The named fields of each struct that another module can read: a private field is no door.
fn open_fields(item: &syn::Item) -> Vec<String> {
    let syn::Item::Struct(s) = item else {
        return Vec::new();
    };
    let open = s
        .fields
        .iter()
        .filter(|f| !matches!(f.vis, syn::Visibility::Inherited));
    open.filter_map(|f| f.ident.as_ref().map(ToString::to_string))
        .collect()
}

/// A mark for a struct or an enum with a lifetime.
fn lifetime(item: &syn::Item) -> Vec<String> {
    let generics = match item {
        syn::Item::Struct(s) => &s.generics,
        syn::Item::Enum(e) => &e.generics,
        _ => return Vec::new(),
    };
    let marked = generics.lifetimes().next().is_some();
    marked.then(String::new).into_iter().collect()
}

/// The queries of the models: each method of a model, in the code of the component of the model,
/// that is a query, but one of the name of a field of the model that another module can read: a
/// read of the field would pass as the query.
pub fn queries(graph: &Graph, index: &Index, sources: &[Source]) -> BTreeSet<(usize, String)> {
    let mut has: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let held = graph.edges.keys().filter(|e| e.kind == EdgeKind::Has);
    held.for_each(|e| has.entry(e.from).or_default().push(e.to));
    let borrowed = types(index, sources, &lifetime);
    let borrowed: BTreeSet<usize> = borrowed.into_iter().map(|(n, _)| n).collect();
    let own = |module: &[String], node: usize| {
        let of = owner(module);
        graph.models.contains(&node) && of.is_some() && of == owner(&graph.nodes[node].module)
    };
    let keep = |module: &[String], node: usize, sig: &syn::Signature| {
        let facts = Facts {
            graph,
            index,
            module,
            model: node,
            has: &has,
            borrowed: &borrowed,
        };
        own(module, node) && facts.query(sig)
    };
    let fields = types(index, sources, &open_fields);
    let queries = methods(index, sources, &keep);
    queries.difference(&fields).cloned().collect()
}
