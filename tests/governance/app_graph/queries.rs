//! The queries of the models (pattern 4 of docs/guides/elm-refactoring.md): the methods through
//! which a parent reads its direct child (decision of 2026-12-18). A query takes facts and gives a
//! fact, not a model: a value of std, or a value of a type of the child or of `shared` that holds
//! no borrow, no trait and no function, and reaches no model, no type that the model holds, and no
//! type of another component. A read through a method that gives a part of the model, a type of
//! another component, or that takes a callback stays a read: the graph does not follow the value
//! of a method nor the parameter of a closure, so the read of the method is the only edge that
//! shows it.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use super::nodes::{Index, Source, inner_path, walk};
use super::tea::owner;
use super::tea_paths::changes;
use super::{Graph, component};

/// The types that each type holds in a field or in a variant: the edges `has`.
pub type Has = BTreeMap<usize, Vec<usize>>;

/// The value types of std (and the date of `chrono`) that a query may give: a flag, a number, a
/// char, a text, a path, an instant, a system time, a duration and a date.
const FACTS: [&str; 24] = [
    "bool",
    "char",
    "str",
    "String",
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
    "f32",
    "f64",
    "Path",
    "PathBuf",
    "Instant",
    "SystemTime",
    "Duration",
    "NaiveDate",
];

/// The types of std that a query may give when each type that they carry is a fact.
const HOLDERS: [&str; 7] = [
    "Option", "Result", "Vec", "BTreeSet", "BTreeMap", "HashSet", "HashMap",
];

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

/// `from` and the types under it through the edges `has`.
fn reach(has: &Has, from: usize) -> BTreeSet<usize> {
    let (mut seen, mut next) = (BTreeSet::from([from]), vec![from]);
    while let Some(n) = next.pop() {
        let held = has.get(&n).into_iter().flatten().copied();
        next.extend(held.filter(|h| seen.insert(*h)));
    }
    seen
}

/// Finds a trait object, an `impl` trait or a function pointer in a type.
#[derive(Default)]
struct Opaque(bool);

impl<'ast> Visit<'ast> for Opaque {
    fn visit_type(&mut self, ty: &'ast syn::Type) {
        use syn::Type::{BareFn, ImplTrait, TraitObject};
        self.0 |= matches!(ty, TraitObject(_) | ImplTrait(_) | BareFn(_));
        visit::visit_type(self, ty);
    }
}

/// True for a struct or an enum that is no value: it has a lifetime, or a field that holds a
/// trait object, an `impl` trait or a function.
fn no_value(item: &syn::Item) -> bool {
    let (generics, fields): (&syn::Generics, Vec<&syn::Field>) = match item {
        syn::Item::Struct(s) => (&s.generics, s.fields.iter().collect()),
        syn::Item::Enum(e) => (
            &e.generics,
            e.variants.iter().flat_map(|v| &v.fields).collect(),
        ),
        _ => return false,
    };
    let mut opaque = Opaque::default();
    fields.iter().for_each(|f| opaque.visit_type(&f.ty));
    generics.lifetimes().next().is_some() || opaque.0
}

/// What the facts need to know of the types of the program.
struct Types<'g> {
    has: &'g Has,
    /// The structs and the enums that are no value (`no_value`).
    no_value: BTreeSet<usize>,
    /// The named fields of each struct that another module can read: a private field is no door.
    open_fields: BTreeSet<(usize, String)>,
    /// The type aliases, by their module and their name.
    aliases: BTreeMap<(Vec<String>, String), syn::Type>,
}

impl<'g> Types<'g> {
    fn of(index: &Index, sources: &[Source], has: &'g Has) -> Self {
        let mut types = Types {
            has,
            no_value: BTreeSet::new(),
            open_fields: BTreeSet::new(),
            aliases: BTreeMap::new(),
        };
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                types.add(index, item, module);
            });
        }
        types
    }

    fn add(&mut self, index: &Index, item: &syn::Item, module: &[String]) {
        let name = match item {
            syn::Item::Type(t) => {
                let place = (module.to_vec(), t.ident.to_string());
                self.aliases.insert(place, (*t.ty).clone());
                return;
            }
            syn::Item::Struct(s) => &s.ident,
            syn::Item::Enum(e) => &e.ident,
            _ => return,
        };
        let Some(node) = index.resolve(module, &[name.to_string()], None) else {
            return;
        };
        if no_value(item) {
            self.no_value.insert(node);
        }
        if let syn::Item::Struct(s) = item {
            let open = s
                .fields
                .iter()
                .filter(|f| !matches!(f.vis, syn::Visibility::Inherited));
            let names = open.filter_map(|f| f.ident.as_ref().map(ToString::to_string));
            self.open_fields.extend(names.map(|n| (node, n)));
        }
    }
}

/// What decides whether a type of a method of the model `model` in `module` is a fact.
struct Facts<'g> {
    graph: &'g Graph,
    index: &'g Index,
    types: &'g Types<'g>,
    module: &'g [String],
    model: usize,
    /// The model and each type that it holds: a copy of one is a part of the model.
    part: &'g BTreeSet<usize>,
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

    /// True if the type `path` is a fact: a local alias of a fact, a value of the child or of
    /// `shared`, a fact of std, or a holder of std of facts. A name that an alias of another
    /// module has is none: the graph does not follow it.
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
        let name = last.ident.to_string();
        let local = (path.segments.len() == 1)
            .then(|| {
                self.types
                    .aliases
                    .get(&(self.module.to_vec(), name.clone()))
            })
            .flatten();
        if let Some(ty) = local {
            return carried.is_empty() && self.fact(ty, behind);
        }
        if self.types.aliases.keys().any(|(_, alias)| *alias == name) {
            return false;
        }
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        match self.index.resolve(self.module, &names, Some(self.model)) {
            Some(node) => !behind && facts && self.value(node),
            None if FACTS.contains(&name.as_str()) => carried.is_empty(),
            None => HOLDERS.contains(&name.as_str()) && facts,
        }
    }

    /// True if `node` and each type that it holds belong to the component of the model or to
    /// `shared`, are no model and no type that the model holds, and are values.
    fn value(&self, node: usize) -> bool {
        let home = component(&self.graph.nodes[self.model].module);
        reach(self.types.has, node).into_iter().all(|n| {
            let of = component(&self.graph.nodes[n].module);
            (of == home || of == Some("shared"))
                && !self.graph.models.contains(&n)
                && !self.part.contains(&n)
                && !self.types.no_value.contains(&n)
        })
    }

    /// True if `sig` is a query: it takes `&self` and facts, has no type parameter, changes
    /// nothing that it gets, and gives a fact.
    fn query(&self, sig: &syn::Signature) -> bool {
        let by_ref = sig
            .receiver()
            .is_some_and(|r| r.reference.is_some() && r.mutability.is_none());
        let mut lifetimes = sig.generics.params.iter();
        let plain = lifetimes.all(|p| matches!(p, syn::GenericParam::Lifetime(_)));
        let takes = sig.inputs.iter().all(|input| match input {
            syn::FnArg::Receiver(_) => true,
            syn::FnArg::Typed(t) => self.fact(&t.ty, false),
        });
        let gives = match &sig.output {
            syn::ReturnType::Type(_, ty) => self.fact(ty, false),
            syn::ReturnType::Default => false,
        };
        by_ref && plain && takes && !changes(sig) && gives
    }
}

/// The queries of the models: each method of a model, in the code of the component of the model,
/// that is a query, but one of the name of a field of the model that another module can read: a
/// read of the field would pass as the query.
pub fn queries(
    graph: &Graph,
    index: &Index,
    sources: &[Source],
    has: &Has,
) -> BTreeSet<(usize, String)> {
    let types = Types::of(index, sources, has);
    let parts: BTreeMap<usize, BTreeSet<usize>> =
        graph.models.iter().map(|&m| (m, reach(has, m))).collect();
    let keep = |module: &[String], node: usize, sig: &syn::Signature| {
        let of = owner(module);
        let own = of.is_some() && of == owner(&graph.nodes[node].module);
        let Some(part) = parts.get(&node).filter(|_| own) else {
            return false;
        };
        let facts = Facts {
            graph,
            index,
            types: &types,
            module,
            model: node,
            part,
        };
        facts.query(sig)
    };
    let queries = methods(index, sources, &keep);
    queries.difference(&types.open_fields).cloned().collect()
}
