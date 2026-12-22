//! The edges `reads` of a function (issue #223): a field chain through `self`, a parameter, a name
//! that a `let` or a pattern binds (issue #254, `bindings.rs`), or the value of a call of a method
//! or of a free function of the program, a query of the root too (issue #254, `returns.rs`),
//! resolved through the declared field types and the declared return types only.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use super::bindings::{Bound, Name, Patterns, Value};
use super::macros;
use super::nodes::{Index, inner_path};
use super::origins::{Method, Read, Values, compound};
use super::returns::Returns;
use super::shapes::Shapes;

/// The field chains of a function: `self.x.y` reads the type of `x`, `app.x.y` reads `App` and
/// the type of `x`, and `query::x(app).y` the type that the query of the root gives; `y` is a
/// field or a method.
pub struct Reads<'f> {
    pub index: &'f Index,
    pub module: &'f [String],
    pub returns: &'f Returns,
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
    /// Where the values of the names in scope come from (`origins.rs`).
    pub values: Values,
    pub found: Vec<Read>,
}

fn member(member: &syn::Member) -> String {
    match member {
        syn::Member::Named(name) => name.to_string(),
        syn::Member::Unnamed(index) => index.index.to_string(),
    }
}

impl Reads<'_> {
    /// The node of the value of a chain: `self`, a parameter, a field of a chain, or the value of
    /// a call (`returns.rs`).
    pub(super) fn chain(&self, expr: &syn::Expr) -> Option<usize> {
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
            syn::Expr::Call(c) => self.called(c),
            syn::Expr::MethodCall(m) => self.returned(m),
            syn::Expr::Paren(p) => self.chain(&p.expr),
            syn::Expr::Reference(r) => self.chain(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.chain(&u.expr),
            _ => None,
        }
    }

    /// The node of a value that a pattern binds: a name that the arms around it bind (`scope`) or
    /// that a `let` or a pattern bound before, a field of a chain, or the value of a call
    /// (`returns.rs`). A parameter alone gives none: a method call on a bound name is a read, and
    /// on a parameter the use of a type that the signature names.
    pub(super) fn named(&self, expr: &syn::Expr, scope: &[Name]) -> Option<usize> {
        match bare(expr) {
            syn::Expr::Path(p) => {
                let name = p.path.get_ident()?.to_string();
                let arm = scope.iter().rev().find(|(n, _)| *n == name);
                arm.map_or_else(|| self.bound.get(&name).copied(), |(_, node)| *node)
            }
            syn::Expr::Field(_) | syn::Expr::Call(_) | syn::Expr::MethodCall(_) => self.chain(expr),
            _ => None,
        }
    }

    /// Binds the names of `pat` from the value of `expr`, and takes the reads of its fields.
    fn bind(&mut self, pat: &syn::Pat, expr: Option<&syn::Expr>) {
        let kept = self.memo(pat, expr);
        if self.alias(pat, expr) {
            self.keep(kept);
            return;
        }
        let patterns = Patterns {
            index: self.index,
            module: self.module,
            this: self.this,
            shapes: self.shapes,
        };
        let named = |e: &syn::Expr, scope: &[Name]| self.named(e, scope);
        let value = expr.map_or(Value::Unknown, |e| patterns.value(e, &[], &named));
        let origin = expr.and_then(|e| self.origin(e));
        self.take(&patterns, pat, &value, origin);
        self.keep(kept);
    }

    fn take(&mut self, patterns: &Patterns, pat: &syn::Pat, value: &Value, origin: Option<Method>) {
        let mut bound = Bound::default();
        patterns.bind(pat, value, &mut bound);
        let reads = bound.reads.into_iter();
        self.found
            .extend(reads.map(|(to, via, line)| (to, via, line, origin.clone())));
        self.hide(bound.names);
    }
}

/// The expression under references, dereferences and parentheses.
pub(super) fn bare(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Reference(r) => bare(&r.expr),
        syn::Expr::Paren(p) => bare(&p.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => bare(&u.expr),
        other => other,
    }
}

impl<'ast> Visit<'ast> for Reads<'_> {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.scoped(|reads| visit::visit_block(reads, block));
    }

    // The expressions of a common macro of std read as outside it (issue #251, `macros.rs`).
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macros::visit(self, mac);
        visit::visit_macro(self, mac);
    }

    // A function, an `impl` block or a trait declared in a function captures nothing.
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.nested(&f.sig, &f.block, None);
    }

    fn visit_item_impl(&mut self, block: &'ast syn::ItemImpl) {
        let path = inner_path(&block.self_ty);
        let this = path.and_then(|p| self.index.resolve(self.module, &p, None));
        for item in &block.items {
            if let syn::ImplItem::Fn(f) = item {
                self.nested(&f.sig, &f.block, this);
            }
        }
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        for inner in &item.items {
            if let syn::TraitItem::Fn(f) = inner
                && let Some(block) = &f.default
            {
                self.nested(&f.sig, block, None);
            }
        }
    }

    // The code may change a name through an assignment, a compound assignment or a `&mut`.
    fn visit_expr_assign(&mut self, expr: &'ast syn::ExprAssign) {
        visit::visit_expr_assign(self, expr);
        self.assign(&expr.left, Some(&expr.right));
    }

    fn visit_expr_binary(&mut self, expr: &'ast syn::ExprBinary) {
        visit::visit_expr_binary(self, expr);
        if compound(&expr.op) {
            self.mutate(&expr.left);
        }
    }

    fn visit_expr_reference(&mut self, expr: &'ast syn::ExprReference) {
        visit::visit_expr_reference(self, expr);
        if expr.mutability.is_some() {
            self.mutate(&expr.expr);
        }
    }

    // A loop or a closure may change a name after a read of it in an earlier part of its body.
    fn visit_expr_loop(&mut self, expr: &'ast syn::ExprLoop) {
        self.before_runs(|c| c.visit_expr_loop(expr));
        visit::visit_expr_loop(self, expr);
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
        self.before_runs(|c| c.visit_expr_while(expr));
        self.scoped(|reads| visit::visit_expr_while(reads, expr));
    }

    // A closure parameter and the pattern of a `for` loop bind a value that the graph does not
    // know: only a pattern of a known variant or struct types their names.
    fn visit_expr_closure(&mut self, expr: &'ast syn::ExprClosure) {
        self.before_runs(|c| c.visit_expr(&expr.body));
        self.scoped(|reads| {
            expr.inputs.iter().for_each(|pat| reads.bind(pat, None));
            reads.visit_expr(&expr.body);
        });
    }

    fn visit_expr_for_loop(&mut self, expr: &'ast syn::ExprForLoop) {
        self.visit_expr(&expr.expr);
        self.before_runs(|c| c.visit_block(&expr.body));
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
            let origin = self.origin(&field.base);
            self.found.push((to, member(&field.member), line, origin));
        }
        visit::visit_expr_field(self, field);
    }

    // A method call reads when its receiver is a field of a chain (`app.x.m()`) or the value of a
    // call whose type the graph knows (`query::x(app).m()`, `app.x.view().m()`, `returns.rs`),
    // also through a name that a `let` or a pattern binds to one, or a parameter whose type is a
    // model of another component (COMP-2). A call on `self`, on another parameter, or on the value
    // of a chain of calls from that parameter that has its type (`p.again().m()`) is the use of a
    // type that the signature names. A call of `update` on a model gives it a message, as the
    // parent does in TEA (COMP-7): no read. A call of a view or of a query is a read, which the
    // delegations of a parent excuse.
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let name = match &*call.receiver {
            syn::Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
            _ => None,
        };
        let named = |names: &dyn Fn(&String) -> bool| name.as_ref().is_some_and(names);
        let field = matches!(
            &*call.receiver,
            syn::Expr::Field(_) | syn::Expr::Call(_) | syn::Expr::MethodCall(_)
        );
        let of_a_field = field || named(&|n| self.bound.contains_key(n));
        let of_a_param = named(&|n| self.foreign.contains(n)) && call.method != "update";
        let delegates = |to: &usize| call.method == "update" && self.models.contains(to);
        let own = |to: &usize| self.back_to_param(&call.receiver, *to);
        let read = self
            .chain(&call.receiver)
            .filter(|to| (of_a_field && !delegates(to) && !own(to)) || of_a_param);
        if let Some(to) = read {
            let (via, line) = (call.method.to_string(), call.method.span().start().line);
            self.found
                .push((to, via, line, self.origin(&call.receiver)));
        }
        visit::visit_expr_method_call(self, call);
    }
}
