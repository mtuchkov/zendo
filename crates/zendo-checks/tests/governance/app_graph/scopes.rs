//! The scopes of the names of a function (issue #254): a name that a pattern, a closure or a
//! `for` loop binds hides a parameter and a bound name of the same spelling until its scope ends,
//! and a name that a `let`, an arm, an `if let` or a `while let` binds to another name or to a
//! struct expression takes what the graph knows of it; a name under a type annotation holds the
//! annotated type.

use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use syn::visit::Visit;

use super::bindings::{Name, inferred};
use super::edges::{Locals, foreign, params_of};
use super::nodes::{Kind, inner_path};
use super::origins::Values;
use super::reads::{Reads, bare};

impl Reads<'_> {
    /// The names of a new scope: each hides a parameter and a bound name of the same spelling,
    /// and holds its type when the graph knows it.
    pub(super) fn hide(&mut self, names: Vec<Name>) {
        for (name, node) in names {
            self.values.bind(&name);
            self.params.remove(&name);
            self.foreign.remove(&name);
            put(&mut self.bound, &name, node);
        }
    }

    /// What the graph knows of the name `name`.
    fn known(&self, name: &str) -> Known {
        let param = self.params.get(name).copied();
        (
            param,
            self.foreign.contains(name),
            self.bound.get(name).copied(),
        )
    }

    /// A name that a `let`, an arm, an `if let` or a `while let` binds to another name
    /// (`let b = &mut *b;`) takes what the graph knows of that name; a name bound to a struct
    /// expression takes its struct, as a parameter of that type does (#254). A name under a type
    /// annotation holds the annotated type (`annotated`). False when `pat` and `expr` are no such
    /// pair.
    pub(super) fn alias(&mut self, pat: &syn::Pat, expr: Option<&syn::Expr>) -> bool {
        match pat {
            syn::Pat::Ident(p) if p.subpat.is_none() => {
                let known = expr.and_then(|e| self.known_of(e));
                known.map(|k| self.set(p.ident.to_string(), k)).is_some()
            }
            syn::Pat::Type(t) => match &*t.pat {
                syn::Pat::Ident(p) if p.subpat.is_none() => {
                    self.annotated(p.ident.to_string(), &t.ty, expr);
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// What the graph knows of the value of another name or of a struct expression.
    fn known_of(&self, expr: &syn::Expr) -> Option<Known> {
        match bare(expr) {
            syn::Expr::Path(path) => path.path.get_ident().map(|n| self.known(&n.to_string())),
            syn::Expr::Struct(s) => self.structure(&s.path).map(|n| self.typed(n)),
            _ => None,
        }
    }

    /// A name of the type `node`, as a parameter of that type is.
    fn typed(&self, node: usize) -> Known {
        let foreign = foreign(self.index, self.models, self.module, node);
        (Some(node), foreign, None)
    }

    /// A name under a type annotation holds the annotated type, also where a deref coercion gives
    /// it a value of another type (`let t: &Target = outer;`). An annotation of the type of the
    /// value, or an inferred type (`&_`), keeps what the graph knows of the value; an annotation
    /// that names no type of the code hides the name.
    fn annotated(&mut self, name: String, ty: &syn::Type, expr: Option<&syn::Expr>) {
        let node = inner_path(ty).and_then(|p| self.index.resolve(self.module, &p, self.this));
        let bound = |e: &syn::Expr| self.named(e, &[]).map(|n| (None, false, Some(n)));
        let value = expr.and_then(|e| self.known_of(e).or_else(|| bound(e)));
        let known = match (node, value) {
            (None, value) if inferred(ty) => value.unwrap_or((None, false, None)),
            (None, _) => (None, false, None),
            (Some(n), Some(k)) if k.0 == Some(n) || k.2 == Some(n) => k,
            (Some(n), _) => self.typed(n),
        };
        self.set(name, known);
    }

    /// Gives the name `name` what the graph knows of it.
    fn set(&mut self, name: String, (param, foreign, bound): Known) {
        self.values.bind(&name);
        put(&mut self.params, &name, param);
        put(&mut self.bound, &name, bound);
        if foreign {
            self.foreign.insert(name);
        } else {
            self.foreign.remove(&name);
        }
    }

    /// The struct that the path of a struct expression names.
    fn structure(&self, path: &syn::Path) -> Option<usize> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = self.index.resolve(self.module, &names, self.this)?;
        (self.index.nodes[node].kind == Kind::Struct).then_some(node)
    }

    /// A function declared in a function: a scope of its own, with its parameters and their
    /// types, and `this` as its `Self`.
    pub(super) fn nested(&mut self, sig: &syn::Signature, block: &syn::Block, this: Option<usize>) {
        let mut names = Locals::default();
        names.visit_signature(sig);
        let params = params_of(self.index, self.module, this, sig);
        let foreign = params
            .iter()
            .filter(|(_, n)| foreign(self.index, self.models, self.module, **n));
        let foreign: BTreeSet<String> = foreign.map(|(name, _)| name.clone()).collect();
        let outer = mem::replace(&mut self.this, this);
        self.scoped(|reads| {
            (reads.bound, reads.params, reads.foreign) = (BTreeMap::new(), params, foreign);
            reads.values = Values::of(names.0);
            reads.visit_block(block);
        });
        self.this = outer;
    }

    /// Runs `visit` in a scope of its own: the names that it binds or hides end with it.
    pub(super) fn scoped(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = (
            self.bound.clone(),
            self.params.clone(),
            self.foreign.clone(),
        );
        let values = self.values.inner();
        let outer_values = mem::replace(&mut self.values, values);
        visit(self);
        (self.bound, self.params, self.foreign) = outer;
        // A name of the outer scopes that the scope assigned keeps nothing there either.
        self.values = mem::take(&mut self.values).back(outer_values);
    }
}

/// Puts `node` under `name` in `map`, or takes the name out of it.
fn put(map: &mut BTreeMap<String, usize>, name: &str, node: Option<usize>) {
    match node {
        Some(node) => map.insert(name.to_string(), node),
        None => map.remove(name),
    };
}

/// What the graph knows of a name: the type of a parameter, whether the parameter is a model of
/// another component, and the type of a bound name.
type Known = (Option<usize>, bool, Option<usize>);
