//! The wraps of the docs group that become constructors: `Msg::Docs(docs::News::Library(n))` is
//! `Msg::docs(n)`, and `Cmd::Docs(docs::Cmd::Tabs { .. })` is `Cmd::docs(docs::Cmd::Tabs { .. })`.

use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::scan::Scan;
use super::text::Edit;

/// The macros whose arguments after the first are a pattern.
const PATTERN_MACROS: [&str; 3] = ["matches", "assert_matches", "debug_assert_matches"];

/// The arguments of `mac` that parse as expressions: the first one of a macro with a pattern,
/// else all, else none.
pub fn arguments(mac: &syn::Macro) -> Vec<syn::Expr> {
    let name = mac
        .path
        .segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default();
    if PATTERN_MACROS.contains(&name.as_str()) {
        let first = |input: ParseStream| {
            let expr: syn::Expr = input.parse()?;
            let _: proc_macro2::TokenStream = input.parse()?;
            Ok(expr)
        };
        return first.parse2(mac.tokens.clone()).into_iter().collect();
    }
    let all = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
    all.parse2(mac.tokens.clone())
        .map(|args| args.into_iter().collect())
        .unwrap_or_default()
}

/// The names of `path`.
fn names(path: &syn::Path) -> Vec<String> {
    path.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// The edits of a wrap, and the byte ranges that they delete.
pub type Wrap = (Vec<Edit>, Vec<(usize, usize)>);

/// The edits that make the constructor of the root of `call`, and the ranges that they delete;
/// none when `call` is no wrap of the docs group.
pub fn of(call: &syn::ExprCall, scan: &Scan) -> Option<Wrap> {
    let syn::Expr::Path(func) = &*call.func else {
        return None;
    };
    let (enum_, docs) = match &names(&func.path)[..] {
        [.., owner, docs] if docs == "Docs" && owner == "Msg" => {
            ("News", func.path.segments.last()?)
        }
        [.., owner, docs] if docs == "Docs" && owner == "Cmd" => {
            ("Cmd", func.path.segments.last()?)
        }
        _ => return None,
    };
    let [arg] = &call.args.iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    let (path, inner) = match arg {
        syn::Expr::Call(c) => match &*c.func {
            syn::Expr::Path(p) if p.qself.is_none() => (&p.path, Some(c)),
            _ => return None,
        },
        syn::Expr::Struct(s) if s.qself.is_none() => (&s.path, None),
        syn::Expr::Path(p) if p.qself.is_none() => (&p.path, None),
        _ => return None,
    };
    let full = scan.resolve(&names(path));
    let [.., core, group, kind, variant] = &full[..] else {
        return None;
    };
    if core != "core" || group != "docs" || kind != enum_ {
        return None;
    }
    let (text, offsets, wraps) = scan.text();
    let (from, to) = offsets.range(text, docs.ident.span());
    let mut edits = vec![Edit {
        from,
        to,
        with: "docs".to_string(),
    }];
    let mut deleted = Vec::new();
    if let Some(inner) =
        inner.filter(|c| c.args.len() == 1 && wraps.contains(&(kind.clone(), variant.clone())))
    {
        let start = offsets.range(text, path.segments[0].ident.span()).0;
        let start = path
            .leading_colon
            .map_or(start, |colon| offsets.range(text, colon.spans[0]).0);
        let open = offsets.range(text, inner.paren_token.span.open()).1;
        let (close_from, close_to) = offsets.range(text, inner.paren_token.span.close());
        edits.push(Edit {
            from: start,
            to: open,
            with: String::new(),
        });
        edits.push(Edit {
            from: close_from,
            to: close_to,
            with: String::new(),
        });
        deleted.push((start, open));
    }
    Some((edits, deleted))
}
