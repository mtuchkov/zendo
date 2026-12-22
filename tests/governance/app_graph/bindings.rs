//! The names that a pattern binds (issue #254, first shape): a pattern of a known variant or
//! struct gives each name that it binds the type of its field, a pattern of a struct reads each
//! field that it binds, as `x.field` does, a pattern of a variant reads nothing of its enum, and a
//! tuple pattern takes the types of the tuple of its value.
//! The value of an expression is known for a name, a field chain and the value of a call whose type
//! the graph knows (`Reads::chain`, `returns.rs`), for a tuple of them, and for a `match` whose
//! arms agree on it.
//!
//! A closure parameter and the pattern of a `for` loop bind a value that the graph does not know:
//! only a pattern of a known variant or struct, or a type annotation, types their names. The graph
//! does not see: a variant that a `use Enum::*` brings without its enum, a name that a parameter of
//! a function binds by a pattern, a name of a pattern that is no bare name under a type annotation
//! other than `_` (it binds no type), the value of a call whose type the graph cannot know
//! (`returns.rs`) or of an `if`, and a block that does more than give a value. A name that a `let`
//! binds again to such a value hides the outer name, a parameter too, and the reads through it
//! give no edge (`let out = if done { a } else { out };`). A `let`, an arm, an `if let` or a
//! `while let` whose pattern is a bare name gives the name what the graph knows of another name
//! that it binds, through `&`, `&mut`, `*` or parentheses, and the struct of a struct expression,
//! as a parameter of that type does. Under a type annotation, the name holds the annotated type, or
//! keeps what the graph knows of a value of that type or under an inferred type (`&_`); an
//! annotation that names no type of the code hides the name (`scopes.rs`). The value of `*d` is
//! the value of `d`.

use std::collections::BTreeMap;

use super::nodes::{Index, Kind};
use super::shapes::{Fields, Shapes};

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
pub(super) fn positions<'p>(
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

/// True for an inferred type, also behind references: `_`, `&_`, `&mut _`.
pub fn inferred(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Infer(_) => true,
        syn::Type::Reference(r) => inferred(&r.elem),
        syn::Type::Paren(p) => inferred(&p.elem),
        _ => false,
    }
}

/// True for a macro that gives no value.
fn diverges(mac: &syn::Macro) -> bool {
    let name = mac.path.segments.last().map(|s| s.ident.to_string());
    let never = ["panic", "unreachable", "todo", "unimplemented"];
    name.is_some_and(|n| never.contains(&n.as_str()))
}

/// Whether the statement `stmt` leaves its block, so that the block gives no value: a `return`, a
/// `break`, a `continue`, or a macro that never returns, as rustfmt writes `=> { return n; }`.
fn leaves(stmt: &syn::Stmt) -> bool {
    match stmt {
        syn::Stmt::Expr(syn::Expr::Return(_) | syn::Expr::Break(_) | syn::Expr::Continue(_), _) => {
            true
        }
        syn::Stmt::Expr(syn::Expr::Macro(m), _) => diverges(&m.mac),
        syn::Stmt::Macro(m) => diverges(&m.mac),
        _ => false,
    }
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
            // A pattern that is no bare name gets no type from its annotation (#254).
            syn::Pat::Type(t) if inferred(&t.ty) => self.bind(&t.pat, value, out),
            syn::Pat::Type(t) => self.bind(&t.pat, &Value::Unknown, out),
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
        Some((owner, self.shapes.fields(node, variant)?))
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
                stmts if stmts.iter().any(leaves) => Value::Never,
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
