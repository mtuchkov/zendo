//! The edges `reads` of a function (issue #223): a field chain through `self`, a parameter, a name
//! that a `let` or a pattern binds (issue #254, `bindings.rs`), or the value of a query of the
//! root, resolved through the declared field types only.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use super::bindings::{Bound, Name, Patterns, Value};
use super::edges::Queries;
use super::nodes::Index;
use super::shapes::Shapes;

/// The field chains of a function: `self.x.y` reads the type of `x`, `app.x.y` reads `App` and
/// the type of `x`, and `query::x(app).y` the type that the query of the root gives; `y` is a
/// field or a method.
pub struct Reads<'f> {
    pub index: &'f Index,
    pub module: &'f [String],
    pub queries: &'f Queries,
    pub fields: &'f BTreeMap<usize, BTreeMap<String, usize>>,
    pub shapes: &'f Shapes,
    pub models: &'f BTreeSet<usize>,
    /// The parameters whose type is a model of another component of the core.
    pub foreign: BTreeSet<String>,
    pub params: BTreeMap<String, usize>,
    /// The names that a `let` binds to a field of a chain or to the value of a query of the root
    /// (`let d = &app.docs;`, `let d = query::docs(app);`), and the names that a pattern of a
    /// known variant or struct binds, while their scope lasts.
    pub bound: BTreeMap<String, usize>,
    pub this: Option<usize>,
    pub found: Vec<(usize, String, usize)>,
}

fn member(member: &syn::Member) -> String {
    match member {
        syn::Member::Named(name) => name.to_string(),
        syn::Member::Unnamed(index) => index.index.to_string(),
    }
}

impl Reads<'_> {
    /// The node of the value that a call of a query of the root gives (`query::bg(app)`): a read
    /// on it reads that type, as the read through the field of `App` does (COMP-2).
    fn given(&self, call: &syn::ExprCall) -> Option<usize> {
        let syn::Expr::Path(p) = &*call.func else {
            return None;
        };
        let path: Vec<String> = p
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        // A `use … as b` renames the query: its name is the last name of the path it brings.
        let path = self.index.expand(self.module, &path);
        let to = self.index.resolve(self.module, &path, self.this)?;
        (Some(to) == self.queries.free)
            .then(|| self.queries.gives.get(path.last()?).copied())
            .flatten()
    }

    /// The node of the value of a chain: `self`, a parameter, or a field of a chain.
    fn chain(&self, expr: &syn::Expr) -> Option<usize> {
        match expr {
            syn::Expr::Path(p) if p.path.segments.len() == 1 => {
                let name = p.path.segments[0].ident.to_string();
                if name == "self" {
                    self.this
                } else {
                    let bound = self.bound.get(&name);
                    bound.or_else(|| self.params.get(&name)).copied()
                }
            }
            syn::Expr::Field(f) => self
                .fields
                .get(&self.chain(&f.base)?)?
                .get(&member(&f.member))
                .copied(),
            syn::Expr::Call(c) => self.given(c),
            syn::Expr::Paren(p) => self.chain(&p.expr),
            syn::Expr::Reference(r) => self.chain(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.chain(&u.expr),
            _ => None,
        }
    }

    /// The node of a value that a pattern binds: a name that the arms around it bind (`scope`) or
    /// that a `let` or a pattern bound before, a field of a chain, or the value of a query of the
    /// root. A parameter alone gives none: a method call on a bound name is a read, and on a
    /// parameter the use of a type that the signature names.
    fn named(&self, expr: &syn::Expr, scope: &[Name]) -> Option<usize> {
        match bare(expr) {
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                let arm = scope.iter().rev().find(|(n, _)| *n == name);
                arm.map_or_else(|| self.bound.get(&name).copied(), |(_, node)| *node)
            }
            syn::Expr::Field(_) | syn::Expr::Call(_) => self.chain(expr),
            _ => None,
        }
    }

    /// Binds the names of `pat` from the value of `expr`, and takes the reads of its fields.
    fn bind(&mut self, pat: &syn::Pat, expr: Option<&syn::Expr>) {
        let patterns = Patterns {
            index: self.index,
            module: self.module,
            this: self.this,
            shapes: self.shapes,
        };
        let named = |e: &syn::Expr, scope: &[Name]| self.named(e, scope);
        let value = expr.map_or(Value::Unknown, |e| patterns.value(e, &[], &named));
        self.take(&patterns, pat, &value);
    }

    fn take(&mut self, patterns: &Patterns, pat: &syn::Pat, value: &Value) {
        let mut bound = Bound::default();
        patterns.bind(pat, value, &mut bound);
        self.found.extend(bound.reads);
        self.hide(bound.names);
    }

    /// The names of a new scope: each hides a parameter and a bound name of the same spelling,
    /// and holds its type when the graph knows it.
    fn hide(&mut self, names: Vec<Name>) {
        for (name, node) in names {
            self.params.remove(&name);
            self.foreign.remove(&name);
            match node {
                Some(node) => self.bound.insert(name, node),
                None => self.bound.remove(&name),
            };
        }
    }

    /// Runs `visit` in a scope of its own: the names that it binds or hides end with it.
    fn scoped(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = (
            self.bound.clone(),
            self.params.clone(),
            self.foreign.clone(),
        );
        visit(self);
        (self.bound, self.params, self.foreign) = outer;
    }
}

/// The expression under references and parentheses.
fn bare(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Reference(r) => bare(&r.expr),
        syn::Expr::Paren(p) => bare(&p.expr),
        other => other,
    }
}

impl<'ast> Visit<'ast> for Reads<'_> {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.scoped(|reads| visit::visit_block(reads, block));
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        visit::visit_local(self, local);
        let init = local.init.as_ref().map(|init| &*init.expr);
        self.bind(&local.pat, init);
    }

    // `if let` and `while let`: the names of the pattern hold in the condition and the body.
    fn visit_expr_let(&mut self, expr: &'ast syn::ExprLet) {
        visit::visit_expr_let(self, expr);
        self.bind(&expr.pat, Some(&expr.expr));
    }

    fn visit_expr_if(&mut self, expr: &'ast syn::ExprIf) {
        self.scoped(|reads| {
            reads.visit_expr(&expr.cond);
            reads.visit_block(&expr.then_branch);
        });
        if let Some((_, other)) = &expr.else_branch {
            self.visit_expr(other);
        }
    }

    fn visit_expr_while(&mut self, expr: &'ast syn::ExprWhile) {
        self.scoped(|reads| visit::visit_expr_while(reads, expr));
    }

    // A closure parameter and the pattern of a `for` loop bind a value that the graph does not
    // know: only a pattern of a known variant or struct types their names.
    fn visit_expr_closure(&mut self, expr: &'ast syn::ExprClosure) {
        self.scoped(|reads| {
            expr.inputs.iter().for_each(|pat| reads.bind(pat, None));
            reads.visit_expr(&expr.body);
        });
    }

    fn visit_expr_for_loop(&mut self, expr: &'ast syn::ExprForLoop) {
        self.visit_expr(&expr.expr);
        self.scoped(|reads| {
            reads.bind(&expr.pat, None);
            reads.visit_block(&expr.body);
        });
    }

    fn visit_expr_match(&mut self, expr: &'ast syn::ExprMatch) {
        self.visit_expr(&expr.expr);
        for arm in &expr.arms {
            self.scoped(|reads| {
                reads.bind(&arm.pat, Some(&expr.expr));
                visit::visit_arm(reads, arm);
            });
        }
    }

    fn visit_expr_field(&mut self, field: &'ast syn::ExprField) {
        if let Some(to) = self.chain(&field.base) {
            let line = match &field.member {
                syn::Member::Named(name) => name.span().start().line,
                syn::Member::Unnamed(index) => index.span.start().line,
            };
            self.found.push((to, member(&field.member), line));
        }
        visit::visit_expr_field(self, field);
    }

    // A method call reads when its receiver is a field of a chain (`app.x.m()`) or the value of a
    // query of the root (`query::x(app).m()`), also through a name that a `let` or a pattern
    // binds to one, or a parameter whose type is a model of another component (COMP-2); a call on
    // `self` or on another parameter is the use of a type that the signature names. A call of
    // `update` on a model gives it a message, as the parent does in TEA (COMP-7): no read. A call
    // of a view or of a query is a read, which the delegations of a parent excuse.
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let name = match &*call.receiver {
            syn::Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
            _ => None,
        };
        let named = |names: &dyn Fn(&String) -> bool| name.as_ref().is_some_and(names);
        let field = matches!(&*call.receiver, syn::Expr::Field(_) | syn::Expr::Call(_));
        let of_a_field = field || named(&|n| self.bound.contains_key(n));
        let of_a_param = named(&|n| self.foreign.contains(n)) && call.method != "update";
        let delegates = |to: &usize| call.method == "update" && self.models.contains(to);
        let read = self
            .chain(&call.receiver)
            .filter(|to| (of_a_field && !delegates(to)) || of_a_param);
        if let Some(to) = read {
            self.found
                .push((to, call.method.to_string(), call.method.span().start().line));
        }
        visit::visit_expr_method_call(self, call);
    }
}
