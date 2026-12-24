//! What a fact is: the types that a query takes and gives (pattern 4 of
//! docs/guides/elm-refactoring.md, `queries.rs`). A fact is a value of std or a time of `chrono`
//! in a time zone, or a value of a type of the child or of `shared` that holds no borrow, no trait
//! and no function, and reaches no model, no type that the model holds but an enum with no field,
//! and no type of another component.

use std::collections::BTreeSet;

use super::nodes::Index;
use super::type_marks::{Types, reach};
use super::{Graph, component};

/// The value types of std (and the date of `chrono`) that a query may give: a flag, a number, a
/// char, a text, a path, an instant, a system time, a duration and a date.
const FACTS: &str = "bool char str String u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize \
                     f32 f64 Path PathBuf Instant SystemTime Duration NaiveDate";

/// The types of std that a query may give when each type that they carry is a fact.
const HOLDERS: &str = "Option Result Vec BTreeSet BTreeMap HashSet HashMap";

/// A time of `chrono` in a time zone is a fact, as an instant is (step 4 of the skill of a
/// component: "a time, a date"): `DateTime` carries one of these zones.
const ZONED: &str = "DateTime";
const ZONES: &str = "Local Utc FixedOffset";

/// True if `name` is a word of `list`.
fn listed(list: &str, name: &str) -> bool {
    list.split_whitespace().any(|word| word == name)
}

/// What decides whether a type of a method of the model `model` in `module` is a fact.
pub struct Facts<'g> {
    pub graph: &'g Graph,
    pub index: &'g Index,
    pub types: &'g Types<'g>,
    pub module: &'g [String],
    pub model: usize,
    /// The model and each type that it holds: a copy of one is a part of the model.
    pub part: &'g BTreeSet<usize>,
}

impl Facts<'_> {
    /// True if `ty` is a fact; `behind` is true behind a reference, where only std may be.
    pub fn fact(&self, ty: &syn::Type, behind: bool) -> bool {
        match ty {
            syn::Type::Reference(r) => self.fact(&r.elem, true),
            syn::Type::Paren(p) => self.fact(&p.elem, behind),
            syn::Type::Group(g) => self.fact(&g.elem, behind),
            syn::Type::Tuple(t) => t.elems.iter().all(|e| self.fact(e, behind)),
            syn::Type::Slice(s) => self.fact(&s.elem, behind),
            syn::Type::Array(a) => self.fact(&a.elem, behind),
            syn::Type::Path(p) if p.qself.is_none() => self.path(&p.path, behind),
            _ => false,
        }
    }

    /// True if the type `path` is a fact: a local alias of a fact, a value of the child or of
    /// `shared`, a fact of std, or a holder of std of facts. The name of an alias of another
    /// module is none, nor a name that a `use … as` of the module gives another item.
    fn path(&self, path: &syn::Path, behind: bool) -> bool {
        let Some(last) = path.segments.last() else {
            return false;
        };
        let carried: Vec<&syn::GenericArgument> = match &last.arguments {
            syn::PathArguments::None => Vec::new(),
            syn::PathArguments::AngleBracketed(a) => a.args.iter().collect(),
            syn::PathArguments::Parenthesized(_) => return false,
        };
        let facts = carried.iter().all(|arg| match arg {
            syn::GenericArgument::Type(t) => self.fact(t, behind),
            _ => false,
        });
        let name = last.ident.to_string();
        let local = (path.segments.len() == 1)
            .then(|| {
                self.types
                    .aliases
                    .get(&(self.module.to_vec(), name.clone()))
            })
            .flatten();
        if let Some(ty) = local {
            return carried.is_empty() && self.fact(ty, behind);
        }
        if self.types.aliases.keys().any(|(_, alias)| *alias == name) {
            return false;
        }
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let std = self.index.expand(self.module, &names).last() == names.last();
        match self.index.resolve(self.module, &names, Some(self.model)) {
            Some(node) => !behind && facts && self.value(node),
            None if listed(FACTS, &name) => std && carried.is_empty(),
            None if listed(ZONED, &name) => std && self.zoned(&carried),
            None => std && listed(HOLDERS, &name) && facts,
        }
    }

    /// True if `carried` is one time zone of `chrono`, the argument of a `DateTime`, and no type
    /// of the program.
    fn zoned(&self, carried: &[&syn::GenericArgument]) -> bool {
        let [syn::GenericArgument::Type(syn::Type::Path(zone))] = carried else {
            return false;
        };
        let names: Vec<String> = zone
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let last = names.last().map_or("", String::as_str);
        listed(ZONES, last)
            && zone.qself.is_none()
            && self
                .index
                .resolve(self.module, &names, Some(self.model))
                .is_none()
    }

    /// True if `node` and each type that it holds belong to the component of the model or to
    /// `shared`, are no model, are values, and are no type that the model holds but an enum with
    /// no field.
    pub fn value(&self, node: usize) -> bool {
        let home = component(&self.graph.nodes[self.model].module);
        let types = self.types;
        reach(types.has, node).into_iter().all(|n| {
            let of = component(&self.graph.nodes[n].module);
            (of == home || of == Some("shared"))
                && !self.graph.models.contains(&n)
                && (!self.part.contains(&n) || types.fieldless.contains(&n))
                && !types.no_value.contains(&n)
        })
    }
}
