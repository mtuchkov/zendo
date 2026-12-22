//! The scan of one function of the root for the key `tea_edges_through_the_root` (`tea_root.rs`,
//! issue #301): which children of the root the function messages or changes, which helpers of the
//! root it calls, and the places where a child decides what the root does: an arm on an
//! out-message of the child, and an `if`, an `if let`, a `while` or a `match` on the value of a
//! helper that calls the `update` of the child. An arm on the `Msg` of the root is set apart: its
//! routes count, and what it touches is no part of the function around it.

use std::collections::BTreeSet;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::macros;
use super::tea_root_known::{Fun, Known, Route, Touch, as_let, chain, value_of};

/// What a pattern names: the children of the root whose out-messages it names, and whether it
/// names the `Msg` of the root.
struct Named<'a, 'k> {
    known: &'a Known<'k>,
    module: &'a [String],
    from: BTreeSet<String>,
    root: bool,
}

impl<'ast> Visit<'ast> for Named<'_, '_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let known = self.known;
        if let Some((n, _)) = known.resolved(self.module, path) {
            self.root |= known.root_msg == Some(n);
            let out = known.outs.contains(&n).then(|| known.child_of(n));
            self.from.extend(out.flatten());
        }
        visit::visit_path(self, path);
    }
}

/// The scan of code of the root in `module`, in a block `impl` of the type `this` or in no block:
/// what it touches, and its routes.
pub struct Scan<'a, 'k> {
    known: &'a Known<'k>,
    module: &'a [String],
    this: Option<usize>,
    pub touch: Touch,
    pub routes: Vec<Route>,
}

/// The scan of a part of the code.
type Part<'s, 'a, 'k> = &'s mut dyn FnMut(&mut Scan<'a, 'k>);

impl<'a, 'k> Scan<'a, 'k> {
    pub fn new(known: &'a Known<'k>, module: &'a [String], this: Option<usize>) -> Self {
        let (touch, routes) = (Touch::default(), Vec::new());
        Scan {
            known,
            module,
            this,
            touch,
            routes,
        }
    }

    /// What `part` touches on its own, and the routes in it.
    fn inner(&self, part: Part<'_, 'a, 'k>) -> (Touch, Vec<Route>) {
        let mut inner = Scan::new(self.known, self.module, self.this);
        part(&mut inner);
        (inner.touch, inner.routes)
    }

    /// The branch `body` of the patterns `pats` at `line`. On an out-message of children it is an
    /// arm: a route of its own, whose touch is no part of the function around it. On the `Msg`
    /// of the root it is set apart: the root routes that message by its content. Its routes are
    /// routes of the function in both cases; any other branch is code of the function.
    fn branch(&mut self, pats: &[&syn::Pat], line: usize, body: Part<'_, 'a, 'k>) {
        let (known, module, from) = (self.known, self.module, BTreeSet::new());
        let mut named = Named {
            known,
            module,
            from,
            root: false,
        };
        pats.iter().for_each(|pat| named.visit_pat(pat));
        if named.from.is_empty() && !named.root {
            return body(self);
        }
        let (touch, routes) = self.inner(body);
        if !named.from.is_empty() {
            let (from, cond) = (named.from, Touch::default());
            self.routes.push(Route {
                from,
                cond,
                line,
                touch,
            });
        }
        self.routes.extend(routes);
    }

    /// A condition `cond` that may give the value of an `update`, with its `branches` at `line`:
    /// a route from the condition into the branches. The function visits both itself, so the
    /// routes in them are its own.
    fn decide(&mut self, line: usize, cond: Part<'_, 'a, 'k>, branches: Part<'_, 'a, 'k>) {
        let (cond, _) = self.inner(cond);
        if cond.updates.is_empty() && cond.calls.is_empty() {
            return;
        }
        let ((touch, _), from) = (self.inner(branches), BTreeSet::new());
        self.routes.push(Route {
            from,
            cond,
            line,
            touch,
        });
    }

    /// The method of the root that a call on `self` or on `app` names: a method of the type of
    /// the block or of `App`.
    fn method(&self, call: &syn::ExprMethodCall) -> Option<Fun> {
        let syn::Expr::Path(p) = &*call.receiver else {
            return None;
        };
        let of = match p.path.get_ident()?.to_string().as_str() {
            "self" => self.this?,
            "app" => self.known.app?,
            _ => return None,
        };
        let key = (of, call.method.to_string());
        let known = self.known.methods.contains(&key);
        known.then_some(Fun::Method(key.0, key.1))
    }

    /// A condition `cond` at `line` with its body `then` and its `other` branch. The parts of the
    /// condition before its first `let` and the value of that `let` are code of the function; the
    /// parts after the first `let` (later `let` values and guards) and `then` are the branch of the
    /// patterns of the `let`s, as a guard and its arm. The value of an `update` in a part decides
    /// the parts after it, `then` and `other`, as a nested `if` or a `match` guard is decided,
    /// never the part itself.
    fn conditional(
        &mut self,
        (cond, line): (&syn::Expr, usize),
        then: Part<'_, 'a, 'k>,
        other: Option<&syn::Expr>,
    ) {
        let mut parts = Vec::new();
        chain(cond, &mut parts);
        let first = parts.iter().position(|p| matches!(p, syn::Expr::Let(_)));
        let split = first.map_or(parts.len(), |i| i + 1);
        let lets = parts.iter().filter_map(|p| as_let(p));
        let pats: Vec<&syn::Pat> = lets.map(|l| &*l.pat).collect();
        for (i, part) in parts.iter().enumerate() {
            self.decide(line, &mut |s| s.visit_expr(value_of(part)), &mut |s| {
                s.rest((&parts, i + 1, split), &pats, line, then);
                other.iter().for_each(|o| s.visit_expr(o));
            });
        }
        self.rest((&parts, 0, split), &pats, line, then);
        other.iter().for_each(|o| self.visit_expr(o));
    }

    /// The parts of a condition from `start`, with its body `then`: a part before the end of the
    /// first `let` (`split`) is code around the branch, and the later parts and `then` are the
    /// branch of the patterns `pats`.
    fn rest(
        &mut self,
        (parts, start, split): (&[&syn::Expr], usize, usize),
        pats: &[&syn::Pat],
        line: usize,
        then: Part<'_, 'a, 'k>,
    ) {
        let outer = &parts[start.min(split)..split];
        outer.iter().for_each(|p| self.visit_expr(value_of(p)));
        let inner = &parts[start.max(split)..];
        self.branch(pats, line, &mut |s| {
            inner.iter().for_each(|p| s.visit_expr(value_of(p)));
            then(s);
        });
    }

    /// A method call on a field of a struct of the root that holds the model of a child: its
    /// `update`, or a method that changes it. False for a call on anything else.
    fn on_a_field(&mut self, call: &syn::ExprMethodCall) -> bool {
        let syn::Expr::Field(field) = &*call.receiver else {
            return false;
        };
        let syn::Member::Named(name) = &field.member else {
            return false;
        };
        let Some(models) = self.known.fields.get(&name.to_string()) else {
            return false;
        };
        let method = call.method.to_string();
        let update = method == "update";
        let changes = |m: &&usize| update || self.known.changers.contains(&(**m, method.clone()));
        let children = |m: &usize| self.known.child_of(*m);
        let valued = |m: &&usize| update && self.known.valued.contains(*m);
        let decides: Vec<String> = models.iter().filter(valued).filter_map(children).collect();
        self.touch.updates.extend(decides);
        let changed: Vec<String> = models.iter().filter(changes).filter_map(children).collect();
        self.touch.targets.extend(changed);
        true
    }
}

impl<'ast> Visit<'ast> for Scan<'_, '_> {
    /// A pattern gives no message: a match on a message of a child sends none.
    fn visit_pat(&mut self, _: &'ast syn::Pat) {}

    /// A type gives no message.
    fn visit_type(&mut self, _: &'ast syn::Type) {}

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let child = self.known.message(self.module, path);
        self.touch.targets.extend(child);
        visit::visit_path(self, path);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*call.func {
            let fun = self.known.function(self.module, &p.path);
            self.touch.calls.extend(fun);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if !self.on_a_field(call) {
            let fun = self.method(call);
            self.touch.calls.extend(fun);
        }
        visit::visit_expr_method_call(self, call);
    }

    /// A message, a call and a change inside a common macro of std count as outside it
    /// (`macros.rs`).
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macros::visit(self, mac);
        visit::visit_macro(self, mac);
    }

    /// The statements after a `let … else` are its branch.
    fn visit_block(&mut self, block: &'ast syn::Block) {
        for (i, stmt) in block.stmts.iter().enumerate() {
            let syn::Stmt::Local(local) = stmt else {
                self.visit_stmt(stmt);
                continue;
            };
            let Some((init, Some((_, diverge)))) = local.init.as_ref().map(|i| (i, &i.diverge))
            else {
                self.visit_stmt(stmt);
                continue;
            };
            self.visit_expr(&init.expr);
            self.visit_expr(diverge);
            let (rest, line) = (&block.stmts[i + 1..], stmt.span().start().line);
            return self.branch(&[&local.pat], line, &mut |s| {
                rest.iter().for_each(|st| s.visit_stmt(st))
            });
        }
    }

    fn visit_expr_match(&mut self, m: &'ast syn::ExprMatch) {
        self.visit_expr(&m.expr);
        let line = m.match_token.span.start().line;
        let mut arms = |s: &mut Scan| {
            for arm in &m.arms {
                let line = arm.pat.span().start().line;
                s.branch(&[&arm.pat], line, &mut |t| visit::visit_arm(t, arm));
            }
        };
        self.decide(line, &mut |s| s.visit_expr(&m.expr), &mut arms);
        arms(self);
    }

    fn visit_expr_if(&mut self, e: &'ast syn::ExprIf) {
        let line = e.if_token.span.start().line;
        let other = e.else_branch.as_ref().map(|(_, other)| &**other);
        let then = &mut |s: &mut Scan| s.visit_block(&e.then_branch);
        self.conditional((&e.cond, line), then, other);
    }

    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        let line = e.while_token.span.start().line;
        let body = &mut |s: &mut Scan| s.visit_block(&e.body);
        self.conditional((&e.cond, line), body, None);
    }
}
