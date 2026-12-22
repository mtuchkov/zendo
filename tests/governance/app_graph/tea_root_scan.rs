//! The scan of one function of the root for the key `tea_edges_through_the_root` (`tea_root.rs`,
//! issue #301): which children of the root the function messages or changes, which helpers of the
//! root it calls, and the places where a child decides what the root does: an arm on an
//! out-message of the child, and an `if` on the value of a helper that calls the `update` of the
//! child.

use std::collections::{BTreeMap, BTreeSet};

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::Graph;
use super::nodes::{Index, Kind};
use super::tea::owner;

/// A function of the root: a free function by its module and its name, or a method of a type of
/// the root by the node of the type and its name.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fun {
    Free(Vec<String>, String),
    Method(usize, String),
}

/// What code of the root does to the children of the root: the children that it gives a message
/// or changes, the children whose `update` it calls, and the functions of the root that it calls.
#[derive(Default)]
pub struct Touch {
    pub targets: BTreeSet<String>,
    pub updates: BTreeSet<String>,
    pub calls: BTreeSet<Fun>,
}

/// A place where children of the root decide what the root does: the children whose out-message
/// an arm matches (`from`), or the condition of an `if` (`cond`), whose helpers may call the
/// `update` of a child; with the line and what the branch does.
pub struct Route {
    pub from: BTreeSet<String>,
    pub cond: Touch,
    pub line: usize,
    pub touch: Touch,
}

/// What the scan knows of the code: the child of the root of each component under it, the models
/// of the components under the root that each field of a struct of the root holds, the methods
/// that take `&mut self` on a model, the methods of the types of the root, and the node of `App`.
pub struct Known<'a> {
    pub graph: &'a Graph,
    pub index: &'a Index,
    pub up: BTreeMap<String, String>,
    pub fields: BTreeMap<String, BTreeSet<usize>>,
    pub changers: BTreeSet<(usize, String)>,
    pub methods: BTreeSet<(usize, String)>,
    pub app: Option<usize>,
}

impl Known<'_> {
    /// The child of the root of the enum that `path` names in `module`, when its name ends with
    /// `end`.
    fn child_of_enum(&self, module: &[String], path: &syn::Path, end: &str) -> Option<String> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = &self.graph.nodes[self.index.resolve(module, &names, None)?];
        let enum_of = node.kind == Kind::Enum && node.name.ends_with(end);
        let c = owner(&node.module).filter(|_| enum_of)?;
        self.up.get(c).cloned()
    }

    /// The function of the root that a call of `path` in `module` names.
    fn function(&self, module: &[String], path: &syn::Path) -> Option<Fun> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = &self.graph.nodes[self.index.resolve(module, &names, None)?];
        let name = self.index.expand(module, &names).last()?.clone();
        let root = node
            .module
            .starts_with(&["core".to_string(), "app".to_string()]);
        (node.kind == Kind::Free && root).then(|| Fun::Free(node.module.clone(), name))
    }
}

/// The children of the root whose out-messages a pattern names.
struct Outs<'a, 'k> {
    known: &'a Known<'k>,
    module: &'a [String],
    found: BTreeSet<String>,
}

impl<'ast> Visit<'ast> for Outs<'_, '_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let child = self.known.child_of_enum(self.module, path, "Out");
        self.found.extend(child);
        visit::visit_path(self, path);
    }
}

/// The children of the root whose out-messages `pat` names.
fn outs(known: &Known, module: &[String], pat: &syn::Pat) -> BTreeSet<String> {
    let mut found = Outs {
        known,
        module,
        found: BTreeSet::new(),
    };
    found.visit_pat(pat);
    found.found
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

impl<'a, 'k> Scan<'a, 'k> {
    pub fn new(known: &'a Known<'k>, module: &'a [String], this: Option<usize>) -> Self {
        Scan {
            known,
            module,
            this,
            touch: Touch::default(),
            routes: Vec::new(),
        }
    }

    /// What `each` of the scan touches on its own, and the routes in it.
    fn inner(&self, each: &mut dyn FnMut(&mut Scan<'a, 'k>)) -> (Touch, Vec<Route>) {
        let mut inner = Scan::new(self.known, self.module, self.this);
        each(&mut inner);
        (inner.touch, inner.routes)
    }

    /// An arm on the out-messages of the children `from` into `body`, at `line`. The arm is a
    /// route of its own: what it touches is no part of the function around it, and the routes in
    /// it are routes of the function.
    fn arm(
        &mut self,
        from: BTreeSet<String>,
        line: usize,
        body: &mut dyn FnMut(&mut Scan<'a, 'k>),
    ) {
        let (touch, routes) = self.inner(body);
        let cond = Touch::default();
        self.routes.push(Route {
            from,
            cond,
            line,
            touch,
        });
        self.routes.extend(routes);
    }

    /// An `if` whose condition may give the value of an `update`: a route from the condition into
    /// the branches. The function visits the branches itself, so the routes in them are its own.
    fn decide(&mut self, e: &syn::ExprIf, line: usize) {
        let (cond, _) = self.inner(&mut |s| s.visit_expr(&e.cond));
        if cond.updates.is_empty() && cond.calls.is_empty() {
            return;
        }
        let (touch, _) = self.inner(&mut |s| {
            s.visit_block(&e.then_branch);
            e.else_branch
                .iter()
                .for_each(|(_, other)| s.visit_expr(other));
        });
        let from = BTreeSet::new();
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
        self.known
            .methods
            .contains(&key)
            .then_some(Fun::Method(key.0, key.1))
    }

    /// The children whose out-message `stmt` matches when it is a `let … else`, after the scan
    /// of its value and of its `else`: the statements after it are an arm.
    fn let_else(&mut self, stmt: &syn::Stmt) -> Option<BTreeSet<String>> {
        let syn::Stmt::Local(local) = stmt else {
            return None;
        };
        let init = local.init.as_ref()?;
        let (_, diverge) = init.diverge.as_ref()?;
        let from = outs(self.known, self.module, &local.pat);
        if from.is_empty() {
            return None;
        }
        self.visit_expr(&init.expr);
        self.visit_expr(diverge);
        Some(from)
    }

    /// A method call on a field of a struct of the root that holds the model of a child: its
    /// `update`, or a method that changes it.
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
        for &model in models {
            let owner = owner(&self.known.graph.nodes[model].module);
            let Some(child) = owner.and_then(|c| self.known.up.get(c)) else {
                continue;
            };
            let update = method == "update";
            if update {
                self.touch.updates.insert(child.clone());
            }
            if update || self.known.changers.contains(&(model, method.clone())) {
                self.touch.targets.insert(child.clone());
            }
        }
        true
    }
}

impl<'ast> Visit<'ast> for Scan<'_, '_> {
    /// A pattern gives no message: a match on a message of a child sends none.
    fn visit_pat(&mut self, _: &'ast syn::Pat) {}

    /// A type gives no message.
    fn visit_type(&mut self, _: &'ast syn::Type) {}

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let child = self.known.child_of_enum(self.module, path, "Msg");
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

    fn visit_block(&mut self, block: &'ast syn::Block) {
        for (i, stmt) in block.stmts.iter().enumerate() {
            if let Some(from) = self.let_else(stmt) {
                let (rest, line) = (&block.stmts[i + 1..], stmt.span().start().line);
                self.arm(from, line, &mut |s| {
                    rest.iter().for_each(|st| s.visit_stmt(st))
                });
                return;
            }
            self.visit_stmt(stmt);
        }
    }

    fn visit_expr_match(&mut self, m: &'ast syn::ExprMatch) {
        self.visit_expr(&m.expr);
        for arm in &m.arms {
            let from = outs(self.known, self.module, &arm.pat);
            if from.is_empty() {
                visit::visit_arm(self, arm);
            } else {
                let line = arm.pat.span().start().line;
                self.arm(from, line, &mut |s| visit::visit_arm(s, arm));
            }
        }
    }

    fn visit_expr_if(&mut self, e: &'ast syn::ExprIf) {
        let line = e.if_token.span.start().line;
        let from = match &*e.cond {
            syn::Expr::Let(binding) => outs(self.known, self.module, &binding.pat),
            _ => BTreeSet::new(),
        };
        if from.is_empty() {
            self.decide(e, line);
            return visit::visit_expr_if(self, e);
        }
        self.visit_expr(&e.cond);
        self.arm(from, line, &mut |s| s.visit_block(&e.then_branch));
        e.else_branch
            .iter()
            .for_each(|(_, other)| self.visit_expr(other));
    }
}
