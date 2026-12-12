//! Refactor 2.0 (issue #186): each variant of `Msg` has exactly one arm in the chain of
//! `src/core/app/step.rs`, and each variant of `Cmd` exactly one arm in the chain of
//! `src/runtime/perform.rs`, with no guard and with a pattern that does not narrow a field
//! (docs/milestones/structural-refactor.md, Acceptance). The compiler does not see it while the
//! chains hand the rest on with `other =>`: a variant without an arm reaches the fallback of the
//! core, or the `unreachable!` of `perform`, only when it comes.
//!
//! The check reads the source with `syn`:
//! - an arm with several variants, `A | B =>` or `c @ (A | B) =>`, counts for each of them;
//! - an arm that only binds the rest, `other =>`, is the chain, not a handler;
//! - `matches!(msg, …)` is a macro, not an arm;
//! - a field pattern that only binds (`{ path, .. }`, `(a, b)`, `_`) does not narrow; a literal,
//!   a path (`None`, `Why::Tab(_)`) or a nested variant does;
//! - a variant or an arm with `#[cfg]` fails: the count would hold for one configuration only.

use std::collections::BTreeMap;

use syn::spanned::Spanned;
use syn::visit::Visit;

#[path = "one_arm/reading.rs"]
mod reading;

/// The enum of the messages and the file of the chain that takes them; the same for the commands.
const CHECKS: [(&str, &str, &str); 2] = [("src/core/app/msg.rs", "Msg", "src/core/app/step.rs"), ("src/core/app/cmd.rs", "Cmd", "src/runtime/perform.rs")];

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

/// The arms of each `match` of `source` that name a variant of `name` at their top.
fn arms(source: &str, name: &str) -> Result<Arms, String> {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut reader = Reader { name, arms: Arms::default() };
    reader.visit_file(&file);
    Ok(reader.arms)
}

struct Reader<'a> {
    name: &'a str,
    arms: Arms,
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.arm(arm);
        syn::visit::visit_arm(self, arm);
    }
}

impl Reader<'_> {
    fn arm(&mut self, arm: &syn::Arm) {
        let mut tops = Vec::new();
        top_variants(&arm.pat, self.name, &mut tops);
        let line = arm.pat.span().start().line;
        let name = self.name;
        let fault = |what: &str, variant: &str| format!("line {line}: {name}::{variant}: {what}");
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
/// `crate::core::app::Msg::Tick`.
fn variant_of(path: &syn::Path, name: &str) -> Option<String> {
    let segments: Vec<&syn::PathSegment> = path.segments.iter().collect();
    match segments[..] {
        [.., owner, last] if owner.ident == name => Some(last.ident.to_string()),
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
/// chain of `chain_source`.
fn faults(enum_source: &str, name: &str, chain_source: &str) -> Result<Vec<String>, String> {
    let variants = variants(enum_source, name)?;
    let arms = arms(chain_source, name)?;
    let missing = variants.iter().filter(|v| !arms.count.contains_key(*v)).map(|v| format!("{name}::{v}: no arm"));
    let twice = arms.count.iter().filter(|(_, n)| **n > 1).map(|(v, n)| format!("{name}::{v}: {n} arms"));
    Ok(missing.chain(twice).chain(arms.faults).collect())
}

// docs/milestones/structural-refactor.md, Acceptance: the source check of Refactor 2.0 finds each
// variant of `Msg` in one arm of `step.rs` and each variant of `Cmd` in one arm of `perform.rs`,
// with no guard (issue #186).
#[test]
fn each_msg_and_each_cmd_has_exactly_one_arm() {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let found: Vec<String> = CHECKS
        .iter()
        .flat_map(|(enum_file, name, chain_file)| match faults(&read(enum_file), name, &read(chain_file)) {
            Ok(faults) => faults.into_iter().map(|f| format!("{chain_file}: {f}")).collect(),
            Err(error) => vec![format!("{enum_file}: {error}")],
        })
        .collect();
    assert!(found.is_empty(), "each variant needs exactly one arm with no guard and no narrowed field:\n{}", found.join("\n"));
}
