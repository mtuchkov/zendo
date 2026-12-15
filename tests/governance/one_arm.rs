//! Refactor 2.0 (issue #186): each variant of `Msg` has exactly one arm in the chain of
//! `src/core/app/step.rs`, and each variant of `Cmd` exactly one arm in the chain of
//! `src/runtime/perform.rs`, with no guard and with a pattern that does not narrow a field
//! (docs/milestones/structural-refactor.md, Acceptance). The compiler does not see it while the
//! chains hand the rest on with `other =>`: a variant without an arm reaches the fallback of the
//! core, or the `unreachable!` of `perform`, only when it comes.
//!
//! The check reads the source with `syn`:
//! - it counts the arms in the functions of the chain (`on_input`, `on_disk`, `on_service`;
//!   `writes`, `reads`, `system`); an arm of the enum in any other function of the file fails;
//! - a variant is `Msg::X` or `crate::core::app::Msg::X` (the same for `Cmd`); a variant of
//!   another enum of the same name, `crate::core::docs::Msg::Files`, is not one of them, and a
//!   name that the enum does not have fails;
//! - an arm with several variants, `A | B =>` or `c @ (A | B) =>`, counts for each of them;
//! - an arm that only binds the rest, `other =>`, is the chain, not a handler;
//! - `matches!(msg, …)` is a macro, not an arm;
//! - a field pattern that only binds (`{ path, .. }`, `(a, b)`, `_`) does not narrow; a literal,
//!   a path (`None`, `Why::Tab(_)`) or a nested variant does;
//! - a variant or an arm with `#[cfg]` fails: the count would hold for one configuration only.

use std::collections::BTreeMap;

use syn::spanned::Spanned;
use syn::visit::Visit;
use std::fs;
use syn::visit;

#[path = "one_arm/reading.rs"]
mod reading;

/// One enum and the chain that takes its variants: the file of the enum, its name, the file of
/// the chain, and the functions of the chain.
struct Chain {
    enum_file: &'static str,
    name: &'static str,
    file: &'static str,
    functions: &'static [&'static str],
}

/// The messages and the chain of `step`; the commands and the chain of `perform`.
const CHECKS: [Chain; 2] = [
    Chain { enum_file: "src/core/app/msg.rs", name: "Msg", file: "src/core/app/step.rs", functions: &["on_input", "on_disk", "on_service"] },
    Chain { enum_file: "src/core/app/cmd.rs", name: "Cmd", file: "src/runtime/perform.rs", functions: &["writes", "reads", "system"] },
];

/// The variants of `pub enum <name>` of `source`, in their order. A variant with `#[cfg]`, and an
/// enum that the source does not hold, are an error.
fn variants(source: &str, name: &str) -> Result<Vec<String>, String> {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let found = file.items.iter().find_map(|item| match item {
        syn::Item::Enum(e) if e.ident == name => Some(e),
        _ => None,
    });
    let found = found.ok_or_else(|| format!("no `enum {name}` in the source"))?;
    if let Some(v) = found.variants.iter().find(|v| has_cfg(&v.attrs)) {
        return Err(format!("{name}::{} has #[cfg]: the arms of a variant that exists in one configuration only cannot be counted; give it no #[cfg], or teach this check the configurations", v.ident));
    }
    Ok(found.variants.iter().map(|v| v.ident.to_string()).collect())
}

fn has_cfg(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("cfg"))
}

/// What the arms of the `match` expressions of a source give to the variants of one enum: the
/// number of arms of each variant, and the arms that break a rule.
#[derive(Debug, Default, PartialEq)]
struct Arms {
    count: BTreeMap<String, usize>,
    faults: Vec<String>,
}

/// The arms of each `match` of `source` that name a variant of `name` at their top: counted in
/// the functions `chain`, a fault in any other function.
fn arms(source: &str, name: &str, chain: &[&str]) -> Result<Arms, String> {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut reader = Reader { name, chain, within: Vec::new(), seen: Vec::new(), arms: Arms::default() };
    reader.visit_file(&file);
    let missing = chain.iter().filter(|f| !reader.seen.contains(&f.to_string())).map(|f| format!("no function `{f}` of the chain in the source"));
    reader.arms.faults.extend(missing.collect::<Vec<_>>());
    Ok(reader.arms)
}

struct Reader<'a> {
    name: &'a str,
    chain: &'a [&'a str],
    /// The functions around the code that the reader is in, the outer first.
    within: Vec<String>,
    /// The functions of the chain that the source has at its top.
    seen: Vec<String>,
    arms: Arms,
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        let function = item.sig.ident.to_string();
        if self.within.is_empty() && self.chain.contains(&function.as_str()) {
            self.seen.push(function.clone());
        }
        self.within.push(function);
        visit::visit_item_fn(self, item);
        self.within.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        // A method is no function of the chain, also with the name of one.
        self.within.push(format!("method {}", item.sig.ident));
        visit::visit_impl_item_fn(self, item);
        self.within.pop();
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.arm(arm);
        visit::visit_arm(self, arm);
    }
}

impl Reader<'_> {
    fn arm(&mut self, arm: &syn::Arm) {
        let mut tops = Vec::new();
        top_variants(&arm.pat, self.name, &mut tops);
        let line = arm.pat.span().start().line;
        let name = self.name;
        let fault = |what: &str, variant: &str| format!("line {line}: {name}::{variant}: {what}");
        // The function of the arm: an arm of a closure or of a nested function counts for the
        // function of the chain around it.
        let outer = self.within.first().cloned().unwrap_or_default();
        if !self.chain.contains(&outer.as_str()) {
            let outside = format!("an arm in `{outer}`, outside the chain {:?}: give each variant its one arm in the chain", self.chain);
            return self.arms.faults.extend(tops.iter().map(|(variant, _)| fault(&outside, variant)));
        }
        for (variant, fields) in &tops {
            *self.arms.count.entry(variant.clone()).or_default() += 1;
            let faults = [
                (arm.guard.is_some(), "an arm with an `if` guard: a message or a command that the guard refuses goes on to the next arm"),
                (has_cfg(&arm.attrs), "an arm with #[cfg]: the arm exists in one configuration only"),
                (!fields.iter().all(|field| binds(field)), "an arm whose pattern narrows a field: bind the field and match it inside the arm, with no `_` arm"),
            ];
            self.arms.faults.extend(faults.iter().filter(|(broken, _)| *broken).map(|(_, what)| fault(what, variant)));
        }
    }
}

/// The variants of `name` that the top of `pat` names, each with the patterns of its fields.
fn top_variants<'p>(pat: &'p syn::Pat, name: &str, out: &mut Vec<(String, Vec<&'p syn::Pat>)>) {
    match pat {
        syn::Pat::Or(or) => or.cases.iter().for_each(|case| top_variants(case, name, out)),
        syn::Pat::Paren(paren) => top_variants(&paren.pat, name, out),
        syn::Pat::Ident(syn::PatIdent { subpat: Some((_, sub)), .. }) => top_variants(sub, name, out),
        syn::Pat::Path(p) => out.extend(variant_of(&p.path, name).map(|v| (v, Vec::new()))),
        syn::Pat::TupleStruct(t) => out.extend(variant_of(&t.path, name).map(|v| (v, t.elems.iter().collect()))),
        syn::Pat::Struct(s) => out.extend(variant_of(&s.path, name).map(|v| (v, s.fields.iter().map(|f| &*f.pat).collect()))),
        _ => {}
    }
}

/// The variant that `path` names when it is a path of the enum `name`: `Msg::Tick` or
/// `crate::core::app::Msg::Tick`. A path of another enum with the same name names none.
fn variant_of(path: &syn::Path, name: &str) -> Option<String> {
    let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match &segments[..] {
        [owner, last] if owner == name => Some(last.clone()),
        [krate, core, app, owner, last] if [krate.as_str(), core, app] == ["crate", "core", "app"] && owner == name => Some(last.clone()),
        _ => None,
    }
}

/// A pattern that takes each value of its field: it only binds or skips. An identifier that
/// starts with a capital letter is a path, such as `None`.
fn binds(pat: &syn::Pat) -> bool {
    match pat {
        syn::Pat::Ident(ident) => !ident.ident.to_string().starts_with(char::is_uppercase) && ident.subpat.as_ref().is_none_or(|(_, sub)| binds(sub)),
        syn::Pat::Wild(_) | syn::Pat::Rest(_) => true,
        syn::Pat::Tuple(tuple) => tuple.elems.iter().all(binds),
        syn::Pat::Paren(paren) => binds(&paren.pat),
        syn::Pat::Reference(reference) => binds(&reference.pat),
        syn::Pat::Type(typed) => binds(&typed.pat),
        _ => false,
    }
}

/// What breaks the rule of one arm for each variant of the enum `name` of `enum_source` in the
/// functions `chain` of `chain_source`.
fn faults(enum_source: &str, name: &str, chain_source: &str, chain: &[&str]) -> Result<Vec<String>, String> {
    let variants = variants(enum_source, name)?;
    let arms = arms(chain_source, name, chain)?;
    let missing = variants.iter().filter(|v| !arms.count.contains_key(*v)).map(|v| format!("{name}::{v}: no arm"));
    let unknown = arms.count.keys().filter(|v| !variants.contains(v)).map(|v| format!("{name}::{v}: no such variant in `enum {name}`"));
    let twice = arms.count.iter().filter(|(_, n)| **n > 1).map(|(v, n)| format!("{name}::{v}: {n} arms"));
    Ok(missing.chain(unknown).chain(twice).chain(arms.faults).collect())
}

// docs/milestones/structural-refactor.md, Acceptance: the source check of Refactor 2.0 finds each
// variant of `Msg` in one arm of `step.rs` and each variant of `Cmd` in one arm of `perform.rs`,
// with no guard (issue #186).
#[test]
fn each_msg_and_each_cmd_has_exactly_one_arm() {
    let read = |path: &str| fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let found: Vec<String> = CHECKS
        .iter()
        .flat_map(|c| match faults(&read(c.enum_file), c.name, &read(c.file), c.functions) {
            Ok(faults) => faults.into_iter().map(|f| format!("{}: {f}", c.file)).collect(),
            Err(error) => vec![format!("{}: {error}", c.enum_file)],
        })
        .collect();
    assert!(found.is_empty(), "each variant needs exactly one arm with no guard and no narrowed field:\n{}", found.join("\n"));
}
