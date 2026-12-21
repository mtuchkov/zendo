//! What the facts of the queries need to know of the types of the program (`facts.rs`): the
//! types that each type holds, the structs and the enums that are no value, the enums with no
//! field, the open fields, the type aliases, the types that deref to another type, and the
//! methods of a model that no `impl` block of the model shows.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};

use super::nodes::{Index, Source, inner_path, walk};

/// The types that each type holds in a field or in a variant: the edges `has`.
pub type Has = BTreeMap<usize, Vec<usize>>;

/// `from` and the types under it through the edges `has`.
pub fn reach(has: &Has, from: usize) -> BTreeSet<usize> {
    let (mut seen, mut next) = (BTreeSet::from([from]), vec![from]);
    while let Some(n) = next.pop() {
        let held = has.get(&n).into_iter().flatten().copied();
        next.extend(held.filter(|h| seen.insert(*h)));
    }
    seen
}

/// Finds a trait object, an `impl` trait or a function pointer in a type.
#[derive(Default)]
struct Opaque(bool);

impl<'ast> Visit<'ast> for Opaque {
    fn visit_type(&mut self, ty: &'ast syn::Type) {
        use syn::Type::{BareFn, ImplTrait, TraitObject};
        self.0 |= matches!(ty, TraitObject(_) | ImplTrait(_) | BareFn(_));
        visit::visit_type(self, ty);
    }
}

/// The fields of a struct or of the variants of an enum, with the generics of the item.
fn fields(item: &syn::Item) -> Option<(&syn::Generics, Vec<&syn::Field>)> {
    match item {
        syn::Item::Struct(s) => Some((&s.generics, s.fields.iter().collect())),
        syn::Item::Enum(e) => Some((
            &e.generics,
            e.variants.iter().flat_map(|v| &v.fields).collect(),
        )),
        _ => None,
    }
}

/// True for a struct or an enum that is no value: it has a lifetime, or a field that holds a
/// trait object, an `impl` trait or a function.
fn no_value(item: &syn::Item) -> bool {
    let Some((generics, fields)) = fields(item) else {
        return false;
    };
    let mut opaque = Opaque::default();
    fields.iter().for_each(|f| opaque.visit_type(&f.ty));
    generics.lifetimes().next().is_some() || opaque.0
}

/// What the program says of its types.
pub struct Types<'g> {
    pub has: &'g Has,
    /// The structs and the enums that are no value (`no_value`).
    pub no_value: BTreeSet<usize>,
    /// The enums whose variants carry no field: a value like a flag.
    pub fieldless: BTreeSet<usize>,
    /// The named fields of each struct that another module can read: a private field is no door.
    pub open_fields: BTreeSet<(usize, String)>,
    /// The type aliases, by their module and their name.
    pub aliases: BTreeMap<(Vec<String>, String), syn::Type>,
    /// The types that implement `Deref` or `DerefMut`: a read of a field passes through them.
    pub derefs: BTreeSet<usize>,
    /// The names of the default methods of each trait.
    defaults: BTreeMap<usize, Vec<String>>,
    /// The `impl` blocks of a trait: the type, the trait, and the names of the methods of the
    /// block.
    trait_impls: Vec<(Target, Option<usize>, Vec<String>)>,
}

/// The type of an `impl` block of a trait.
#[derive(Clone, Copy)]
enum Target {
    /// A type of the program.
    Type(usize),
    /// A type parameter of the block, a blanket impl: it can be any type, each model too.
    Blanket,
    /// A type that is not in the program.
    Other,
}

/// True if `ty`, behind references, is a type parameter of `generics`.
fn blanket(generics: &syn::Generics, ty: &syn::Type) -> bool {
    let ty = match ty {
        syn::Type::Reference(r) => &*r.elem,
        other => other,
    };
    let syn::Type::Path(p) = ty else { return false };
    let name = p.path.get_ident();
    generics.type_params().any(|t| Some(&t.ident) == name)
}

impl<'g> Types<'g> {
    pub fn of(index: &Index, sources: &[Source], has: &'g Has) -> Self {
        let mut types = Types {
            has,
            no_value: BTreeSet::new(),
            fieldless: BTreeSet::new(),
            open_fields: BTreeSet::new(),
            aliases: BTreeMap::new(),
            derefs: BTreeSet::new(),
            defaults: BTreeMap::new(),
            trait_impls: Vec::new(),
        };
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                types.add(index, item, module);
            });
        }
        types
    }

    fn add(&mut self, index: &Index, item: &syn::Item, module: &[String]) {
        let name = match item {
            syn::Item::Type(t) => {
                let place = (module.to_vec(), t.ident.to_string());
                self.aliases.insert(place, (*t.ty).clone());
                return;
            }
            syn::Item::Impl(block) => return self.trait_impl(index, block, module),
            syn::Item::Trait(t) => return self.defaults_of(index, t, module),
            syn::Item::Struct(s) => &s.ident,
            syn::Item::Enum(e) => &e.ident,
            _ => return,
        };
        let Some(node) = index.resolve(module, &[name.to_string()], None) else {
            return;
        };
        if no_value(item) {
            self.no_value.insert(node);
        }
        match item {
            syn::Item::Enum(e) if e.variants.iter().all(|v| v.fields.is_empty()) => {
                self.fieldless.insert(node);
            }
            syn::Item::Struct(s) => {
                let open = s
                    .fields
                    .iter()
                    .filter(|f| !matches!(f.vis, syn::Visibility::Inherited));
                let names = open.filter_map(|f| f.ident.as_ref().map(ToString::to_string));
                self.open_fields.extend(names.map(|n| (node, n)));
            }
            _ => {}
        }
    }

    /// Keeps the names of the default methods of the trait `t`.
    fn defaults_of(&mut self, index: &Index, t: &syn::ItemTrait, module: &[String]) {
        let Some(node) = index.resolve(module, &[t.ident.to_string()], None) else {
            return;
        };
        let names = t.items.iter().filter_map(|item| match item {
            syn::TraitItem::Fn(f) if f.default.is_some() => Some(f.sig.ident.to_string()),
            _ => None,
        });
        self.defaults.entry(node).or_default().extend(names);
    }

    /// Keeps the `impl` block of a trait with its type and its methods, and marks the type when the
    /// trait is `Deref` or `DerefMut`.
    fn trait_impl(&mut self, index: &Index, block: &syn::ItemImpl, module: &[String]) {
        let Some((_, path, _)) = &block.trait_ else {
            return;
        };
        let of = inner_path(&block.self_ty).and_then(|p| index.resolve(module, &p, None));
        let name = path.segments.last().map(|s| s.ident.to_string());
        if matches!(name.as_deref(), Some("Deref" | "DerefMut")) {
            self.derefs.extend(of);
        }
        let of = match of {
            _ if blanket(&block.generics, &block.self_ty) => Target::Blanket,
            Some(node) => Target::Type(node),
            None => Target::Other,
        };
        let trait_path: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let tr = index.resolve(module, &trait_path, None);
        let names = block.items.iter().filter_map(|item| match item {
            syn::ImplItem::Fn(f) => Some(f.sig.ident.to_string()),
            _ => None,
        });
        self.trait_impls.push((of, tr, names.collect()));
    }

    /// The methods of each of `models` that no `impl` block of the model shows: the default
    /// methods of a trait that the model implements and does not override, and each method of a
    /// blanket impl, which can implement its trait for each model.
    pub fn unseen(&self, models: &BTreeSet<usize>) -> BTreeSet<(usize, String)> {
        let unseen = self.trait_impls.iter().flat_map(|(of, tr, names)| {
            let defaults = tr.and_then(|t| self.defaults.get(&t)).into_iter().flatten();
            let defaults = defaults.filter(|d| !names.contains(d));
            let (to, own): (Vec<usize>, &[String]) = match *of {
                Target::Type(n) if models.contains(&n) => (vec![n], &[]),
                Target::Blanket => (models.iter().copied().collect(), names),
                _ => (Vec::new(), &[]),
            };
            let names: Vec<&String> = defaults.chain(own).collect();
            to.into_iter()
                .flat_map(move |n| names.clone().into_iter().map(move |d| (n, d.clone())))
        });
        unseen.collect()
    }
}
