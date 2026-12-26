//! LCOM4 of a struct (issue #223): the number of parts of the graph of its methods, where two
//! methods are linked when they use a field of `self` that both use, or one calls the other. A
//! struct with more than one part holds more than one thing (COMP-1).

use std::collections::BTreeSet;

use syn::visit;
use syn::visit::Visit;

use super::macros;

/// A method with a receiver: the fields of `self` that it uses and the methods of `self` that it
/// calls.
#[derive(Default, Debug)]
pub struct Method {
    pub name: String,
    pub fields: BTreeSet<String>,
    pub calls: BTreeSet<String>,
}

fn is_self(expr: &syn::Expr) -> bool {
    matches!(expr, syn::Expr::Path(p) if p.path.is_ident("self"))
}

impl<'ast> Visit<'ast> for Method {
    fn visit_expr_field(&mut self, field: &'ast syn::ExprField) {
        if is_self(&field.base) {
            self.fields.insert(match &field.member {
                syn::Member::Named(name) => name.to_string(),
                syn::Member::Unnamed(index) => index.index.to_string(),
            });
        }
        visit::visit_expr_field(self, field);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if is_self(&call.receiver) {
            self.calls.insert(call.method.to_string());
        }
        visit::visit_expr_method_call(self, call);
    }

    // `Self::name(self, ...)` calls a method too.
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*call.func
            && let [first, name] = p.path.segments.iter().collect::<Vec<_>>()[..]
            && first.ident == "Self"
        {
            self.calls.insert(name.ident.to_string());
        }
        visit::visit_expr_call(self, call);
    }

    // A field and a call inside a common macro of std count as outside it (`macros.rs`).
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macros::visit(self, mac);
        visit::visit_macro(self, mac);
    }
}

/// The parts of the methods: the names of the methods of each part, sorted. Methods with the same
/// name (of two traits) count as one.
pub fn parts(methods: &[Method]) -> Vec<Vec<String>> {
    let mut merged: Vec<Method> = Vec::new();
    for method in methods {
        match merged.iter_mut().find(|m| m.name == method.name) {
            Some(m) => {
                m.fields.extend(method.fields.iter().cloned());
                m.calls.extend(method.calls.iter().cloned());
            }
            None => merged.push(Method {
                name: method.name.clone(),
                fields: method.fields.clone(),
                calls: method.calls.clone(),
            }),
        }
    }
    let linked = |a: &Method, b: &Method| {
        !a.fields.is_disjoint(&b.fields) || a.calls.contains(&b.name) || b.calls.contains(&a.name)
    };
    let mut part: Vec<usize> = (0..merged.len()).collect();
    // Join the parts of each linked pair until no pair joins more.
    let mut changed = true;
    while changed {
        changed = false;
        for (a, b) in (0..merged.len()).flat_map(|a| (a + 1..merged.len()).map(move |b| (a, b))) {
            if part[a] != part[b] && linked(&merged[a], &merged[b]) {
                let (keep, gone) = (part[a].min(part[b]), part[a].max(part[b]));
                part.iter_mut()
                    .filter(|p| **p == gone)
                    .for_each(|p| *p = keep);
                changed = true;
            }
        }
    }
    let ids: BTreeSet<usize> = part.iter().copied().collect();
    let mut groups: Vec<Vec<String>> = ids
        .iter()
        .map(|id| {
            let mut names: Vec<String> = merged
                .iter()
                .zip(&part)
                .filter(|(_, p)| *p == id)
                .map(|(m, _)| m.name.clone())
                .collect();
            names.sort();
            names
        })
        .collect();
    groups.sort();
    groups
}
