//! The attributes that a macro of base or of the core writes (CORE-1, ADR 0049): a metavariable
//! in an attribute of a rule of `macro_rules!` can write a doc attribute that the check of the doc
//! tests does not read, since the call passes it with no `#[`. Only `#[$x]` of a metavariable that
//! the matcher of the same rule binds as `#[$x:meta]` passes: the call holds each such attribute
//! with its `#[`, as `///` lines or as `#[doc …]`, and the check reads it there. And no rule
//! writes the `#` of an attribute from a `tt` metavariable: `$h [doc = $t]`, with `#` passed as a
//! `tt`, is an attribute that neither the rule nor the call holds (`hashes` finds a `#` of the
//! call that starts no attribute).

use super::macro_tokens::{Repetition, UNREADABLE, bracket, carrying, each_rule, fragments};
use super::macro_tokens::{is_bang, is_macro_rules, nested_rules, repetition, unraw, unreadable};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// The form of an attribute of a rule with a metavariable in it.
const IN_ATTRIBUTE: &str = "a metavariable in an attribute of a macro";
/// The form of a metavariable that can write the `#` of an attribute.
const HASH: &str = "a `tt` followed by a bracket, a `!`, a `tt` or a repetition in a macro";
/// The form of a repetition that can join a `tt` of one round to the start of the next.
const WRAP: &str = "a repetition with no separator that ends with a `tt` in a macro";
/// The form of a macro that a rule defines.
const NESTED: &str = "a `macro_rules!` inside a rule";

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

/// The rules `(matcher) => {transcriber}` of the body of a `macro_rules!`: the attributes of each
/// transcriber with a metavariable that its matcher does not bind as `#[$x:meta]`, and the
/// metavariables of each transcriber that can write the `#` of an attribute.
fn rules(body: TokenStream, found: &mut Vec<(usize, &'static str)>) {
    each_rule(body, |matcher, transcriber| {
        let mut bound = Vec::new();
        bound_as_attributes(matcher.clone(), &mut bound);
        unbound_attributes(transcriber.clone(), &bound, found);
        nested_rules(transcriber.clone(), &mut |line| found.push((line, NESTED)));
        hash_writers(transcriber, &fragments(matcher), found);
    });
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
            let unraw = |word: &str| word.strip_prefix("r#").unwrap_or(word).to_string();
            if let [dollar, name, colon, meta] = parts.as_slice()
                && dollar == "$"
                && colon == ":"
                && unraw(meta) == "meta"
            {
                bound.push(unraw(name));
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
/// write the `#` of an attribute: each `tt` of `bound` (or name that it does not bind), or
/// repetition of one, followed by a bracket group, by a `!` that is no `!=`, by another `tt` or by
/// a repetition; each repetition with no separator that ends with a `tt` and so joins it to the
/// start of its next round; and each repetition whose separator the check cannot read, which the
/// other rules do not see. A `#` stands only before `[` or `![`, and only a `tt` carries a `#`:
/// rustc refuses an `expr` or a `stmt` after it.
fn hash_writers(
    transcriber: TokenStream,
    bound: &[(String, String)],
    found: &mut Vec<(usize, &'static str)>,
) {
    let list: Vec<TokenTree> = transcriber.into_iter().collect();
    let tt = |at: usize| carrying(&list, at, bound, &["tt"]);
    for (at, tree) in list.iter().enumerate() {
        let line = tree.span().start().line;
        if let Some(end) = tt(at)
            && (is_bang(&list, end)
                || tt(end).is_some()
                || bracket(&list, end)
                || repetition(&list, end).is_some())
        {
            found.push((line, HASH));
        }
        if repetition(&list, at).is_some_and(|rep| wraps(&rep, bound)) {
            found.push((line, WRAP));
        }
        if unreadable(&list, at) {
            found.push((line, UNREADABLE));
        }
        if let TokenTree::Group(group) = tree {
            hash_writers(group.stream(), bound, found);
        }
    }
}

/// Whether the repetition `rep` joins a `tt` at its end to the start of its next round: it has no
/// separator, can repeat, and ends with a `tt` of `bound` or a repetition of one.
fn wraps(rep: &Repetition, bound: &[(String, String)]) -> bool {
    let len = rep.tokens.len();
    let ends_with_tt = (0..len).any(|at| carrying(&rep.tokens, at, bound, &["tt"]) == Some(len));
    rep.separator.is_none() && rep.op != '?' && ends_with_tt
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
        if dollar.as_char() == '$' && bound.contains(&unraw(name)))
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

// CORE-1 (the plant C of the critic of R1, P1 and P5 of the second critic of the fixes): a rule
// that can write the `#` of an attribute from a metavariable is found, by its structure: a `tt`
// (or a metavariable that the matcher does not bind, or a repetition of one) followed by a bracket
// group, a `!`, another `tt` or a repetition (`$h [doc = $t]`, `$h $([doc = $t])*`, `$h [path =
// $p]`); a repetition with no separator that ends with a `tt`, which joins it to the start of its
// next round (`$($t)*`, `$($x $h)*`); and a `macro_rules!` inside a rule. Only a `tt` carries a
// `#` (rustc refuses an `expr` or a `stmt` after it), so an index `$a[0]`, an operator `$a $o $b`,
// a callback `$cb!(1)`, `$h:ident` before a `tt`, `struct $n $f`, `$($t),*`, and what `acts!` and
// `act_of_panes!` do are not.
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
macro_rules! first { ($a:expr) => { $a[0] } }
macro_rules! op { ($a:expr, $o:tt, $b:expr) => { $a $o $b } }
macro_rules! cb { ($cb:ident) => { $cb!(1) } }
macro_rules! i { ($h:ident $g:tt) => { $h $g } }
macro_rules! j { ($h:tt $($g:tt)*) => { $h $($g)* } }
macro_rules! k { ($($h:tt)* ; $e:expr) => { $($h)* $e } }
macro_rules! p1 { ($h:tt $x:tt $($t:literal)*) => { $h $([doc = $t])* pub fn f() {} } }
macro_rules! w { ($($t:tt $s:tt)*) => { $($t)* } }
macro_rules! w2 { ($($t:tt),*) => { $($t),* } }
macro_rules! o5 { ($n:ident) => { macro_rules! $n { ($h:tt $t:literal) => { $h [doc = $t] } } } }
macro_rules! st { ($n:ident $f:tt) => { pub struct $n $f } }
macro_rules! w3 { ($($x:tt $h:tt)*) => { $($x $h)* } }
";
    assert_eq!(
        lines(text),
        [1, 2, 3, 4, 4, 5, 19, 19, 20, 21, 22, 24, 24, 26, 26]
    );
}

// CORE-1, ADR 0049 (N12 of the fourth critic of the fixes, the plants Z1 to Z4 and Z8): a
// repetition of a rule whose separator is several tokens (`=>`, `::`, `&&`, `..`, `*=`, a lifetime)
// is found as a form of its own: the rules on a `tt` before a repetition and on a repetition with no
// separator cannot read it. A repetition with a separator of one token (`$($t),*`, `$($u);*`) or
// with none (`$($a)?`) is read, and not found.
#[test]
fn a_repetition_that_the_check_cannot_read_is_found() {
    let text = "\
macro_rules! z1 { ($h:tt $x:tt $($t:literal)=>*) => { $h $([doc = $t])=>* pub fn z1() {} } }
macro_rules! z2 { ($h:tt $x:tt $($d:tt)::*) => { $h $($d)::* pub fn z2() {} } }
macro_rules! z3 { ($($h:tt)&&* ; $x:tt $t:literal) => { $($h)&&* [doc = $t] pub fn z3() {} } }
macro_rules! z4 { ($h:tt $x:tt $($t:literal)'a*) => { $h $([doc = $t])'a* pub fn z4() {} } }
macro_rules! z8 { ($h:tt $x:tt $($t:literal)=>*) => { $h $(! [doc = $t])=>* } }
macro_rules! d { ($($t:literal)..*) => { $([doc = $t])..* pub fn d() {} } }
macro_rules! s { ($($i:ident)*=*) => { $($i)*=* pub fn s() {} } }
macro_rules! ok { ($($t:ident),* ; $($u:ident);* ; $($a:ident)?) => { f($($t),*); g($($u);*); $($a)? } }
";
    let want = (1..=7).map(|line| (line, UNREADABLE));
    assert_eq!(written_attributes(text), want.collect::<Vec<_>>());
}

// CORE-1: a text that is no Rust tokens is found, at its first line.
#[test]
fn a_text_that_is_no_tokens_is_found() {
    assert_eq!(
        written_attributes("fn f() {}\nconst S: &str = \"open;\n"),
        [(1, "a text that is no Rust tokens")]
    );
}
