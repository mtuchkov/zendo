//! The edges of the app graph (issue #223): `has` (a field type), `uses` (a type that a function
//! names in its signature or its body), `reads` (a field chain through `self`, a parameter, a
//! bound name or the value of a call, resolved through the declared field types and return types
//! only, `reads.rs` and `returns.rs`) and `implements`.

use std::collections::{BTreeMap, BTreeSet};

use syn::visit::Visit;

use super::decision_parts::{Function, Site};
use super::lcom::Method;
use super::macros;
use super::nodes::{Index, Kind, Source, inner_path, self_path, walk};
use super::origins::{Method as Origin, Read, Values};
use super::reads::Reads;
use super::returns::Returns;
use super::shapes::Shapes;
use crate::core_update::of_tests;
use syn::visit;

/// What an edge says.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum EdgeKind {
    Has,
    Uses,
    Reads,
    Implements,
}

impl EdgeKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Has => "has",
            Self::Uses => "uses",
            Self::Reads => "reads",
            Self::Implements => "implements",
        }
    }
}

/// An edge from the node `from` to the node `to`; `via` is the field or the method that a read
/// reaches, and is empty for the other kinds.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub kind: EdgeKind,
    pub via: String,
}

/// The edges, where each was first seen (file and line), and the methods of each struct.
#[derive(Default)]
pub struct Found {
    pub edges: BTreeMap<Edge, (String, usize)>,
    /// The method whose value each read reads, none for a read on another value (`origins.rs`).
    pub origins: BTreeMap<Edge, BTreeSet<Option<Origin>>>,
    pub methods: BTreeMap<usize, Vec<Method>>,
    /// Each function with a body, with what it reads (`decisions.rs`, ADR 0048).
    pub functions: Vec<Function>,
}

/// A function of a node or of the free code of a module, with its module and its `Self`.
struct Body<'a> {
    file: &'a str,
    module: Vec<String>,
    from: usize,
    this: Option<usize>,
    sig: &'a syn::Signature,
    block: Option<&'a syn::Block>,
}

/// Each path that a part of the code names, with its line; a common macro of std gives the paths
/// of its expressions (`macros.rs`), another macro the paths of its tokens (`a :: b`, and a name
/// with a capital letter alone).
#[derive(Default)]
pub struct Paths(pub Vec<(Vec<String>, usize)>);

impl<'ast> Visit<'ast> for Paths {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let line = path
            .segments
            .first()
            .map_or(0, |s| s.ident.span().start().line);
        self.0.push((
            path.segments.iter().map(|s| s.ident.to_string()).collect(),
            line,
        ));
        visit::visit_path(self, path);
    }

    // A common macro of std gives the paths of its expressions (`macros.rs`), another macro the
    // paths of its tokens.
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if !macros::visit(self, mac) {
            let line = mac
                .path
                .segments
                .first()
                .map_or(0, |s| s.ident.span().start().line);
            let paths = macro_paths(mac.tokens.clone());
            self.0.extend(paths.into_iter().map(|path| (path, line)));
        }
        visit::visit_macro(self, mac);
    }

    /// A visibility (`pub(in crate::a::b)`) names a module, which no node is (issue #254).
    fn visit_visibility(&mut self, _: &'ast syn::Visibility) {}
}

/// A token of a macro for its paths: a name, a `:`, or anything else.
enum Token {
    Name(String),
    Colon,
    Other,
}

/// The tokens of a stream, each group as a separation; a literal, the text of a string too, is no
/// name.
fn tokens(stream: proc_macro2::TokenStream) -> Vec<Vec<Token>> {
    let mut runs = vec![Vec::new()];
    for tree in stream {
        match tree {
            proc_macro2::TokenTree::Ident(ident) => runs[0].push(Token::Name(ident.to_string())),
            proc_macro2::TokenTree::Punct(p) if p.as_char() == ':' => runs[0].push(Token::Colon),
            proc_macro2::TokenTree::Group(group) => {
                runs[0].push(Token::Other);
                runs.extend(tokens(group.stream()));
            }
            _ => runs[0].push(Token::Other),
        }
    }
    runs
}

/// The paths of the tokens of a macro: `a :: b :: c`, and a name with a capital letter alone.
fn macro_paths(stream: proc_macro2::TokenStream) -> Vec<Vec<String>> {
    let run = |run: Vec<Token>| {
        // The paths so far, and the number of `:` since the last name.
        let start: (Vec<Vec<String>>, usize) = (Vec::new(), 0);
        let (paths, _) = run
            .into_iter()
            .fold(start, |(mut paths, colons), token| match token {
                Token::Name(name) if colons == 2 && !paths.is_empty() => {
                    paths.last_mut().unwrap().push(name);
                    (paths, 0)
                }
                Token::Name(name) => {
                    paths.push(vec![name]);
                    (paths, 0)
                }
                Token::Colon => (paths, colons + 1),
                Token::Other => (paths, 3),
            });
        paths
    };
    let kept = |path: &Vec<String>| path.len() > 1 || path[0].starts_with(char::is_uppercase);
    tokens(stream)
        .into_iter()
        .flat_map(run)
        .filter(kept)
        .collect()
}

/// The graph builder: the index, the fields of each struct with the node of their type, and what
/// it found.
struct Builder<'i> {
    index: &'i Index,
    models: &'i BTreeSet<usize>,
    fields: BTreeMap<usize, BTreeMap<String, usize>>,
    shapes: Shapes,
    returns: Returns,
    found: Found,
}

impl Builder<'_> {
    fn add(&mut self, file: &str, line: usize, edge: Edge) {
        if edge.from != edge.to {
            self.found
                .edges
                .entry(edge)
                .or_insert_with(|| (file.to_string(), line));
        }
    }

    /// An edge of `kind` from `from` to each node that the paths name.
    fn named(
        &mut self,
        file: &str,
        module: &[String],
        from: usize,
        this: Option<usize>,
        kind: EdgeKind,
        paths: Paths,
    ) {
        for (path, line) in paths.0 {
            for to in self.index.resolve_all(module, &path, this) {
                // A constant in a field type (`[u8; N]`) is a use: a type has no free code.
                let free = self.index.nodes[to].kind == Kind::Free;
                let kind = if free { EdgeKind::Uses } else { kind };
                let via = String::new();
                self.add(
                    file,
                    line,
                    Edge {
                        from,
                        to,
                        kind,
                        via,
                    },
                );
            }
        }
    }

    /// The fields of a struct or of the variants of an enum: an edge `has` to each type that they
    /// name. `Shapes` gives the type of each field for the reads.
    fn fields(
        &mut self,
        file: &str,
        module: &[String],
        from: usize,
        fields: &mut dyn Iterator<Item = &syn::Field>,
    ) {
        for field in fields {
            let mut paths = Paths::default();
            paths.visit_type(&field.ty);
            self.named(file, module, from, None, EdgeKind::Has, paths);
        }
    }

    /// The paths of a constant or a static of the free code.
    fn free_item(&mut self, file: &str, module: &[String], ty: &syn::Type, expr: &syn::Expr) {
        let Some(from) = self.index.free(module) else {
            return;
        };
        let mut paths = Paths::default();
        paths.visit_type(ty);
        paths.visit_expr(expr);
        self.named(file, module, from, None, EdgeKind::Uses, paths);
    }

    /// The edges of one item, but the reads; gives its functions.
    fn item<'a>(&mut self, file: &'a str, item: &'a syn::Item, module: &[String]) -> Vec<Body<'a>> {
        let place = |ident: &syn::Ident| self.index.place(module, &ident.to_string());
        let body = |from, this, sig, block| Body {
            file,
            module: module.to_vec(),
            from,
            this,
            sig,
            block,
        };
        match item {
            syn::Item::Struct(s) => place(&s.ident)
                .into_iter()
                .for_each(|from| self.fields(file, module, from, &mut s.fields.iter())),
            syn::Item::Enum(e) => place(&e.ident).into_iter().for_each(|from| {
                self.fields(
                    file,
                    module,
                    from,
                    &mut e.variants.iter().flat_map(|v| v.fields.iter()),
                )
            }),
            syn::Item::Fn(f) => {
                return self
                    .index
                    .free(module)
                    .map(|from| body(from, None, &f.sig, Some(&*f.block)))
                    .into_iter()
                    .collect();
            }
            syn::Item::Const(c) => self.free_item(file, module, &c.ty, &c.expr),
            syn::Item::Static(s) => self.free_item(file, module, &s.ty, &s.expr),
            syn::Item::Trait(t) => {
                let Some(from) = place(&t.ident) else {
                    return Vec::new();
                };
                let fns = t.items.iter().filter_map(|i| {
                    if let syn::TraitItem::Fn(f) = i {
                        Some(f)
                    } else {
                        None
                    }
                });
                return fns
                    .map(|f| body(from, Some(from), &f.sig, f.default.as_ref()))
                    .collect();
            }
            syn::Item::Impl(i) => return self.implementation(file, module, i),
            _ => {}
        }
        Vec::new()
    }

    /// An `impl` block belongs to its type: `implements` for a trait of the code, `uses` for its
    /// constants, and its methods.
    fn implementation<'a>(
        &mut self,
        file: &'a str,
        module: &[String],
        block: &'a syn::ItemImpl,
    ) -> Vec<Body<'a>> {
        let Some(from) =
            self_path(&block.self_ty).and_then(|path| self.index.resolve(module, &path, None))
        else {
            return Vec::new();
        };
        if let Some((_, trait_path, _)) = &block.trait_ {
            let path: Vec<String> = trait_path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            let line = trait_path
                .segments
                .first()
                .map_or(0, |s| s.ident.span().start().line);
            if let Some(to) = self.index.resolve(module, &path, Some(from)) {
                self.add(
                    file,
                    line,
                    Edge {
                        from,
                        to,
                        kind: EdgeKind::Implements,
                        via: String::new(),
                    },
                );
            }
        }
        let mut bodies = Vec::new();
        for item in &block.items {
            match item {
                // A method under `#[cfg(test)]` is a part of the unit tests (issue #304).
                syn::ImplItem::Fn(f) if !of_tests(&f.attrs) => bodies.push(Body {
                    file,
                    module: module.to_vec(),
                    from,
                    this: Some(from),
                    sig: &f.sig,
                    block: Some(&f.block),
                }),
                syn::ImplItem::Const(c) => {
                    let mut paths = Paths::default();
                    paths.visit_impl_item_const(c);
                    self.named(file, module, from, Some(from), EdgeKind::Uses, paths);
                }
                _ => {}
            }
        }
        bodies
    }

    /// True if `node` is a model of a component of the core other than the one of `module`.
    fn foreign(&self, module: &[String], node: usize) -> bool {
        foreign(self.index, self.models, module, node)
    }

    /// The parameters of a function that are a name, each with the node of its type.
    fn params(&self, body: &Body) -> BTreeMap<String, usize> {
        params_of(self.index, &body.module, body.this, body.sig)
    }

    /// The edges `reads` of the function `body`, with the method whose value each reads; and the
    /// function with what it gives and what it reads, when it has a block (`decisions.rs`,
    /// ADR 0048).
    fn reads(&mut self, body: &Body, found: Vec<Read>) {
        if let Some(block) = body.block {
            let line = body.sig.ident.span().start().line;
            let site = Site {
                at: format!("{}:{line}", body.file),
                module: &body.module,
                from: body.from,
                this: body.this,
            };
            let reads = found.iter().map(|r| (r.0, r.1.clone())).collect();
            let function = Function::of(self.index, site, (body.sig, block), reads);
            self.found.functions.push(function);
        }
        for (to, via, line, origin) in found {
            let edge = Edge {
                from: body.from,
                to,
                kind: EdgeKind::Reads,
                via,
            };
            let origins = self.found.origins.entry(edge.clone()).or_default();
            origins.insert(origin);
            self.add(body.file, line, edge);
        }
    }

    /// The edges `uses` and `reads` of a function, and its use of the fields of `self` when it is
    /// a method of a struct.
    fn body(&mut self, body: &Body) {
        let mut paths = Paths::default();
        paths.visit_signature(body.sig);
        body.block
            .into_iter()
            .for_each(|block| paths.visit_block(block));
        // A local name (a parameter, a `let`, a closure parameter) names no free item.
        let mut locals = Locals::default();
        locals.visit_signature(body.sig);
        body.block
            .into_iter()
            .for_each(|block| locals.visit_block(block));
        paths
            .0
            .retain(|(path, _)| !matches!(&path[..], [name] if locals.0.contains(name)));
        self.named(
            body.file,
            &body.module,
            body.from,
            body.this,
            EdgeKind::Uses,
            paths,
        );
        let mut named = Locals::default();
        named.visit_signature(body.sig);
        let params = self.params(body);
        let foreign = params
            .iter()
            .filter(|(_, n)| self.foreign(&body.module, **n));
        let mut reads = Reads {
            index: self.index,
            module: &body.module,
            returns: &self.returns,
            fields: &self.fields,
            shapes: &self.shapes,
            models: self.models,
            foreign: foreign.map(|(name, _)| name.clone()).collect(),
            params,
            bound: BTreeMap::new(),
            this: body.this,
            values: Values::of(named.0),
            found: Vec::new(),
        };
        let mut method = Method {
            name: body.sig.ident.to_string(),
            ..Method::default()
        };
        if let Some(block) = body.block {
            reads.visit_block(block);
            method.visit_block(block);
        }
        self.reads(body, reads.found);
        let of_a_struct =
            self.index.nodes[body.from].kind == Kind::Struct && body.this == Some(body.from);
        if of_a_struct && body.sig.receiver().is_some() {
            self.found
                .methods
                .entry(body.from)
                .or_default()
                .push(method);
        }
    }
}

/// The parameters of the function `sig` of `module` that are a name, each with the node of its
/// type; `this` is the node of `Self`.
pub fn params_of(
    index: &Index,
    module: &[String],
    this: Option<usize>,
    sig: &syn::Signature,
) -> BTreeMap<String, usize> {
    let params = sig.inputs.iter().filter_map(|input| match input {
        syn::FnArg::Typed(typed) => match &*typed.pat {
            syn::Pat::Ident(name) => Some((
                name.ident.to_string(),
                index.resolve(module, &inner_path(&typed.ty)?, this)?,
            )),
            _ => None,
        },
        syn::FnArg::Receiver(_) => None,
    });
    params.collect()
}

/// The names that the patterns of a function bind, also in a common macro of std.
#[derive(Default)]
pub struct Locals(pub BTreeSet<String>);

impl<'ast> Visit<'ast> for Locals {
    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        self.0.insert(pat.ident.to_string());
        visit::visit_pat_ident(self, pat);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macros::visit(self, mac);
        visit::visit_macro(self, mac);
    }
}

/// True if `node` is one of the `models` of a component of the core other than the one of
/// `module`.
pub fn foreign(index: &Index, models: &BTreeSet<usize>, module: &[String], node: usize) -> bool {
    let (here, there) = (of(module), of(&index.nodes[node].module));
    models.contains(&node) && here.is_some() && there.is_some() && here != there
}

/// The component of the core of `module`, without `shared`.
fn of(module: &[String]) -> Option<&str> {
    super::component(module).filter(|c| *c != "shared")
}

/// The edges of `sources` and the methods of their structs; `models` are the models of the
/// components (COMP-1).
pub fn edges(index: &Index, models: &BTreeSet<usize>, sources: &[Source]) -> Found {
    let shapes = Shapes::of(index, sources);
    let mut builder = Builder {
        index,
        models,
        fields: shapes.of_structs(),
        shapes,
        returns: Returns::of(index, sources),
        found: Found::default(),
    };
    let mut bodies = Vec::new();
    for source in sources {
        walk(&source.tree.items, &source.module, &mut |item, module| {
            bodies.extend(builder.item(&source.file, item, module));
        });
    }
    bodies.iter().for_each(|body| builder.body(body));
    builder.found
}
