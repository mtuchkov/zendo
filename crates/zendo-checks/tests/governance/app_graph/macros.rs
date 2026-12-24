//! The common macros of the standard library in the app graph (issue #251). `syn` does not expand
//! a macro, so the graph parses the tokens of these macros as the expressions that they take, and
//! its visitors count the reads, the calls and the names inside them as outside:
//!
//! - `vec!` as an array (`[a, b]`) or a repeat (`[a; n]`), and `dbg!` as its expressions;
//! - `format!`, `format_args!`, `print!`, `println!`, `eprint!`, `eprintln!`, `panic!`,
//!   `unreachable!`, `todo!` and `unimplemented!` as their arguments, without the format string
//!   and the names of the named arguments (`name = expr`); a name of the format string that no
//!   named argument gives (`{name}`, `{:>width$}`) is a path, as the same name outside;
//! - `write!` and `writeln!` as their destination and the arguments of their format;
//! - `assert!` and `debug_assert!` as their condition and the arguments of their format;
//!   `assert_eq!`, `assert_ne!`, `debug_assert_eq!` and `debug_assert_ne!` as their two values and
//!   the arguments of their format;
//! - `matches!` as `match value { pattern if guard => () }`, so that its pattern binds the names of
//!   its guard as an arm does.
//!
//! A macro of the program (`macro_rules!`), a macro of another crate, and tokens that do not parse
//! as the macro takes them stay out of scope: the graph sees only the paths of their tokens
//! (`edges.rs`). The value of a macro stays unknown to the bindings (`bindings.rs`).

use std::iter;

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::Visit;

/// How a macro takes its tokens.
enum Form {
    /// `vec!`: the tokens of an array.
    Array,
    /// `dbg!`: expressions.
    List,
    /// The format family: `lead` expressions, then a format string and its arguments.
    Format { lead: usize },
    /// `matches!`: a value, a pattern and a guard.
    Matches,
}

/// The form of the macro that `path` names: a name alone, or a name of `std`, `core` or `alloc`.
fn form(path: &syn::Path) -> Option<Form> {
    let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    let name = match &names[..] {
        [name] => name,
        [root, name] if ["std", "core", "alloc"].contains(&root.as_str()) => name,
        _ => return None,
    };
    Some(match name.as_str() {
        "vec" => Form::Array,
        "dbg" => Form::List,
        "format" | "format_args" | "print" | "println" | "eprint" | "eprintln" | "panic"
        | "unreachable" | "todo" | "unimplemented" => Form::Format { lead: 0 },
        "write" | "writeln" | "assert" | "debug_assert" => Form::Format { lead: 1 },
        "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
            Form::Format { lead: 2 }
        }
        "matches" => Form::Matches,
        _ => return None,
    })
}

/// The expression that the tokens of `mac` stand for, if `mac` is a common macro of std and its
/// tokens parse as the macro takes them.
pub fn expand(mac: &syn::Macro) -> Option<syn::Expr> {
    let tokens = mac.tokens.clone();
    match form(&mac.path)? {
        Form::Array => {
            let array = TokenTree::Group(Group::new(Delimiter::Bracket, tokens));
            syn::parse2(array.into()).ok()
        }
        Form::List => list(tokens).map(tuple),
        Form::Format { lead } => list(tokens).map(|args| tuple(format(args, lead))),
        Form::Matches => matches.parse2(tokens).ok(),
    }
}

/// Gives `visitor` the expression of `mac` (`expand`); false if `mac` has none.
pub fn visit<V>(visitor: &mut V, mac: &syn::Macro) -> bool
where
    V: for<'a> Visit<'a>,
{
    let expr = expand(mac);
    if let Some(expr) = &expr {
        visitor.visit_expr(expr);
    }
    expr.is_some()
}

/// The expressions of `tokens`, separated by commas.
fn list(tokens: TokenStream) -> Option<Vec<syn::Expr>> {
    let parsed = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated.parse2(tokens);
    parsed.ok().map(|exprs| exprs.into_iter().collect())
}

/// A tuple of `exprs`, which a visitor visits in their order.
fn tuple(exprs: Vec<syn::Expr>) -> syn::Expr {
    syn::Expr::Tuple(syn::ExprTuple {
        attrs: Vec::new(),
        paren_token: Default::default(),
        elems: exprs.into_iter().collect(),
    })
}

/// The expressions of the arguments of a macro of the format family: the `lead` expressions
/// before the format string, the value of each argument, and the names of the format string.
fn format(args: Vec<syn::Expr>, lead: usize) -> Vec<syn::Expr> {
    let mut args = args.into_iter();
    let mut exprs: Vec<syn::Expr> = args.by_ref().take(lead).collect();
    let mut rest: Vec<syn::Expr> = args.collect();
    let text = match rest.first() {
        Some(syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        })) => Some(text.clone()),
        _ => None,
    };
    if text.is_some() {
        rest.remove(0);
    }
    let (names, values): (Vec<Option<String>>, Vec<syn::Expr>) =
        rest.into_iter().map(named).unzip();
    exprs.extend(values);
    if let Some(text) = text {
        let given = |name: &String| names.iter().flatten().any(|n| n == name);
        let free = inline_names(&text.value())
            .into_iter()
            .filter(|n| !given(n));
        exprs.extend(free.map(|name| path(&name, text.span())));
    }
    exprs
}

/// The name and the value of a named argument (`name = value`), or the expression of another.
fn named(arg: syn::Expr) -> (Option<String>, syn::Expr) {
    match arg {
        syn::Expr::Assign(assign) => match &*assign.left {
            syn::Expr::Path(p) if p.path.get_ident().is_some() => {
                let name = p.path.get_ident().map(ToString::to_string);
                (name, *assign.right)
            }
            _ => (None, syn::Expr::Assign(assign)),
        },
        other => (None, other),
    }
}

/// The names of a format string: the argument of each `{…}` that is a name, and each name before
/// a `$` in its spec (`{:>width$.prec$}`). `{{` is no argument.
fn inline_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        if let Some(after) = rest.strip_prefix('{') {
            rest = after;
            continue;
        }
        let Some(close) = rest.find('}') else { break };
        let (arg, spec) = rest[..close]
            .split_once(':')
            .unwrap_or((&rest[..close], ""));
        let widths = spec.split('$').rev().skip(1);
        let widths = widths.filter_map(|part| part.rsplit(|c: char| !word(c)).next());
        names.extend(
            iter::once(arg.trim())
                .chain(widths)
                .filter(|n| is_name(n))
                .map(str::to_string),
        );
        rest = &rest[close + 1..];
    }
    names
}

/// True for a character of a name.
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// True for a name of the code: a letter or `_`, then letters, digits and `_`; `_` alone is none.
fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    let first = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_');
    first && text != "_" && chars.all(word)
}

/// The path of the name `name` at `span`.
fn path(name: &str, span: Span) -> syn::Expr {
    syn::Expr::Path(syn::ExprPath {
        attrs: Vec::new(),
        qself: None,
        path: syn::Ident::new(name, span).into(),
    })
}

/// `matches!(value, pattern if guard)` as `match value { pattern if guard => () }`.
fn matches(input: ParseStream) -> syn::Result<syn::Expr> {
    let value: syn::Expr = input.parse()?;
    input.parse::<syn::Token![,]>()?;
    let pat = syn::Pat::parse_multi_with_leading_vert(input)?;
    let guard = match input.parse::<Option<syn::Token![if]>>()? {
        Some(token) => Some((token, Box::new(input.parse::<syn::Expr>()?))),
        None => None,
    };
    input.parse::<Option<syn::Token![,]>>()?;
    let arm = syn::Arm {
        attrs: Vec::new(),
        pat,
        guard,
        fat_arrow_token: Default::default(),
        body: Box::new(tuple(Vec::new())),
        comma: None,
    };
    Ok(syn::Expr::Match(syn::ExprMatch {
        attrs: Vec::new(),
        match_token: Default::default(),
        expr: Box::new(value),
        brace_token: Default::default(),
        arms: vec![arm],
    }))
}
