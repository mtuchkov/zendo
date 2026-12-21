//! The names that a pattern binds (issue #254, first shape): a pattern of a known variant or
//! struct gives each name that it binds the type of its field, a struct pattern reads each field
//! that it binds, as `x.field` does, and a tuple pattern takes the types of the tuple of its value.
//! The value of an expression is known for a name, a field chain and the value of a query of the
//! root (`Reads::chain`), for a tuple of them, and for a `match` whose arms agree on it.
//!
//! The graph does not see: a variant that a `use Enum::*` brings without its enum, a name that a
//! closure, a `for` loop or a parameter binds by a pattern, the type that a `let x: T` annotates,
//! the value of a method call or of an `if`, and a block that does more than give a value.

use std::collections::BTreeMap;

use super::nodes::{Index, Kind, Source, inner_path, walk};

/// The fields of a struct or of a variant, in their order: the name, or the number of a tuple
/// field, with the node of its type.
type Fields = Vec<(String, Option<usize>)>;

/// The fields of each struct, under its node and an empty name, and of each variant of an enum,
/// under its node and the name of the variant.
#[derive(Default)]
pub struct Shapes(BTreeMap<(usize, String), Fields>);

impl Shapes {
    pub fn of(index: &Index, sources: &[Source]) -> Self {
        let mut shapes = Self::default();
        for source in sources {
            walk(&source.tree.items, &source.module, &mut |item, module| {
                let place = |ident: &syn::Ident| index.place(module, &ident.to_string());
                let typed = |node: Option<usize>, name: String, fields: &syn::Fields| {
                    node.map(|n| ((n, name), fields_of(index, module, fields)))
                };
                let found: Vec<_> = match item {
                    syn::Item::Struct(s) => typed(place(&s.ident), String::new(), &s.fields)
                        .into_iter()
                        .collect(),
                    syn::Item::Enum(e) => e
                        .variants
                        .iter()
                        .filter_map(|v| typed(place(&e.ident), v.ident.to_string(), &v.fields))
                        .collect(),
                    _ => Vec::new(),
                };
                shapes.0.extend(found);
            });
        }
        shapes
    }
}

fn fields_of(index: &Index, module: &[String], fields: &syn::Fields) -> Fields {
    let field = |(n, f): (usize, &syn::Field)| {
        let name = f.ident.as_ref().map(ToString::to_string);
        let node = inner_path(&f.ty).and_then(|path| index.resolve(module, &path, None));
        (name.unwrap_or_else(|| n.to_string()), node)
    };
    fields.iter().enumerate().map(field).collect()
}

/// What the graph knows of the value of an expression.
#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Unknown,
    /// An expression that gives no value: `return`, `break`, `continue`, `panic!`.
    Never,
    Node(usize),
    Tuple(Vec<Value>),
}

impl Value {
    fn of(node: Option<usize>) -> Self {
        node.map_or(Self::Unknown, Self::Node)
    }

    fn node(&self) -> Option<usize> {
        match self {
            Self::Node(n) => Some(*n),
            _ => None,
        }
    }

    /// The value that two arms give: the one that both agree on, or the one of the arm that gives
    /// a value.
    fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Never, v) | (v, Self::Never) => v,
            (Self::Tuple(a), Self::Tuple(b)) if a.len() == b.len() => {
                Self::Tuple(a.into_iter().zip(b).map(|(a, b)| a.join(b)).collect())
            }
            (a, b) if a == b => a,
            _ => Self::Unknown,
        }
    }

    /// The length of a tuple, and its part `n`.
    fn len(&self) -> Option<usize> {
        match self {
            Self::Tuple(parts) => Some(parts.len()),
            _ => None,
        }
    }

    fn part(&self, n: Option<usize>) -> Self {
        match (self, n) {
            (Self::Tuple(parts), Some(n)) => parts.get(n).cloned().unwrap_or(Self::Unknown),
            _ => Self::Unknown,
        }
    }
}

/// A name with the node of its type, none when the graph does not know it.
pub type Name = (String, Option<usize>);

/// What a pattern binds: its names, and the reads of the fields of a struct that it takes, each
/// with its field and its line.
#[derive(Default)]
pub struct Bound {
    pub names: Vec<Name>,
    pub reads: Vec<(usize, String, usize)>,
}

/// The node of the type of a name, a field chain or a query of the root, given the names that
/// the arms around the expression bind.
pub type Chain<'c> = dyn Fn(&syn::Expr, &[Name]) -> Option<usize> + 'c;

/// The patterns of the code of a module, with the node of `Self`.
pub struct Patterns<'f> {
    pub index: &'f Index,
    pub module: &'f [String],
    pub this: Option<usize>,
    pub shapes: &'f Shapes,
}

/// The number of the field that each element of a tuple pattern takes from a tuple of `len`
/// fields: none for `..`, and for an element after it when `len` is unknown.
fn positions<'p>(
    elems: impl ExactSizeIterator<Item = &'p syn::Pat> + Clone,
    len: Option<usize>,
) -> Vec<Option<usize>> {
    let total = elems.len();
    let rest = elems.clone().position(|p| matches!(p, syn::Pat::Rest(_)));
    let at = |i: usize| match rest {
        Some(r) if i == r => None,
        Some(r) if i > r => len.and_then(|l| (l + i).checked_sub(total)),
        _ => Some(i),
    };
    (0..total).map(at).collect()
}

/// The read of the field `name` of the struct `owner` that a pattern takes, unless it matches the
/// field with `_` or `..`.
fn read(owner: Option<usize>, name: Option<&String>, pat: &syn::Pat) -> Option<(usize, String)> {
    let taken = !matches!(pat, syn::Pat::Wild(_) | syn::Pat::Rest(_));
    owner.filter(|_| taken).zip(name.cloned())
}

/// True for a macro that gives no value.
fn diverges(mac: &syn::Macro) -> bool {
    let name = mac.path.segments.last().map(|s| s.ident.to_string());
    let never = ["panic", "unreachable", "todo", "unimplemented"];
    name.is_some_and(|n| never.contains(&n.as_str()))
}

impl Patterns<'_> {
    /// What `pat` binds from a value `value`.
    pub fn bind(&self, pat: &syn::Pat, value: &Value, out: &mut Bound) {
        match pat {
            syn::Pat::Ident(p) => {
                out.names.push((p.ident.to_string(), value.node()));
                p.subpat
                    .iter()
                    .for_each(|(_, sub)| self.bind(sub, value, out));
            }
            syn::Pat::Reference(r) => self.bind(&r.pat, value, out),
            syn::Pat::Paren(p) => self.bind(&p.pat, value, out),
            syn::Pat::Type(t) => self.bind(&t.pat, value, out),
            syn::Pat::Tuple(t) => {
                let at = positions(t.elems.iter(), value.len());
                for (elem, n) in t.elems.iter().zip(at) {
                    self.bind(elem, &value.part(n), out);
                }
            }
            syn::Pat::TupleStruct(t) => self.tuple_struct(t, out),
            syn::Pat::Struct(s) => self.structure(s, out),
            syn::Pat::Or(o) => self.either(o, value, out),
            syn::Pat::Slice(s) => s
                .elems
                .iter()
                .for_each(|p| self.bind(p, &Value::Unknown, out)),
            _ => {}
        }
    }

    /// The fields of the struct or of the variant that a pattern path names, with the struct
    /// whose fields the pattern reads; none for a variant.
    fn shape(&self, path: &syn::Path) -> Option<(Option<usize>, &Fields)> {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let node = self.index.resolve(self.module, &names, self.this)?;
        let (owner, variant) = match self.index.nodes[node].kind {
            Kind::Struct => (Some(node), String::new()),
            Kind::Enum => (None, names.last()?.clone()),
            _ => return None,
        };
        Some((owner, self.shapes.0.get(&(node, variant))?))
    }

    fn tuple_struct(&self, t: &syn::PatTupleStruct, out: &mut Bound) {
        let (owner, fields) = self.shape(&t.path).unzip();
        let len = fields.map(Vec::len);
        let fields = fields.map_or(&[][..], Vec::as_slice);
        let line = t
            .path
            .segments
            .last()
            .map_or(0, |s| s.ident.span().start().line);
        for (elem, n) in t.elems.iter().zip(positions(t.elems.iter(), len)) {
            let field = n.and_then(|n| fields.get(n));
            let read = read(owner.flatten(), field.map(|(name, _)| name), elem);
            out.reads
                .extend(read.map(|(node, name)| (node, name, line)));
            self.bind(elem, &Value::of(field.and_then(|(_, node)| *node)), out);
        }
    }

    fn structure(&self, s: &syn::PatStruct, out: &mut Bound) {
        let (owner, fields) = self.shape(&s.path).unzip();
        let fields = fields.map_or(&[][..], Vec::as_slice);
        for field in &s.fields {
            let (name, line) = match &field.member {
                syn::Member::Named(name) => (name.to_string(), name.span().start().line),
                syn::Member::Unnamed(i) => (i.index.to_string(), i.span.start().line),
            };
            let node = fields
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, t)| *t);
            let read = read(owner.flatten(), Some(&name), &field.pat);
            out.reads
                .extend(read.map(|(node, name)| (node, name, line)));
            self.bind(&field.pat, &Value::of(node), out);
        }
    }

    /// The names of the cases of an or-pattern: a name has a type when every case agrees on it.
    fn either(&self, o: &syn::PatOr, value: &Value, out: &mut Bound) {
        let mut names: BTreeMap<String, Option<usize>> = BTreeMap::new();
        for case in &o.cases {
            let mut bound = Bound::default();
            self.bind(case, value, &mut bound);
            out.reads.extend(bound.reads);
            for (name, node) in bound.names {
                let agreed = names
                    .get(&name)
                    .map_or(node, |&had| had.filter(|_| had == node));
                names.insert(name, agreed);
            }
        }
        out.names.extend(names);
    }

    /// The value of `expr`, where `scope` holds the names that the arms around it bind.
    pub fn value(&self, expr: &syn::Expr, scope: &[Name], chain: &Chain) -> Value {
        match expr {
            syn::Expr::Tuple(t) => Value::Tuple(
                t.elems
                    .iter()
                    .map(|e| self.value(e, scope, chain))
                    .collect(),
            ),
            syn::Expr::Return(_) | syn::Expr::Break(_) | syn::Expr::Continue(_) => Value::Never,
            syn::Expr::Macro(m) if diverges(&m.mac) => Value::Never,
            syn::Expr::Paren(p) => self.value(&p.expr, scope, chain),
            syn::Expr::Reference(r) => self.value(&r.expr, scope, chain),
            syn::Expr::Group(g) => self.value(&g.expr, scope, chain),
            syn::Expr::Block(b) => match b.block.stmts.as_slice() {
                [syn::Stmt::Expr(e, None)] => self.value(e, scope, chain),
                _ => Value::Unknown,
            },
            syn::Expr::Match(m) => self.arms(m, scope, chain),
            other => Value::of(chain(other, scope)),
        }
    }

    /// The value of a `match`: what its arms agree on, each with the names that its pattern
    /// binds.
    fn arms(&self, m: &syn::ExprMatch, scope: &[Name], chain: &Chain) -> Value {
        let matched = self.value(&m.expr, scope, chain);
        let arm = |arm: &syn::Arm| {
            let mut bound = Bound::default();
            self.bind(&arm.pat, &matched, &mut bound);
            let inner: Vec<Name> = scope.iter().cloned().chain(bound.names).collect();
            self.value(&arm.body, &inner, chain)
        };
        m.arms.iter().map(arm).fold(Value::Never, Value::join)
    }
}
