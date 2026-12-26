//! The nodes of the app graph (issue #223): the structs, the enums and the traits of `src/`, and
//! the free code of each module (its functions, constants and statics); the modules, the names
//! that the `use` items of each module bring, its type aliases, and the node that a path names.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::edges::Paths;
use super::rust_files::of_tests;
use super::uses;

/// A source file: its path, its module from `crate` (with no `crate`), and its syntax tree.
pub struct Source {
    pub file: String,
    pub module: Vec<String>,
    pub tree: syn::File,
}

/// What a node is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Struct,
    Enum,
    Trait,
    /// The free functions, constants and statics of a module.
    Free,
}

/// A node of the graph: a type, or the free code of a module.
#[derive(Clone)]
pub struct Node {
    pub module: Vec<String>,
    pub name: String,
    pub kind: Kind,
}

impl Node {
    /// The path of the node from `crate`: `core::agent::Agent`, or `core::app::conflict::fn` for
    /// the free code of a module.
    pub fn id(&self) -> String {
        self.module
            .iter()
            .chain([&self.name])
            .cloned()
            .collect::<Vec<_>>()
            .join("::")
    }
}

/// A place: a module and a name in it.
type Place = (Vec<String>, String);

/// A name that a `use` item brings, with its path from `crate`; none for another crate, and `*`
/// for a glob (`cells::uses_of`).
type Named = (String, Option<Vec<String>>);

/// The nodes of the code, and what a lookup of a path needs.
#[derive(Default)]
pub struct Index {
    pub nodes: Vec<Node>,
    places: BTreeMap<Place, usize>,
    free: BTreeMap<Vec<String>, usize>,
    /// The functions, constants and statics of each module, which name its free code.
    free_names: BTreeSet<Place>,
    /// The names of all free items, so that a name that no free item has (a variable) is no
    /// lookup.
    callable: BTreeSet<String>,
    modules: BTreeSet<Vec<String>>,
    uses: BTreeMap<Vec<String>, Vec<Named>>,
    aliases: BTreeMap<Place, Vec<String>>,
    /// Each path that the type of each alias names: the parts of a tuple, the arguments of a
    /// generic, so that an alias hides no edge.
    alias_types: BTreeMap<Place, Vec<Vec<String>>>,
}

/// The attributes of an item.
fn attrs_of(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        _ => &[],
    }
}

/// Calls `each` for each item of `items` and of their inline modules, with its module; an item of
/// the unit tests (`#[cfg(test)]`) and all that it holds are skipped.
pub fn walk<'a>(
    items: &'a [syn::Item],
    module: &[String],
    each: &mut dyn FnMut(&'a syn::Item, &[String]),
) {
    for item in items.iter().filter(|item| !of_tests(attrs_of(item))) {
        each(item, module);
        if let syn::Item::Mod(inner) = item
            && let Some((_, content)) = &inner.content
        {
            walk(content, &child(module, &inner.ident.to_string()), each);
        }
    }
}

fn child(module: &[String], name: &str) -> Vec<String> {
    module.iter().cloned().chain([name.to_string()]).collect()
}

/// The use tree `a::b::<tree>` for the path `[a, b]`.
fn nest(path: &[String], tree: syn::UseTree) -> syn::UseTree {
    path.iter().rev().fold(tree, |tree, part| {
        let ident = syn::Ident::new(part, proc_macro2::Span::call_site());
        syn::UseTree::Path(syn::UsePath {
            ident,
            colon2_token: Default::default(),
            tree: Box::new(tree),
        })
    })
}

/// The `use` items in the bodies of the functions of an item.
#[derive(Default)]
struct InnerUses(Vec<syn::ItemUse>);

impl<'ast> Visit<'ast> for InnerUses {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.0.push(item.clone());
    }
}

/// The holders that give their value through `Deref`: a type behind one of them is the type held.
const BOXES: [&str; 3] = ["Box", "Rc", "Arc"];

/// The segments of the outer path of a type, behind references and `Box`, `Rc` and `Arc`, and
/// `Kept`, the holder of a pillar of the root (`core/app/shown.rs`), which gives its value through
/// `Deref` as `Box` does: a field of `App` that keeps a pillar holds the pillar, and a read through
/// it is a read of the pillar (D-R1-2).
pub fn inner_path(ty: &syn::Type) -> Option<Vec<String>> {
    held_path(ty, &[&BOXES[..], &["Kept"]].concat())
}

/// The segments of the path of the type of an `impl` block, behind references and `Box`, `Rc` and
/// `Arc`: the methods of `Kept` are its own, not those of the pillar that it keeps.
pub fn self_path(ty: &syn::Type) -> Option<Vec<String>> {
    held_path(ty, &BOXES)
}

/// The segments of the outer path of `ty`, behind references and the holders `holders`.
fn held_path(ty: &syn::Type, holders: &[&str]) -> Option<Vec<String>> {
    match ty {
        syn::Type::Reference(r) => held_path(&r.elem, holders),
        syn::Type::Paren(p) => held_path(&p.elem, holders),
        syn::Type::Group(g) => held_path(&g.elem, holders),
        syn::Type::Path(p) => {
            let last = p.path.segments.last()?;
            let boxed = holders.contains(&last.ident.to_string().as_str());
            let held = match &last.arguments {
                syn::PathArguments::AngleBracketed(args) if boxed => args.args.first(),
                _ => None,
            };
            match held {
                Some(syn::GenericArgument::Type(t)) => held_path(t, holders),
                _ => Some(
                    p.path
                        .segments
                        .iter()
                        .map(|s| s.ident.to_string())
                        .collect(),
                ),
            }
        }
        _ => None,
    }
}

impl Index {
    /// The index of `sources`: their modules first, then their nodes, `use` names and aliases.
    pub fn of(sources: &[Source]) -> Self {
        let mut index = Self::default();
        for source in sources {
            (0..=source.module.len()).for_each(|n| {
                index.modules.insert(source.module[..n].to_vec());
            });
            walk(&source.tree.items, &source.module, &mut |item, module| {
                if let syn::Item::Mod(inner) = item {
                    index
                        .modules
                        .insert(child(module, &inner.ident.to_string()));
                }
            });
        }
        let mut uses: BTreeMap<Vec<String>, Vec<syn::Item>> = BTreeMap::new();
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                let found = index.item(item, module);
                uses.entry(module.to_vec())
                    .or_default()
                    .extend(found.into_iter().map(syn::Item::Use));
            });
        }
        // Twice: a `use` can start with a name that another `use` of the module brings
        // (`use crate::core::agent::conversation::chat_input::composer;` and `pub use composer::Composer;`).
        for (module, items) in uses {
            let names = |items: &[syn::Item], known: &[Named]| {
                let items = items
                    .iter()
                    .map(|item| index.rooted(item.clone(), &module, known))
                    .collect();
                uses::uses_of(
                    &syn::File {
                        shebang: None,
                        attrs: Vec::new(),
                        items,
                    },
                    &module,
                )
            };
            let first = names(&items, &[]);
            let found = names(&items, &first);
            index.uses.insert(module.clone(), found);
        }
        index
    }

    /// Adds the node or the alias of `item`; gives its `use` items, those of its bodies too.
    fn item(&mut self, item: &syn::Item, module: &[String]) -> Vec<syn::ItemUse> {
        let mut node = |name: &syn::Ident, kind| {
            let place = (module.to_vec(), name.to_string());
            self.places.insert(place, self.nodes.len());
            self.nodes.push(Node {
                module: module.to_vec(),
                name: name.to_string(),
                kind,
            });
        };
        match item {
            syn::Item::Struct(i) => node(&i.ident, Kind::Struct),
            syn::Item::Enum(i) => node(&i.ident, Kind::Enum),
            syn::Item::Trait(i) => node(&i.ident, Kind::Trait),
            syn::Item::Use(u) => return vec![u.clone()],
            syn::Item::Type(t) => {
                let place = (module.to_vec(), t.ident.to_string());
                let mut paths = Paths::default();
                paths.visit_type(&t.ty);
                // A type or constant parameter of the alias (`type W<T> = Box<T>;`,
                // `type Q<const N: usize> = [C; N];`) names no item of the code.
                let types = t.generics.type_params().map(|p| p.ident.to_string());
                let consts = t.generics.const_params().map(|p| p.ident.to_string());
                let params: BTreeSet<String> = types.chain(consts).collect();
                let own = |path: &Vec<String>| matches!(&path[..], [one] if params.contains(one));
                let types = paths
                    .0
                    .into_iter()
                    .map(|(path, _)| path)
                    .filter(|path| !own(path))
                    .collect();
                self.alias_types.insert(place.clone(), types);
                let inner = inner_path(&t.ty).filter(|path| !own(path));
                self.aliases.extend(inner.map(|path| (place, path)));
            }
            _ => {}
        }
        let free = match item {
            syn::Item::Fn(f) => Some(&f.sig.ident),
            syn::Item::Const(c) => Some(&c.ident),
            syn::Item::Static(s) => Some(&s.ident),
            _ => None,
        };
        if let Some(name) = free {
            self.free_of(module);
            self.free_names.insert((module.to_vec(), name.to_string()));
            self.callable.insert(name.to_string());
        }
        let mut inner = InnerUses::default();
        match item {
            syn::Item::Fn(f) => inner.visit_block(&f.block),
            syn::Item::Impl(i) => inner.visit_item_impl(i),
            syn::Item::Trait(t) => inner.visit_item_trait(t),
            _ => {}
        }
        inner.0
    }

    /// The node of the free code of `module`, added when it is new.
    pub fn free_of(&mut self, module: &[String]) -> usize {
        if let Some(&id) = self.free.get(module) {
            return id;
        }
        let id = self.nodes.len();
        self.nodes.push(Node {
            module: module.to_vec(),
            name: "fn".into(),
            kind: Kind::Free,
        });
        self.free.insert(module.to_vec(), id);
        id
    }

    /// The node of the free code of `module`, if it has free code.
    pub fn free(&self, module: &[String]) -> Option<usize> {
        self.free.get(module).copied()
    }

    /// The node that `module` declares with the name `name`.
    pub fn place(&self, module: &[String], name: &str) -> Option<usize> {
        self.places
            .get(&(module.to_vec(), name.to_string()))
            .copied()
    }

    /// A `use` item whose path is relative, from the crate `zendo`, from a child module or from a
    /// name that another `use` of the module brings (`known`), with its path from `crate` or
    /// `self`, so that `cells::uses_of` resolves it.
    fn rooted(&self, item: syn::Item, module: &[String], known: &[Named]) -> syn::Item {
        let syn::Item::Use(mut u) = item else {
            return item;
        };
        let syn::UseTree::Path(path) = &u.tree else {
            return syn::Item::Use(u);
        };
        let name = path.ident.to_string();
        // A child module comes before a `use` name: `pub use ask::{Question, ask};` names the
        // module `ask`, not the function `ask` that the same item brings.
        let from = match known.iter().find(|(alias, _)| *alias == name) {
            _ if name == "zendo" => vec!["crate".to_string()],
            _ if self.modules.contains(&child(module, &name)) => vec!["self".to_string(), name],
            Some((_, Some(full))) => ["crate".to_string()]
                .into_iter()
                .chain(full.iter().cloned())
                .collect(),
            _ => return syn::Item::Use(u),
        };
        u.tree = nest(&from, (*path.tree).clone());
        syn::Item::Use(u)
    }

    /// The node that `path`, as the code of `module` writes it, names; `this` is the node of
    /// `Self`. A path of another crate names none.
    pub fn resolve(
        &self,
        module: &[String],
        path: &[String],
        this: Option<usize>,
    ) -> Option<usize> {
        self.resolve_seen(module, path, this, &mut BTreeSet::new())
    }

    /// Each node that `path` names: the node of `resolve`, and where the path goes through a type
    /// alias, each node that the type of the alias names (a part of a tuple, an argument of a
    /// generic), also through an alias in it: an alias hides no edge.
    pub fn resolve_all(
        &self,
        module: &[String],
        path: &[String],
        this: Option<usize>,
    ) -> Vec<usize> {
        let mut seen = BTreeSet::new();
        let mut found: BTreeSet<usize> = self
            .resolve_seen(module, path, this, &mut seen)
            .into_iter()
            .collect();
        let mut aliases: Vec<Place> = self.aliases_in(seen);
        let mut done = BTreeSet::new();
        while let Some(place) = aliases.pop() {
            if !done.insert(place.clone()) {
                continue;
            }
            for inner in &self.alias_types[&place] {
                let mut seen = BTreeSet::new();
                found.extend(self.resolve_seen(&place.0, inner, None, &mut seen));
                aliases.extend(self.aliases_in(seen));
            }
        }
        found.into_iter().collect()
    }

    /// The type aliases among the places `seen` that a lookup went through.
    fn aliases_in(&self, seen: BTreeSet<Place>) -> Vec<Place> {
        seen.into_iter()
            .filter(|place| self.alias_types.contains_key(place))
            .collect()
    }

    fn resolve_seen(
        &self,
        module: &[String],
        path: &[String],
        this: Option<usize>,
        seen: &mut BTreeSet<Place>,
    ) -> Option<usize> {
        let first = path.first()?;
        // `self` or `super` at the end names a module, which no node is.
        if matches!(path.last()?.as_str(), "self" | "super") {
            return None;
        }
        match first.as_str() {
            "Self" => this,
            "crate" | "zendo" => self.absolute(&path[1..], seen),
            "self" => self.absolute(&[module, &path[1..]].concat(), seen),
            "super" => {
                let up = path.iter().take_while(|part| *part == "super").count();
                self.absolute(
                    &[&module[..module.len().saturating_sub(up)], &path[up..]].concat(),
                    seen,
                )
            }
            // A variable, or a function of another crate: no free item of the code has the name.
            _ if path.len() == 1 && !self.callable.contains(first) => {
                first.starts_with(char::is_uppercase).then_some(())?;
                self.relative(module, path, seen)
            }
            _ => self.relative(module, path, seen),
        }
    }

    /// `path` with its first name in place of the path that a `use` of `module` gives it
    /// (`use crate::a::b as c;` makes `c::d` the path `crate::a::b::d`), so that a renamed import
    /// keeps the name of what it brings; `path` itself when no `use` names it.
    pub fn expand(&self, module: &[String], path: &[String]) -> Vec<String> {
        let full = path.first().and_then(|first| {
            let found = self.uses_of(module).iter().find(|(name, _)| name == first);
            found.and_then(|(_, full)| full.clone())
        });
        match full {
            Some(full) => ["crate".to_string()]
                .into_iter()
                .chain(full)
                .chain(path[1..].iter().cloned())
                .collect(),
            None => path.to_vec(),
        }
    }

    fn uses_of(&self, module: &[String]) -> &[Named] {
        self.uses.get(module).map_or(&[], Vec::as_slice)
    }

    fn globs<'a>(&'a self, module: &[String]) -> impl Iterator<Item = &'a Vec<String>> + 'a {
        self.uses_of(module)
            .iter()
            .filter(|(name, _)| name == "*")
            .filter_map(|(_, path)| path.as_ref())
    }

    /// A path that starts with a name: a `use` name, a child module, a type that the module sees,
    /// or a module that a glob brings.
    fn relative(
        &self,
        module: &[String],
        path: &[String],
        seen: &mut BTreeSet<Place>,
    ) -> Option<usize> {
        if let Some((_, full)) = self
            .uses_of(module)
            .iter()
            .find(|(name, _)| *name == path[0])
        {
            return self.absolute(&[full.as_deref()?, &path[1..]].concat(), seen);
        }
        if self.modules.contains(&child(module, &path[0])) {
            return self.absolute(&[module, path].concat(), seen);
        }
        if let Some(found) = self.lookup(module, &path[0], path.len() == 1, seen) {
            return Some(found);
        }
        let globbed = self
            .globs(module)
            .find(|glob| self.modules.contains(&child(glob, &path[0])))
            .cloned();
        globbed.and_then(|glob| self.absolute(&[&glob, path].concat(), seen))
    }

    /// A path from `crate`: its modules, then the name of a type or of a free item; what follows
    /// it (a variant, a method) does not matter. A module that a `use` re-exports is a module of
    /// the path too. A path that ends at a module names the item of
    /// its parent with that name, as a module is no value and no type: `atomic::update(..)` and
    /// `use super::layout;` name a function (issues #254 and #304). A name that a `use` brings
    /// from another crate names no type below (issue #304).
    fn absolute(&self, path: &[String], seen: &mut BTreeSet<Place>) -> Option<usize> {
        let depth = (0..path.len())
            .take_while(|&n| self.modules.contains(&path[..=n]))
            .count()
            .min(path.len().saturating_sub(1));
        let (module, name) = (&path[..depth], path.get(depth)?);
        // A name with more after it that a `use` of the module brings from a module (`pub use
        // composer::chips;`): the path goes on in that module.
        let through = self.uses_of(module).iter().find_map(|(alias, full)| {
            let full = full.as_ref().filter(|full| self.modules.contains(*full))?;
            (alias == name && depth + 1 < path.len()).then_some(full)
        });
        if let Some(full) = through
            && seen.insert((module.to_vec(), name.clone()))
        {
            return self.absolute(&[full, &path[depth + 1..]].concat(), seen);
        }
        let foreign = self
            .uses_of(module)
            .iter()
            .any(|(alias, full)| alias == name && full.is_none());
        self.lookup(module, name, depth + 1 == path.len(), seen)
            .or_else(|| (!foreign).then(|| self.below(module, name)).flatten())
    }

    /// The type `name` that `module` declares, or its free code when `name` is a free item of it,
    /// or what it brings with a `use`, an alias or a glob. A free item is only the last name of a
    /// path (`last`): a name with more after it is a type or a module.
    fn lookup(
        &self,
        module: &[String],
        name: &str,
        last: bool,
        seen: &mut BTreeSet<Place>,
    ) -> Option<usize> {
        let found = self.lookup_any(module, name, seen);
        found.filter(|&id| last || self.nodes[id].kind != Kind::Free)
    }

    fn lookup_any(
        &self,
        module: &[String],
        name: &str,
        seen: &mut BTreeSet<Place>,
    ) -> Option<usize> {
        if !seen.insert((module.to_vec(), name.to_string())) {
            return None;
        }
        if let Some(id) = self.place(module, name) {
            return Some(id);
        }
        if self
            .free_names
            .contains(&(module.to_vec(), name.to_string()))
        {
            return self.free(module);
        }
        let place = (module.to_vec(), name.to_string());
        if let Some(path) = self.aliases.get(&place) {
            return self.resolve_seen(module, path, None, seen);
        }
        // An alias with no single path (a tuple, `dyn`, a fn pointer, an array) names no one node:
        // the lookup stops at it, and `resolve_all` gives its types.
        if self.alias_types.contains_key(&place) {
            return None;
        }
        if let Some((_, full)) = self.uses_of(module).iter().find(|(alias, _)| alias == name) {
            return self.absolute(full.as_deref()?, seen);
        }
        let globs: Vec<Vec<String>> = self.globs(module).cloned().collect();
        globs
            .iter()
            .find_map(|glob| self.lookup_any(glob, name, seen))
    }

    /// The type `name` in the nearest module under `module`, which `module` re-exports in a way
    /// that the lookup does not follow; none when two modules at that depth declare it.
    fn below(&self, module: &[String], name: &str) -> Option<usize> {
        let under = self
            .places
            .iter()
            .filter(|((at, n), _)| !module.is_empty() && n == name && at.starts_with(module));
        let found: Vec<(usize, usize)> = under.map(|((at, _), &id)| (at.len(), id)).collect();
        let nearest = found.iter().map(|(depth, _)| *depth).min()?;
        match found
            .iter()
            .filter(|(depth, _)| *depth == nearest)
            .collect::<Vec<_>>()[..]
        {
            [(_, id)] => Some(*id),
            _ => None,
        }
    }
}
