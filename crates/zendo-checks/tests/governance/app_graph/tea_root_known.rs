//! What the scan of the key `tea_edges_through_the_root` (`tea_root.rs`, issue #301) knows of the
//! code, and what it finds in a function of the root (`tea_root_scan.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::iter::successors;

use super::Graph;
use super::nodes::{Index, Kind, inner_path};
use super::tea::{children, owner, parents};
use crate::core_update::of_tests;

/// A function of the root: a free function by its module and its name, or a method of a type of
/// the root by the node of the type and its name.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fun {
    Free(Vec<String>, String),
    Method(usize, String),
}

/// What code of the root does to the children of the root: the children that it gives a message
/// or changes, the children whose `update` it calls where that `update` gives a value, and the
/// functions of the root that it calls.
#[derive(Default)]
pub struct Touch {
    pub targets: BTreeSet<String>,
    pub updates: BTreeSet<String>,
    pub calls: BTreeSet<Fun>,
}

/// A place where children of the root decide what the root does: the children whose out-message
/// an arm matches (`from`), or the condition of an `if` or a `match` (`cond`), whose helpers may
/// call the `update` of a child; with the line and what the branch does.
pub struct Route {
    pub from: BTreeSet<String>,
    pub cond: Touch,
    pub line: usize,
    pub touch: Touch,
}

/// What the scan knows of the code: the child of the root of each component under it, the models
/// of the components under the root that each field of a struct of the root holds, the methods
/// that take `&mut self` on a model, the methods of the types of the root, the out-messages of
/// the components under the root, the models whose `update` gives a value, the functions that
/// enter the update of the root again (`entries`), and the nodes of `App` and of the `Msg` of the
/// root.
pub struct Known<'a> {
    pub graph: &'a Graph,
    pub index: &'a Index,
    pub up: BTreeMap<String, String>,
    pub fields: BTreeMap<String, BTreeSet<usize>>,
    pub changers: BTreeSet<(usize, String)>,
    pub methods: BTreeSet<(usize, String)>,
    pub outs: BTreeSet<usize>,
    pub valued: BTreeSet<usize>,
    pub entries: BTreeSet<Fun>,
    pub app: Option<usize>,
    pub root_msg: Option<usize>,
}

/// The module of the update of the root, `core::app::step` (the seam `update` of CORE-3,
/// `tea_paths.rs`): `step::update`, and each function of it that takes the `Msg` of the root and
/// that `step::update` reaches by its calls, enter that update again (`tea_root.rs`, `entries`).
pub const STEP: [&str; 3] = ["core", "app", "step"];

/// True for a module of `core::app`, the code of the root that the key reads.
pub fn of_the_root(module: &[String]) -> bool {
    module.starts_with(&["core".to_string(), "app".to_string()])
}

impl Known<'_> {
    /// The node that `path` names in `module`, with the last name of the path.
    pub fn resolved(&self, module: &[String], path: &syn::Path) -> Option<(usize, String)> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = self.index.resolve(module, &names, None)?;
        Some((node, self.index.expand(module, &names).last()?.clone()))
    }

    /// The child of the root of the component of `node`.
    pub fn child_of(&self, node: usize) -> Option<String> {
        owner(&self.graph.nodes[node].module).and_then(|c| self.up.get(c).cloned())
    }

    /// The child of the root whose message, an enum `…Msg`, `path` names.
    pub fn message(&self, module: &[String], path: &syn::Path) -> Option<String> {
        let (n, _) = self.resolved(module, path)?;
        let node = &self.graph.nodes[n];
        (node.kind == Kind::Enum && node.name.ends_with("Msg")).then(|| self.child_of(n))?
    }

    /// The function of the root that a call of `path` in `module` names, but one that enters the
    /// update of the root again.
    pub fn function(&self, module: &[String], path: &syn::Path) -> Option<Fun> {
        let (n, name) = self.resolved(module, path)?;
        let node = &self.graph.nodes[n];
        let root = node.kind == Kind::Free && of_the_root(&node.module);
        let fun = root.then(|| Fun::Free(node.module.clone(), name));
        fun.filter(|f| !self.entries.contains(f))
    }
}

/// A function: its name, the type of its block `impl`, its signature and its body.
pub type Function<'a> = (Fun, Option<usize>, &'a syn::Signature, &'a syn::Block);

/// The functions of an item.
pub fn functions<'a>(index: &Index, item: &'a syn::Item, module: &[String]) -> Vec<Function<'a>> {
    match item {
        syn::Item::Fn(f) => {
            let fun = Fun::Free(module.to_vec(), f.sig.ident.to_string());
            vec![(fun, None, &f.sig, &*f.block)]
        }
        syn::Item::Impl(block) => {
            let path = inner_path(&block.self_ty);
            let Some(this) = path.and_then(|p| index.resolve(module, &p, None)) else {
                return Vec::new();
            };
            let fns = block.items.iter().filter_map(|inner| match inner {
                syn::ImplItem::Fn(f) if !of_tests(&f.attrs) => Some(f),
                _ => None,
            });
            let each = |f: &'a syn::ImplItemFn| {
                let fun = Fun::Method(this, f.sig.ident.to_string());
                (fun, Some(this), &f.sig, &f.block)
            };
            fns.map(each).collect()
        }
        _ => Vec::new(),
    }
}

/// The child of the root of each component under the root, itself for a child. A component has
/// one parent (`tea::parents`).
pub fn ups(graph: &Graph) -> BTreeMap<String, String> {
    let parents = parents(graph);
    let parent = |c: &String| parents.get(c).and_then(|p| p.first()).cloned();
    let under = children(&parents, "root");
    let up = |c: &String| {
        let chain = successors(Some(c.clone()), |at| parent(at).filter(|p| p != "root"));
        (c.clone(), chain.take(parents.len() + 1).last())
    };
    let found = parents.keys().map(up);
    let found = found.filter_map(|(c, child)| Some((c, child?)));
    found.filter(|(_, child)| under.contains(child)).collect()
}

/// The parts of a condition in their order, through a chain of `&&`.
pub fn chain<'e>(e: &'e syn::Expr, parts: &mut Vec<&'e syn::Expr>) {
    match e {
        syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => {
            chain(&b.left, parts);
            chain(&b.right, parts);
        }
        other => parts.push(other),
    }
}

/// The value of a part of a condition: of a `let` its value, else the part itself.
pub fn value_of(e: &syn::Expr) -> &syn::Expr {
    as_let(e).map_or(e, |l| &*l.expr)
}

/// The `let` that a part of a condition is.
pub fn as_let(e: &syn::Expr) -> Option<&syn::ExprLet> {
    match e {
        syn::Expr::Let(binding) => Some(binding),
        _ => None,
    }
}
