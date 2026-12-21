//! The values of the calls (issue #254, second shape): the type that a method or a free function
//! of the program gives, so that a field read or a method call on the value of a call reads that
//! type, as through a field chain (`seen(pass).view().scroll()`, `app.pointer.view().sel()`).
//!
//! The value of a method call has a type where the graph knows the type of the receiver and the
//! methods of that name in the `impl` blocks of that type, also of a trait, agree on one type of
//! the code: a plain path, through `&`, `&mut`, `Box`, `Rc` and `Arc`, or `Self`, which is the
//! type of the block. The value of a call of a free function of the program, a query of the root
//! too, has a type in the same way. The graph does not guess: a name that two blocks or two
//! functions give different types, a type parameter of the block or of the function, an
//! associated type (`Self::Target`), an option, a result, a tuple, a `Vec`, an `impl Trait`, a
//! default method of a trait, a method of the unit tests, and an associated function
//! (`T::new(..)`) give no type.
//!
//! A parent reads its direct child freely only through a view or a query (decision of
//! 2026-12-18). The value of a view is not free: a read on a type of the program that it gives
//! counts (`Pointer::view() -> Gesture`, then `.sel()`). A query of a model gives a fact
//! (`queries.rs`): its value has no type for the graph, so a read on it adds no edge, also where
//! the fact is a type of the child.

use std::collections::{BTreeMap, BTreeSet};

use super::Graph;
use super::edges::{Edge, EdgeKind};
use super::nodes::{Index, Kind, Source, inner_path, walk};
use super::queries::{methods, queries};
use super::reads::Reads;
use super::tea::is_view;
use super::type_marks::Has;
use crate::core_update::of_tests;

/// The node of the type that each method gives, under the node of its type and its name, and that
/// each free function gives, under the node of the free code of its module and its name; none
/// where the graph cannot know one type.
#[derive(Default)]
pub struct Returns {
    methods: BTreeMap<(usize, String), Option<usize>>,
    functions: BTreeMap<(usize, String), Option<usize>>,
}

/// A function of the program: the module and the generics of its block, the node of its `Self`,
/// and its signature.
struct Function<'a> {
    module: &'a [String],
    outer: Option<&'a syn::Generics>,
    this: Option<usize>,
    sig: &'a syn::Signature,
}

impl Returns {
    pub fn of(index: &Index, sources: &[Source]) -> Self {
        let mut returns = Self::default();
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                returns.item(index, item, module);
            });
        }
        returns
    }

    fn item(&mut self, index: &Index, item: &syn::Item, module: &[String]) {
        match item {
            syn::Item::Fn(f) => {
                let function = Function {
                    module,
                    outer: None,
                    this: None,
                    sig: &f.sig,
                };
                let free = index.free(module);
                free.into_iter().for_each(|free| {
                    let given = function.given(index);
                    put(&mut self.functions, (free, f.sig.ident.to_string()), given);
                });
            }
            syn::Item::Impl(block) => self.block(index, block, module),
            _ => {}
        }
    }

    /// The methods of an `impl` block that take `self`, but those of the unit tests.
    fn block(&mut self, index: &Index, block: &syn::ItemImpl, module: &[String]) {
        let this = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
        let Some(this) = this else { return };
        let methods = block.items.iter().filter_map(|item| match item {
            syn::ImplItem::Fn(f) if !of_tests(&f.attrs) && f.sig.receiver().is_some() => {
                Some(&f.sig)
            }
            _ => None,
        });
        for sig in methods {
            let function = Function {
                module,
                outer: Some(&block.generics),
                this: Some(this),
                sig,
            };
            let given = function.given(index);
            put(&mut self.methods, (this, sig.ident.to_string()), given);
        }
    }

    /// The queries of the models give a fact (`queries.rs`), which the parent reads freely
    /// (decision of 2026-12-18): their value has no type for the graph.
    pub fn forget(&mut self, queries: &BTreeSet<(usize, String)>) {
        let facts = queries.iter().map(|query| (query.clone(), None));
        self.methods.extend(facts);
    }

    /// The node of the type that the method `name` of the type `node` gives.
    pub fn method(&self, node: usize, name: &str) -> Option<usize> {
        self.methods.get(&(node, name.to_string())).copied()?
    }

    /// The node of the type that the free function `name` of the free code `free` gives.
    pub fn function(&self, free: usize, name: &str) -> Option<usize> {
        self.functions.get(&(free, name.to_string())).copied()?
    }
}

impl Function<'_> {
    /// The node of the type that the function gives: none for a type parameter, an associated
    /// type, or a type that is no node.
    fn given(&self, index: &Index) -> Option<usize> {
        let syn::ReturnType::Type(_, ty) = &self.sig.output else {
            return None;
        };
        let path = inner_path(ty)?;
        let generic = |g: &syn::Generics| g.type_params().any(|p| p.ident == path[0]);
        let unknown = self
            .outer
            .into_iter()
            .chain([&self.sig.generics])
            .any(generic);
        let associated = path[0] == "Self" && path.len() > 1;
        let node = index.resolve(self.module, &path, self.this)?;
        (!unknown && !associated && index.nodes[node].kind != Kind::Free).then_some(node)
    }
}

/// The queries of the models (`queries.rs`), with the edges `has` of `edges`, but the views: a
/// view gives what the screen draws, and a read on its value counts (decision of 2026-12-18).
pub fn queries_of(
    index: &Index,
    models: &BTreeSet<usize>,
    sources: &[Source],
    edges: &BTreeMap<Edge, (String, usize)>,
) -> BTreeSet<(usize, String)> {
    let mut has: Has = BTreeMap::new();
    let held = edges.keys().filter(|e| e.kind == EdgeKind::Has);
    held.for_each(|e| has.entry(e.from).or_default().push(e.to));
    let graph = Graph {
        nodes: index.nodes.clone(),
        models: models.clone(),
        ..Graph::default()
    };
    let views = methods(index, sources, &|_, sig| is_view(sig));
    let queries = queries(&graph, index, sources, &has);
    queries.difference(&views).cloned().collect()
}

/// Puts `given` under `key`; two values that differ give none.
fn put(
    map: &mut BTreeMap<(usize, String), Option<usize>>,
    key: (usize, String),
    given: Option<usize>,
) {
    map.entry(key)
        .and_modify(|had| *had = had.filter(|&n| Some(n) == given))
        .or_insert(given);
}

impl Reads<'_> {
    /// The node of the value of a method call: the type that the method gives, on a receiver
    /// whose type the graph knows.
    pub(super) fn returned(&self, call: &syn::ExprMethodCall) -> Option<usize> {
        let receiver = self.chain(&call.receiver)?;
        self.returns.method(receiver, &call.method.to_string())
    }

    /// The node of the value of a call of a free function of the program (`seen(pass)`), also of
    /// a query of the root (`query::bg(app)`): a read on it reads that type, as the read through
    /// a field does (COMP-2).
    pub(super) fn called(&self, call: &syn::ExprCall) -> Option<usize> {
        let syn::Expr::Path(p) = &*call.func else {
            return None;
        };
        let path: Vec<String> = p
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        // A `use … as b` renames the function: its name is the last name of the path it brings.
        let path = self.index.expand(self.module, &path);
        let free = self.index.resolve(self.module, &path, self.this)?;
        let free = (self.index.nodes[free].kind == Kind::Free).then_some(free)?;
        self.returns.function(free, path.last()?)
    }
}
