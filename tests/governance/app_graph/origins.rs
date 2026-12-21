//! Where the values of the names in scope come from (issue #254, critic round 2 of its second
//! part): the names that are bound in scope, so that a call of one is a closure or a parameter and
//! no function of the program; the names whose value is a chain of calls back to a parameter of its
//! type, so that a method call on one reads nothing, as on the parameter; and the view or the query
//! whose value a name holds, so that a read on it is a read on that value.
//!
//! A read on the value of a method call, on a part of it (a field chain or a pattern), or on a name
//! that holds one keeps that method as its origin. A name keeps the value of a call through `let`,
//! a type annotation, an alias (`let t = s;`) and a tuple of a tuple, also with a rest. An
//! assignment to a bare name gives it the new value, and a tuple on the left takes the parts of a
//! tuple on the right. Wherever else the code may change a name, the name keeps no origin and no
//! parameter chain: an assignment to a part of it (`d.inner = …`, `*p = …`, `a[i] = …`), a
//! destructuring assignment that names it (`[s] = …`, `W(s) = …`, `W { s, .. } = …`), a compound
//! assignment, and a `&mut` of it or of a part of it (`mem::replace(&mut s, …)`). A loop or a
//! closure forgets, before its body, each name that the body may change; a nested scope that
//! changes a name of an outer scope forgets it there too, unless the name ends the scope with the
//! value that it had. A function, or a method of an `impl` block or of a trait, declared in a
//! function is a scope of its own, whose parameters are its locals with their types. The direct
//! parent reads the value of a view or of a query of its child freely only where each read of the
//! edge has such an origin and the value is plain data of the child, each type that it holds too
//! (`delegations.rs`).

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use super::bindings::positions;
use super::reads::Reads;

/// The names that an assignment to `place`, or a `&mut` of it, may change: the name of the
/// place, the name under a field, an index, `*` or a method call, and each name of a tuple, an
/// array, a tuple struct or a struct on the left of a destructuring assignment.
fn changed_by(place: &syn::Expr, names: &mut BTreeSet<String>) {
    let parts: Vec<&syn::Expr> = match place {
        syn::Expr::Path(p) => {
            names.extend(p.path.get_ident().map(ToString::to_string));
            Vec::new()
        }
        syn::Expr::Field(f) => vec![&f.base],
        syn::Expr::Index(i) => vec![&i.expr],
        syn::Expr::Unary(u) => vec![&u.expr],
        syn::Expr::Paren(p) => vec![&p.expr],
        syn::Expr::MethodCall(m) => vec![&m.receiver],
        syn::Expr::Tuple(t) => t.elems.iter().collect(),
        syn::Expr::Array(a) => a.elems.iter().collect(),
        syn::Expr::Call(c) => c.args.iter().collect(),
        syn::Expr::Struct(s) => s.fields.iter().map(|f| &f.expr).collect(),
        _ => Vec::new(),
    };
    parts.into_iter().for_each(|e| changed_by(e, names));
}

/// The names that a part of the code may change: by an assignment, a compound assignment
/// (`+=`) or a `&mut`.
#[derive(Default)]
pub struct Changes(BTreeSet<String>);

impl<'ast> Visit<'ast> for Changes {
    fn visit_expr_assign(&mut self, expr: &'ast syn::ExprAssign) {
        changed_by(&expr.left, &mut self.0);
        visit::visit_expr_assign(self, expr);
    }

    fn visit_expr_binary(&mut self, expr: &'ast syn::ExprBinary) {
        if compound(&expr.op) {
            changed_by(&expr.left, &mut self.0);
        }
        visit::visit_expr_binary(self, expr);
    }

    fn visit_expr_reference(&mut self, expr: &'ast syn::ExprReference) {
        if expr.mutability.is_some() {
            changed_by(&expr.expr, &mut self.0);
        }
        visit::visit_expr_reference(self, expr);
    }
}

/// True for a compound assignment: `+=`, `-=`, `|=` and the others.
pub fn compound(op: &syn::BinOp) -> bool {
    use syn::BinOp::{
        AddAssign, BitAndAssign, BitOrAssign, BitXorAssign, DivAssign, MulAssign, RemAssign,
        ShlAssign, ShrAssign, SubAssign,
    };
    matches!(
        op,
        AddAssign(_)
            | SubAssign(_)
            | MulAssign(_)
            | DivAssign(_)
            | RemAssign(_)
            | BitXorAssign(_)
            | BitAndAssign(_)
            | BitOrAssign(_)
            | ShlAssign(_)
            | ShrAssign(_)
    )
}

/// A method by the node of its type and its name.
pub type Method = (usize, String);

/// A read: the node, the field or the method, the line, and the method whose value it reads.
pub type Read = (usize, String, usize, Option<Method>);

/// What a name keeps of the value that it is bound to: its name, whether the value goes back to a
/// parameter of its type, and the method whose value it holds.
pub type Kept = (String, bool, Option<Method>);

/// What the graph knows of the names in scope beside their types.
#[derive(Clone, Default)]
pub struct Values {
    /// Each name that is bound in scope, a parameter too.
    pub locals: BTreeSet<String>,
    /// The names whose value is a chain of calls back to a parameter of its type.
    own: BTreeSet<String>,
    /// The method whose value each name holds.
    given: BTreeMap<String, Method>,
    /// The names that the current scope binds.
    fresh: BTreeSet<String>,
    /// The names of the outer scopes that an assignment in this scope, or in a scope in it,
    /// changed.
    changed: BTreeSet<String>,
}

impl Values {
    /// The values of a function whose parameters are `params`.
    pub fn of(params: BTreeSet<String>) -> Self {
        Self {
            locals: params.clone(),
            fresh: params,
            ..Self::default()
        }
    }

    /// A name that a pattern binds again: it is local and holds no value that the graph follows.
    pub fn bind(&mut self, name: &str) {
        self.locals.insert(name.to_string());
        self.fresh.insert(name.to_string());
        self.forget(name);
    }

    /// A name that an assignment changes: it holds no value that the graph follows, also in the
    /// outer scopes when the name is theirs.
    fn change(&mut self, name: &str) {
        self.forget(name);
        if !self.fresh.contains(name) {
            self.changed.insert(name.to_string());
        }
    }

    /// The values of a scope in this one: it binds nothing yet and changed nothing.
    pub fn inner(&self) -> Self {
        let (fresh, changed) = (BTreeSet::new(), BTreeSet::new());
        Self {
            fresh,
            changed,
            ..self.clone()
        }
    }

    /// The values of the outer scope `outer` after this scope in it: each name of the outer scopes
    /// that this scope changed holds nothing that the graph follows there either.
    pub fn back(self, mut outer: Self) -> Self {
        // A name that ends the scope with the value that it had before keeps it.
        let same = |name: &String| {
            let given = self.given.get(name) == outer.given.get(name);
            let own = self.own.contains(name) == outer.own.contains(name);
            !self.fresh.contains(name) && given && own
        };
        let changed: Vec<&String> = self.changed.iter().filter(|name| !same(name)).collect();
        changed.into_iter().for_each(|name| outer.change(name));
        outer
    }

    /// A name that holds no value that the graph follows.
    fn forget(&mut self, name: &str) {
        self.own.remove(name);
        self.given.remove(name);
    }
}

impl Reads<'_> {
    /// The method whose value `expr` is, or whose value holds it: a method call, a field of such
    /// a value, or a name that holds one.
    pub(super) fn origin(&self, expr: &syn::Expr) -> Option<Method> {
        match expr {
            syn::Expr::MethodCall(m) => Some((self.chain(&m.receiver)?, m.method.to_string())),
            syn::Expr::Field(f) => self.origin(&f.base),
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

    /// What each bare name of `pat` keeps of `expr`, before the pattern binds it: also under a
    /// type annotation and in a tuple pattern of a tuple, with a rest too.
    pub(super) fn memo(&self, pat: &syn::Pat, expr: Option<&syn::Expr>) -> Vec<Kept> {
        let Some(expr) = expr else {
            return Vec::new();
        };
        match (pat, expr) {
            (syn::Pat::Tuple(t), syn::Expr::Tuple(e)) => {
                let at = positions(t.elems.iter(), Some(e.elems.len()));
                let parts = t.elems.iter().zip(at);
                let pairs = parts.filter_map(|(p, n)| Some((p, e.elems.iter().nth(n?)?)));
                pairs.flat_map(|(p, e)| self.memo(p, Some(e))).collect()
            }
            (syn::Pat::Type(t), _) => self.memo(&t.pat, Some(expr)),
            (syn::Pat::Ident(p), _) if p.subpat.is_none() => {
                vec![self.kept_by(p.ident.to_string(), expr)]
            }
            _ => Vec::new(),
        }
    }

    /// What the name `name` keeps of the value `expr`: whether it goes back to a parameter of its
    /// type, and the method whose value it holds.
    fn kept_by(&self, name: String, expr: &syn::Expr) -> Kept {
        let own = self
            .chain(expr)
            .is_some_and(|n| self.back_to_param(expr, n));
        let given = self.origin(expr);
        (name, own, given)
    }

    /// Gives each name what `memo` found that it keeps.
    pub(super) fn keep(&mut self, kept: Vec<Kept>) {
        for (name, own, given) in kept {
            if own {
                self.values.own.insert(name.clone());
            }
            if let Some(given) = given {
                self.values.given.insert(name, given);
            }
        }
    }

    /// An assignment to a bare name gives it what it keeps of the new value `right`, and nothing
    /// of the old one, also in the outer scopes; a tuple on the left takes the parts of a tuple on
    /// the right. Any other place on the left changes each name that it names (`mutate`).
    pub(super) fn assign(&mut self, left: &syn::Expr, right: Option<&syn::Expr>) {
        match (left, right) {
            (syn::Expr::Path(p), Some(right)) if p.path.get_ident().is_some() => {
                let name = p.path.segments[0].ident.to_string();
                let kept = self.kept_by(name.clone(), right);
                self.values.change(&name);
                self.keep(vec![kept]);
            }
            (syn::Expr::Tuple(l), Some(syn::Expr::Tuple(r))) if l.elems.len() == r.elems.len() => {
                let pairs = l.elems.iter().zip(&r.elems);
                pairs.for_each(|(l, r)| self.assign(l, Some(r)));
            }
            (syn::Expr::Paren(p), _) => self.assign(&p.expr, right),
            _ => self.mutate(left),
        }
    }

    /// The code may change each name that `place` names: it keeps no origin and no parameter
    /// chain, also in the outer scopes.
    pub(super) fn mutate(&mut self, place: &syn::Expr) {
        let mut names = BTreeSet::new();
        changed_by(place, &mut names);
        names.iter().for_each(|name| self.values.change(name));
    }

    /// Before a loop or a closure runs: each name that it may change keeps nothing, since a read
    /// in an earlier part sees the change on the next run.
    pub(super) fn before_runs(&mut self, visit: impl FnOnce(&mut Changes)) {
        let mut changes = Changes::default();
        visit(&mut changes);
        changes.0.iter().for_each(|name| self.values.change(name));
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
