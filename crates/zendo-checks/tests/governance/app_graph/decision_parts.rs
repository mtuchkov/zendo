//! The parts of a function that the key `graph_decisions_outside_owner` reads (`decisions.rs`,
//! ADR 0048): what its signature gives, whether its whole result is that, the types that its body
//! builds, and whether it changes its `self`.

use std::collections::BTreeSet;

use syn::visit::{self, Visit};

use super::edges::Paths;
use super::macros;
use super::nodes::Index;

/// A function of the code with what it reads: its place, its module, its node (its type, or the
/// free code of its module), its name, the nodes that its result and its `&mut` parameters name,
/// the nodes of its result when the result is one type (through `Vec`, `Option`, `VecDeque`,
/// `Box`, `Rc`, `Arc` and references), whether it gives nothing, the nodes that its body builds,
/// whether it takes `&mut self`, and each node and member that it reads.
pub struct Function {
    pub at: String,
    pub module: Vec<String>,
    pub from: usize,
    pub name: String,
    pub gives: BTreeSet<usize>,
    pub whole: BTreeSet<usize>,
    pub unit: bool,
    pub builds: BTreeSet<usize>,
    pub mutates: bool,
    pub reads: BTreeSet<(usize, String)>,
}

/// Where a function is: its place, its module, its node and the node of `Self`.
pub struct Site<'a> {
    pub at: String,
    pub module: &'a [String],
    pub from: usize,
    pub this: Option<usize>,
}

impl Function {
    /// The function `sig` with the body `block` at `site`, which reads `reads`.
    pub fn of(
        index: &Index,
        site: Site,
        (sig, block): (&syn::Signature, &syn::Block),
        reads: BTreeSet<(usize, String)>,
    ) -> Self {
        let resolve = |paths: Vec<Vec<String>>| -> BTreeSet<usize> {
            let all = paths.iter();
            let nodes = all.flat_map(|path| index.resolve_all(site.module, path, site.this));
            nodes.collect()
        };
        let whole = match &sig.output {
            syn::ReturnType::Type(_, ty) => one(ty).map(|path| vec![path]).unwrap_or_default(),
            syn::ReturnType::Default => Vec::new(),
        };
        let mut built = Built::default();
        built.visit_block(block);
        let mutates = sig
            .receiver()
            .is_some_and(|r| r.reference.is_some() && r.mutability.is_some());
        Function {
            at: site.at.clone(),
            module: site.module.to_vec(),
            from: site.from,
            name: sig.ident.to_string(),
            gives: gives(index, site.module, site.this, sig),
            whole: resolve(whole),
            unit: matches!(sig.output, syn::ReturnType::Default),
            builds: resolve(built.0),
            mutates,
            reads,
        }
    }
}

/// The path of a result that is one type, through the containers of one value and references;
/// none for a tuple, a slice or another form.
fn one(ty: &syn::Type) -> Option<Vec<String>> {
    match ty {
        syn::Type::Reference(r) => one(&r.elem),
        syn::Type::Paren(p) => one(&p.elem),
        syn::Type::Path(p) => {
            let last = p.path.segments.last()?;
            let holder = ["Vec", "Option", "VecDeque", "Box", "Rc", "Arc"];
            match &last.arguments {
                syn::PathArguments::AngleBracketed(args)
                    if holder.contains(&last.ident.to_string().as_str()) =>
                {
                    match args.args.first() {
                        Some(syn::GenericArgument::Type(t)) if args.args.len() == 1 => one(t),
                        _ => None,
                    }
                }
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

/// The nodes that the result and the `&mut` parameters of the function `sig` of `module` name;
/// `this` is the node of `Self`.
fn gives(
    index: &Index,
    module: &[String],
    this: Option<usize>,
    sig: &syn::Signature,
) -> BTreeSet<usize> {
    let mut paths = Paths::default();
    if let syn::ReturnType::Type(_, ty) = &sig.output {
        paths.visit_type(ty);
    }
    let changed = sig.inputs.iter().filter_map(|input| match input {
        syn::FnArg::Typed(typed) => match &*typed.ty {
            syn::Type::Reference(r) if r.mutability.is_some() => Some(&*r.elem),
            _ => None,
        },
        syn::FnArg::Receiver(_) => None,
    });
    changed.for_each(|ty| paths.visit_type(ty));
    let nodes = paths
        .0
        .iter()
        .flat_map(|(path, _)| index.resolve_all(module, path, this));
    nodes.collect()
}

/// The paths that the expressions of a body build or call: a path (`Msg::Go`, `Msg::Set(x)`) and
/// the path of a struct literal, also in a common macro of std; a pattern and a type build
/// nothing.
#[derive(Default)]
struct Built(Vec<Vec<String>>);

impl Built {
    fn take(&mut self, path: &syn::Path) {
        self.0
            .push(path.segments.iter().map(|s| s.ident.to_string()).collect());
    }
}

impl<'ast> Visit<'ast> for Built {
    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        self.take(&e.path);
    }

    fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
        self.take(&e.path);
        visit::visit_expr_struct(self, e);
    }

    fn visit_pat(&mut self, _: &'ast syn::Pat) {}

    fn visit_type(&mut self, _: &'ast syn::Type) {}

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        macros::visit(self, mac);
    }
}
