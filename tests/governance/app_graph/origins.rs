//! Where the values of the names in scope come from (issue #254, critic round 2 of its second
//! part): the names that are bound in scope, so that a call of one is a closure or a parameter and
//! no function of the program; the names whose value is a chain of calls back to a parameter of
//! its type, so that a method call on one reads nothing, as on the parameter; and the view or the
//! query whose value a name holds, so that a read on it is a read on that value.
//!
//! A read on the value of a method call, or on a name that holds one, keeps that method as its
//! origin. The direct parent reads the value of a view or of a query of its child freely only
//! where each read of the edge has such an origin and the value is plain data of the child
//! (`delegations.rs`).

use std::collections::{BTreeMap, BTreeSet};

use super::reads::Reads;

/// A method by the node of its type and its name.
pub type Method = (usize, String);

/// A read: the node, the field or the method, the line, and the method whose value it reads.
pub type Read = (usize, String, usize, Option<Method>);

/// What the graph knows of the names in scope beside their types.
#[derive(Clone, Default)]
pub struct Values {
    /// Each name that is bound in scope, a parameter too.
    pub locals: BTreeSet<String>,
    /// The names whose value is a chain of calls back to a parameter of its type.
    own: BTreeSet<String>,
    /// The method whose value each name holds.
    given: BTreeMap<String, Method>,
}

impl Values {
    /// The values of a function whose parameters are `params`.
    pub fn of(params: BTreeSet<String>) -> Self {
        Self {
            locals: params,
            ..Self::default()
        }
    }

    /// A name that a pattern binds again: it is local and holds no value that the graph follows.
    pub fn bind(&mut self, name: &str) {
        self.locals.insert(name.to_string());
        self.own.remove(name);
        self.given.remove(name);
    }
}

impl Reads<'_> {
    /// The method whose value `expr` is: a method call, or a name that holds the value of one.
    pub(super) fn origin(&self, expr: &syn::Expr) -> Option<Method> {
        match expr {
            syn::Expr::MethodCall(m) => Some((self.chain(&m.receiver)?, m.method.to_string())),
            syn::Expr::Paren(p) => self.origin(&p.expr),
            syn::Expr::Reference(r) => self.origin(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.origin(&u.expr),
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                self.values.given.get(&name).cloned()
            }
            _ => None,
        }
    }

    /// What a bare name that a `let`, an arm or an `if let` binds to `expr` keeps of it, also in a
    /// tuple pattern of a tuple: whether it goes back to a parameter of its type, and the method
    /// whose value it holds.
    pub(super) fn remember(&mut self, pat: &syn::Pat, expr: Option<&syn::Expr>) {
        if let (syn::Pat::Tuple(t), Some(syn::Expr::Tuple(e))) = (pat, expr) {
            let pairs = t.elems.iter().zip(&e.elems);
            let whole = t.elems.len() == e.elems.len();
            pairs
                .filter(|_| whole)
                .for_each(|(p, e)| self.remember(p, Some(e)));
            return;
        }
        let (syn::Pat::Ident(p), Some(expr)) = (pat, expr) else {
            return;
        };
        let name = p.ident.to_string();
        let Some(node) = self
            .bound
            .get(&name)
            .copied()
            .filter(|_| p.subpat.is_none())
        else {
            return;
        };
        if self.back_to_param(expr, node) {
            self.values.own.insert(name.clone());
        }
        if let Some(origin) = self.origin(expr) {
            self.values.given.insert(name, origin);
        }
    }

    /// True if `expr` is a chain of method calls that starts at a parameter whose type is `node`
    /// and that is no model of another component, also through a name bound to such a chain: a
    /// method call on its value is the use of the type that the signature names, as on the
    /// parameter.
    pub(super) fn back_to_param(&self, expr: &syn::Expr, node: usize) -> bool {
        match expr {
            syn::Expr::MethodCall(m) => self.back_to_param(&m.receiver, node),
            syn::Expr::Paren(p) => self.back_to_param(&p.expr, node),
            syn::Expr::Reference(r) => self.back_to_param(&r.expr, node),
            syn::Expr::Path(p) => p.path.get_ident().is_some_and(|name| {
                let name = name.to_string();
                let bound = self.bound.get(&name);
                let own = self.values.own.contains(&name) && bound == Some(&node);
                let param = bound.is_none() && !self.foreign.contains(&name);
                own || (param && self.params.get(&name) == Some(&node))
            }),
            _ => false,
        }
    }
}
