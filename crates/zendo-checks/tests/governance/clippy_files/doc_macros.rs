//! The attributes that a macro of base or of the core writes (CORE-1, ADR 0049): a metavariable
//! in an attribute of a rule of `macro_rules!` can write a doc attribute that the check of the doc
//! tests does not read, since the call passes it with no `#[`. Only `#[$x]` of a metavariable that
//! the matcher of the same rule binds as `#[$x:meta]` passes: the call holds each such attribute
//! with its `#[`, as `///` lines or as `#[doc …]`, and the check reads it there. And no rule
//! writes the `#` of an attribute from a metavariable: `$h [doc = $t]`, with `#` passed as a `tt`,
//! is an attribute that neither the rule nor the call holds (`hashes` finds a `#` of the call that
//! starts no attribute).

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// The form of an attribute of a rule with a metavariable in it.
const IN_ATTRIBUTE: &str = "a metavariable in an attribute of a macro";
/// The form of a metavariable that can write the `#` of an attribute.
const HASH: &str = "a metavariable followed by a bracket, a `!` or a metavariable in a macro";

/// The lines, from 1, of the forms of `text` by which a macro writes an attribute that the call
/// does not hold: an attribute of a rule with a metavariable in it, other than `#[$x]` of a
/// metavariable that the matcher of the rule binds as `#[$x:meta]`, and a metavariable of a rule
/// that can write the `#` of an attribute; line 1 when `text` is no Rust tokens.
pub(super) fn written_attributes(text: &str) -> Vec<(usize, &'static str)> {
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return vec![(1, "a text that is no Rust tokens")];
    };
    let mut found = Vec::new();
    in_items(tokens, &mut found);
    found.sort();
    found
}

/// Each rule of each `macro_rules!` of `tokens`, also inside a module, a function or a rule.
fn in_items(tokens: TokenStream, found: &mut Vec<(usize, &'static str)>) {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        let TokenTree::Group(group) = tree else {
            continue;
        };
        if at >= 3 && is_macro_rules(&list[at - 3..at]) {
            rules(group.stream(), found);
        }
        in_items(group.stream(), found);
    }
}

/// Whether `head` is `macro_rules ! <name>`.
fn is_macro_rules(head: &[TokenTree]) -> bool {
    matches!(head, [TokenTree::Ident(word), TokenTree::Punct(bang), TokenTree::Ident(_)]
        if word == "macro_rules" && bang.as_char() == '!')
}

/// The rules `(matcher) => {transcriber}` of the body of a `macro_rules!`: the attributes of each
/// transcriber with a metavariable that its matcher does not bind as `#[$x:meta]`.
fn rules(body: TokenStream, found: &mut Vec<(usize, &'static str)>) {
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
            let mut bound = Vec::new();
            bound_as_attributes(matcher.stream(), &mut bound);
            unbound_attributes(transcriber.stream(), &bound, found);
            hash_writers(transcriber.stream(), found);
        }
    }
}

/// The attribute that starts at `at` of `list`, `#[…]` or `#![…]`: its group and the line of its
/// `#`.
fn attribute_at(list: &[TokenTree], at: usize) -> Option<(TokenStream, usize)> {
    let TokenTree::Punct(hash) = &list[at] else {
        return None;
    };
    let bracket = match list.get(at + 1)? {
        TokenTree::Punct(bang) if bang.as_char() == '!' => list.get(at + 2)?,
        other => other,
    };
    match bracket {
        TokenTree::Group(group)
            if hash.as_char() == '#' && group.delimiter() == Delimiter::Bracket =>
        {
            Some((group.stream(), hash.span().start().line))
        }
        _ => None,
    }
}

/// The names of the metavariables that `matcher` binds as `#[$x:meta]`, also in a repetition.
fn bound_as_attributes(matcher: TokenStream, bound: &mut Vec<String>) {
    let list: Vec<TokenTree> = matcher.into_iter().collect();
    for at in 0..list.len() {
        if let Some((attribute, _)) = attribute_at(&list, at) {
            let parts: Vec<String> = attribute.into_iter().map(|t| t.to_string()).collect();
            if let [dollar, name, colon, meta] = parts.as_slice()
                && dollar == "$"
                && colon == ":"
                && meta == "meta"
            {
                bound.push(name.clone());
            }
        }
        if let TokenTree::Group(group) = &list[at] {
            bound_as_attributes(group.stream(), bound);
        }
    }
}

/// The lines of the attributes of `transcriber` with a metavariable in them, but `#[$x]` of a name
/// of `bound`; also in a repetition or a block.
fn unbound_attributes(
    transcriber: TokenStream,
    bound: &[String],
    found: &mut Vec<(usize, &'static str)>,
) {
    let list: Vec<TokenTree> = transcriber.into_iter().collect();
    for at in 0..list.len() {
        if let Some((attribute, line)) = attribute_at(&list, at)
            && has_metavariable(attribute.clone())
            && !passed_on(attribute, bound)
        {
            found.push((line, IN_ATTRIBUTE));
        }
        if let TokenTree::Group(group) = &list[at] {
            unbound_attributes(group.stream(), bound, found);
        }
    }
}

/// The lines of the metavariables of `transcriber`, also in a repetition or a block, that can
/// write the `#` of an attribute: each one followed by a bracket group, by a `!` that is no `!=`,
/// or by another metavariable. A `#` can stand only before `[` or `![`.
fn hash_writers(transcriber: TokenStream, found: &mut Vec<(usize, &'static str)>) {
    let list: Vec<TokenTree> = transcriber.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        if let Some(end) = metavariable_end(&list, at)
            && (is_bang(&list, end)
                || metavariable_end(&list, end).is_some()
                || bracket(&list, end))
        {
            found.push((tree.span().start().line, HASH));
        }
        if let TokenTree::Group(group) = tree {
            hash_writers(group.stream(), found);
        }
    }
}

/// The place after the metavariable that starts at `at` of `list`: `$x`, or a repetition
/// `$( … )` with its separator, if it has one, and its `*`, `+` or `?`.
pub(super) fn metavariable_end(list: &[TokenTree], at: usize) -> Option<usize> {
    let is = |at: usize, marks: &[char]| punct_of(list.get(at), marks);
    if !is(at, &['$']) {
        return None;
    }
    match list.get(at + 1)? {
        TokenTree::Ident(_) => Some(at + 2),
        TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis => {
            let ops = ['*', '+', '?'];
            (2..=3)
                .map(|n| at + n)
                .find(|&end| is(end, &ops))
                .map(|end| end + 1)
        }
        _ => None,
    }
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
fn bracket(list: &[TokenTree], at: usize) -> bool {
    matches!(list.get(at), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket)
}

/// Whether `tokens` hold a `$`, also in a group.
fn has_metavariable(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Punct(punct) => punct.as_char() == '$',
        TokenTree::Group(group) => has_metavariable(group.stream()),
        _ => false,
    })
}

/// Whether the attribute `attribute` is `$x` alone, of a name of `bound`.
fn passed_on(attribute: TokenStream, bound: &[String]) -> bool {
    let list: Vec<TokenTree> = attribute.into_iter().collect();
    matches!(list.as_slice(), [TokenTree::Punct(dollar), TokenTree::Ident(name)]
        if dollar.as_char() == '$' && bound.contains(&name.to_string()))
}

/// The lines of the forms that `written_attributes` finds in `text`.
fn lines(text: &str) -> Vec<usize> {
    let found = written_attributes(text).into_iter();
    found.map(|(line, _)| line).collect()
}

// CORE-1 (the plant P of the critic of round 6 of C6): a metavariable in an attribute of a rule
// is found, also in a `cfg_attr`, in the value of an attribute, in a rule of another rule's
// matcher or in a macro inside a function, unless the matcher of the same rule binds it as
// `#[$x:meta]`, as `acts!` of `keys/act.rs` does; an attribute with no metavariable is not.
#[test]
fn a_metavariable_in_an_attribute_of_a_macro_is_found() {
    let text = "\
macro_rules! p { ($m:meta) => { #[$m] pub fn p() {} } }
macro_rules! q { ($(#[$doc:meta])* $n:ident) => { $(#[$doc])* #[derive(Debug)] struct $n; } }
macro_rules! r {
    ($(#[$a:meta])*) => {};
    ($a:meta) => { #[$a] fn r() {} };
}
macro_rules! s { ($(#[$d:meta])*) => { #[cfg_attr(test, $d)] fn s() {} } }
macro_rules! t { ($text:literal) => { #[doc = $text] fn t() {} } }
mod m {
    fn f() {
        macro_rules! u { ($m:meta) => { mod u { #![$m] } } }
    }
}
#[derive(Debug)]
struct Plain;
macro_rules! v {
    ($(#[$d:meta])* $m:meta) => {
        $(#[$d])*
        #[$m]
        fn v() {}
    };
}
";
    assert_eq!(lines(text), [1, 5, 7, 8, 11, 19]);
}

// CORE-1 (the plant C of the critic of R1): a rule that writes the `#` of an attribute from a
// metavariable, `$h [doc = $t]` with `#` passed as a `tt`, is found: a metavariable or a
// repetition followed by a bracket group, by a `!`, or by another metavariable, also in a
// repetition or a block; and `$h [path = $p]` too. A metavariable followed by a path, a
// parenthesis group, `!=` or a literal word is not, as in `acts!` and `act_of_panes!`.
#[test]
fn a_metavariable_that_writes_the_hash_of_an_attribute_is_found() {
    let text = "\
macro_rules! c { ($h:tt $t:literal) => { $h [doc = $t] pub fn c() {} } }
macro_rules! d { ($h:tt $t:literal) => { $h ! [doc = $t] } }
macro_rules! e { ($h:tt $g:tt) => { $h $g pub fn e() {} } }
macro_rules! f { ($($h:tt)*) => { $($h)* [doc = \"x\"] pub fn f() {} } }
macro_rules! g { ($h:tt $p:literal) => { mod m { $h [path = $p] mod g; } } }
macro_rules! h { ($($h:tt),*) => { $($h)!* } }
macro_rules! ok {
    ($($pane:ident: $name:ident),*) => {
        match x { $(Act::$pane(_) => Pane::$pane),* }
        match y { $(Pane::$pane => $name::of(name).map(Act::$pane)),* }
        const B: bool = $pane != 1;
        match z { $($text => Some($name::$variant),)* _ => None }
    };
}
";
    assert_eq!(lines(text), [1, 2, 3, 4, 5]);
}

// CORE-1: a text that is no Rust tokens is found, at its first line.
#[test]
fn a_text_that_is_no_tokens_is_found() {
    assert_eq!(
        written_attributes("fn f() {}\nconst S: &str = \"open;\n"),
        [(1, "a text that is no Rust tokens")]
    );
}
