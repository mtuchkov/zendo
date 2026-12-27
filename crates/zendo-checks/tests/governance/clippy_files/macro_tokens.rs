//! The tokens of the rules of `macro_rules!` that the checks of base and of the core read
//! (CORE-1, ADR 0049): the rules of a body, the fragment that a matcher binds to each
//! metavariable, where a metavariable or a repetition ends, and a word without its raw prefix.

use proc_macro2::{Delimiter, Ident, Spacing, TokenStream, TokenTree};

/// The form of a repetition `$( … )` whose separator or operator the checks do not read: a
/// separator of several tokens (`=>`, `::`, `&&`, `..`, `*=`, a lifetime), which the rules on a
/// repetition would not see.
pub(super) const UNREADABLE: &str = "a repetition that the check cannot read";

/// The name of `ident` without its raw prefix: `r#include` is the word `include`.
pub(super) fn unraw(ident: &Ident) -> String {
    let name = ident.to_string();
    name.strip_prefix("r#")
        .map_or_else(|| name.clone(), str::to_string)
}

/// Whether `head` is `macro_rules ! <name>`.
pub(super) fn is_macro_rules(head: &[TokenTree]) -> bool {
    matches!(head, [TokenTree::Ident(word), TokenTree::Punct(bang), TokenTree::Ident(_)]
        if unraw(word) == "macro_rules" && bang.as_char() == '!')
}

/// Each rule `(matcher) => {transcriber}` of the body of a `macro_rules!`.
pub(super) fn each_rule(body: TokenStream, mut each: impl FnMut(TokenStream, TokenStream)) {
    let list: Vec<TokenTree> = body.into_iter().collect();
    for rule in list.windows(4) {
        if let [
            TokenTree::Group(matcher),
            TokenTree::Punct(eq),
            TokenTree::Punct(gt),
            TokenTree::Group(transcriber),
        ] = rule
            && eq.as_char() == '='
            && gt.as_char() == '>'
        {
            each(matcher.stream(), transcriber.stream());
        }
    }
}

/// The metavariables that `matcher` binds, each with its fragment (`tt`, `expr`, `ident`, …),
/// also in a repetition.
pub(super) fn fragments(matcher: TokenStream) -> Vec<(String, String)> {
    let list: Vec<TokenTree> = matcher.into_iter().collect();
    let bound = list.windows(4).filter_map(|four| match four {
        [
            TokenTree::Punct(dollar),
            TokenTree::Ident(name),
            TokenTree::Punct(colon),
            TokenTree::Ident(kind),
        ] if dollar.as_char() == '$' && colon.as_char() == ':' => Some((unraw(name), unraw(kind))),
        _ => None,
    });
    let inner = list.iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(fragments(group.stream())),
        _ => None,
    });
    bound.chain(inner.flatten()).collect()
}

/// The names of the metavariables of `tokens`, also in a group.
fn names(tokens: TokenStream) -> Vec<String> {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    let here = list.windows(2).filter_map(|two| match two {
        [TokenTree::Punct(dollar), TokenTree::Ident(name)] if dollar.as_char() == '$' => {
            Some(unraw(name))
        }
        _ => None,
    });
    let inner = list.iter().filter_map(|tree| match tree {
        TokenTree::Group(group) => Some(names(group.stream())),
        _ => None,
    });
    here.chain(inner.flatten()).collect()
}

/// The place after the metavariable that starts at `at` of `list` when it can write a fragment of
/// `kinds`: `$x` that `bound` binds as one of them, or a repetition that holds one. A name that
/// `bound` does not bind (but `$crate`) can be any fragment.
pub(super) fn carrying(
    list: &[TokenTree],
    at: usize,
    bound: &[(String, String)],
    kinds: &[&str],
) -> Option<usize> {
    let end = metavariable_end(list, at)?;
    let of_kind = |name: String| {
        let mut kinds_of = bound.iter().filter(|(n, _)| *n == name).peekable();
        let unbound = kinds_of.peek().is_none() && name != "crate";
        unbound || kinds_of.any(|(_, kind)| kinds.contains(&kind.as_str()))
    };
    let carries = match &list[at + 1] {
        TokenTree::Ident(name) => of_kind(unraw(name)),
        TokenTree::Group(group) => names(group.stream()).into_iter().any(of_kind),
        _ => false,
    };
    carries.then_some(end)
}

/// The place after the metavariable that starts at `at` of `list`: `$x`, or a repetition
/// `$( … )` with its separator, if it has one, and its `*`, `+` or `?`. rustc takes one token as
/// the separator; when proc_macro2 splits it (`=>`, `::`, `&&`, `..`, `*=`, a lifetime), the
/// repetition has no end here (`unreadable`).
pub(super) fn metavariable_end(list: &[TokenTree], at: usize) -> Option<usize> {
    if !punct_of(list.get(at), &['$']) {
        return None;
    }
    match list.get(at + 1)? {
        TokenTree::Ident(_) => Some(at + 2),
        TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis => {
            let separator = !matches!(list.get(at + 2), Some(TokenTree::Group(_)));
            match (op(list, at + 2), separator && op(list, at + 3)) {
                (true, _) => Some(at + 3),
                (false, true) => Some(at + 4),
                (false, false) => None,
            }
        }
        _ => None,
    }
}

/// Whether the token at `at` of `list` is the `*`, `+` or `?` of a repetition: not the start of
/// `*=` or `+=`, which rustc reads as one token, a separator. No other token of rustc starts with
/// one of them, and none ends with one, so a separator of one token stands before it.
fn op(list: &[TokenTree], at: usize) -> bool {
    let joint = matches!(list.get(at), Some(TokenTree::Punct(p)) if p.spacing() == Spacing::Joint);
    let glued = joint && punct_of(list.get(at), &['*', '+']) && punct_of(list.get(at + 1), &['=']);
    punct_of(list.get(at), &['*', '+', '?']) && !glued
}

/// Whether a repetition `$( … )` starts at `at` of `list` whose end `metavariable_end` cannot
/// read: a separator of several tokens. The rules on a repetition do not see it, so the checks
/// deny it as a form of its own (`UNREADABLE`).
pub(super) fn unreadable(list: &[TokenTree], at: usize) -> bool {
    let paren = matches!(list.get(at + 1),
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis);
    punct_of(list.get(at), &['$']) && paren && metavariable_end(list, at).is_none()
}

/// A repetition `$( … ) sep op` of a transcriber: its tokens, its separator and its operator (`*`,
/// `+` or `?`).
pub(super) struct Repetition {
    pub(super) tokens: Vec<TokenTree>,
    pub(super) separator: Option<TokenTree>,
    pub(super) op: char,
}

/// The repetition that starts at `at` of `list`.
pub(super) fn repetition(list: &[TokenTree], at: usize) -> Option<Repetition> {
    let end = metavariable_end(list, at)?;
    let TokenTree::Group(group) = &list[at + 1] else {
        return None;
    };
    let TokenTree::Punct(op) = &list[end - 1] else {
        return None;
    };
    Some(Repetition {
        tokens: group.stream().into_iter().collect(),
        separator: (end - at == 4).then(|| list[at + 2].clone()),
        op: op.as_char(),
    })
}

/// The line of each `macro_rules!` of `tokens`, also in a group: inside a rule, a macro that the
/// rule defines binds metavariables that the matcher of the rule does not.
pub(super) fn nested_rules(tokens: TokenStream, each: &mut impl FnMut(usize)) {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        match tree {
            TokenTree::Ident(word) if unraw(word) == "macro_rules" && is_bang(&list, at + 1) => {
                each(word.span().start().line);
            }
            TokenTree::Group(group) => nested_rules(group.stream(), each),
            _ => {}
        }
    }
}

/// Whether the token at `at` of `list` is a delimited group: `( … )`, `[ … ]` or `{ … }`.
pub(super) fn group(list: &[TokenTree], at: usize) -> bool {
    matches!(list.get(at), Some(TokenTree::Group(g)) if g.delimiter() != Delimiter::None)
}

/// Whether `tree` is a punctuation of `marks`.
fn punct_of(tree: Option<&TokenTree>, marks: &[char]) -> bool {
    matches!(tree, Some(TokenTree::Punct(p)) if marks.contains(&p.as_char()))
}

/// Whether the token at `at` of `list` is a `!` that is not the start of `!=`.
pub(super) fn is_bang(list: &[TokenTree], at: usize) -> bool {
    let next_is_eq = matches!(list.get(at + 1), Some(TokenTree::Punct(p)) if p.as_char() == '=');
    matches!(list.get(at), Some(TokenTree::Punct(bang))
        if bang.as_char() == '!' && !(bang.spacing() == Spacing::Joint && next_is_eq))
}

/// Whether the token at `at` of `list` is a bracket group.
pub(super) fn bracket(list: &[TokenTree], at: usize) -> bool {
    matches!(list.get(at), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket)
}
