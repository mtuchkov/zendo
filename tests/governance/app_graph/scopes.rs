//! The scopes of the names of a function (issue #254): a name that a pattern, a closure or a
//! `for` loop binds hides a parameter and a bound name of the same spelling until its scope ends,
//! and a name that a `let`, an arm or an `if let` binds to another name or to a struct expression
//! takes what the graph knows of it.

use std::collections::BTreeMap;

use super::bindings::Name;
use super::edges::foreign;
use super::nodes::Kind;
use super::reads::{Reads, bare};

impl Reads<'_> {
    /// The names of a new scope: each hides a parameter and a bound name of the same spelling,
    /// and holds its type when the graph knows it.
    pub(super) fn hide(&mut self, names: Vec<Name>) {
        for (name, node) in names {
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

    /// A name that a `let`, an arm or an `if let` binds to another name (`let b = &mut *b;`), also
    /// under a type annotation, takes what the graph knows of that name; a name bound to a struct
    /// expression takes its struct, as a parameter of that type does (#254). False when `pat` and
    /// `expr` are no such pair.
    pub(super) fn alias(&mut self, pat: &syn::Pat, expr: Option<&syn::Expr>) -> bool {
        let (Some(p), Some(expr)) = (ident(pat), expr) else {
            return false;
        };
        let foreign = |n: usize| foreign(self.index, self.models, self.module, n);
        let known = match bare(expr) {
            syn::Expr::Path(path) => path.path.get_ident().map(|n| self.known(&n.to_string())),
            syn::Expr::Struct(s) => self.structure(&s.path).map(|n| (Some(n), foreign(n), None)),
            _ => None,
        };
        let Some((param, foreign, bound)) = known.filter(|_| p.subpat.is_none()) else {
            return false;
        };
        let name = p.ident.to_string();
        put(&mut self.params, &name, param);
        put(&mut self.bound, &name, bound);
        if foreign {
            self.foreign.insert(name);
        } else {
            self.foreign.remove(&name);
        }
        true
    }

    /// The struct that the path of a struct expression names.
    fn structure(&self, path: &syn::Path) -> Option<usize> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = self.index.resolve(self.module, &names, self.this)?;
        (self.index.nodes[node].kind == Kind::Struct).then_some(node)
    }

    /// Runs `visit` in a scope of its own: the names that it binds or hides end with it.
    pub(super) fn scoped(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = (
            self.bound.clone(),
            self.params.clone(),
            self.foreign.clone(),
        );
        visit(self);
        (self.bound, self.params, self.foreign) = outer;
    }
}

/// The name of a pattern that is a name, also under a type annotation (`let b: &mut B = b;`).
fn ident(pat: &syn::Pat) -> Option<&syn::PatIdent> {
    match pat {
        syn::Pat::Ident(p) => Some(p),
        syn::Pat::Type(t) => ident(&t.pat),
        _ => None,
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
