//! The rule statements of ADR 0049 (Limitations) and of the C0 details (the token rules of base
//! and the core) hold (CORE-1, ADR 0049): each test plants the forms of one statement and fails
//! when a check lets one pass, and when a check finds a form that the statement keeps legal. So the
//! texts and the checks cannot drift apart.

use super::{doc_tests, outside_src};
use std::path::Path;

/// The forms that the checks of the doc tests and of the code from outside `src` find in `text`,
/// read as the file `keys/act.rs` of base.
fn forms(text: &str) -> Vec<String> {
    let src = Path::new("crates/zendo-base/src");
    let doc = doc_tests::doc_test_forms(text).into_iter();
    let code = outside_src::outside_src(src, &src.join("keys/act.rs"), text).into_iter();
    let doc = doc.map(|(line, form)| format!("{line}: {form}"));
    doc.chain(code.map(|(line, form)| format!("{line}: {form}")))
        .collect()
}

/// The plants of `plants` that the checks let pass.
fn passed<'a>(plants: &[&'a str]) -> Vec<&'a str> {
    let plants = plants.iter().copied();
    plants.filter(|plant| forms(plant).is_empty()).collect()
}

/// The legal texts of `legal` in which the checks find a form, each with its forms.
fn refused<'a>(legal: &[&'a str]) -> Vec<(&'a str, Vec<String>)> {
    let legal = legal.iter().map(|text| (*text, forms(text)));
    legal.filter(|(_, found)| !found.is_empty()).collect()
}

// CORE-1, ADR 0049, the C0 details: "In the doc, also of the unit tests: a doc attribute, a block
// doc comment, a fence that is not `text`, left open or in a block quote, and a line indented four
// columns past its block, its list item or its quote."
#[test]
fn the_doc_forms_of_the_c0_details_are_denied() {
    let plants = [
        "#[doc = \"x\"]\nfn a() {}\n",
        "/** x */\nfn a() {}\n",
        "/// ```\n/// x\n/// ```\nfn a() {}\n",
        "/// ```text\nfn a() {}\n",
        "/// > ```text\n/// > x\n/// > ```\nfn a() {}\n",
        "/// a\n///     b\nfn a() {}\n",
        "/// -     b\nfn a() {}\n",
        "/// >     b\nfn a() {}\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    assert_eq!(refused(&["/// ```text\n/// x\n/// ```\nfn a() {}\n"]), []);
    let mut files = Vec::new();
    outside_src::files(Path::new("crates/zendo-base/src"), &mut files);
    let tests = files
        .iter()
        .filter(|f| f.to_string_lossy().ends_with("_tests.rs"));
    assert!(
        tests.count() > 0,
        "the check of the doc tests reads the unit tests too"
    );
}

// CORE-1, ADR 0049, the C0 details: "A doc block joins the doc lines of one kind (`//!` or `///`)
// across attributes, comments and blank lines, and a fence on a line indented to a list item
// stands in that item."
#[test]
fn the_doc_blocks_of_the_c0_details_join_by_kind() {
    let plants = [
        "/// a\n///\n#[allow(x)]\n// c\n\n///     b\nfn a() {}\n",
        "//! ```text\n//! x\n\n/// ```\n/// y\nfn a() {}\n",
        "/// - item\n///   ```text\n/// ```\n/// y\nfn a() {}\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    let legal = ["/// - item\n///\n///   ```text\n///   x\n///   ```\nfn a() {}\n"];
    assert_eq!(refused(&legal), []);
}

// CORE-1, ADR 0049, the C0 details: "Each `#` starts an attribute at once (`#[` or `#![`)."
#[test]
fn each_hash_of_the_c0_details_starts_an_attribute_at_once() {
    let plants = [
        "# [doc = \"x\"]\nfn a() {}\n",
        "#/* c */[allow(x)]\nfn a() {}\n",
        "m!(# \"x\");\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    assert_eq!(
        refused(&["#![allow(x)]\n#[derive(Debug)]\nstruct S;\n"]),
        []
    );
}

// CORE-1, ADR 0049, the C0 details: "In a rule of a macro: a metavariable in an attribute, but
// `#[$x]` of `#[$x:meta]`; a repetition whose separator is several tokens (`=>`, `::`, `&&`, `..`,
// `*=`, a lifetime), which the rules on a repetition do not read; a `tt` (or a name that the
// matcher does not bind) followed by a bracket, a `!`, a `tt` or a repetition, which can write
// `#[…]`; a repetition with no separator that ends with a `tt`; a `!` after a metavariable or a
// repetition, as the separator of a repetition or at its start; `$i $b` with `$b:tt`, or a
// repetition that holds a `tt`, before arguments; and a `macro_rules!` inside a rule." A
// separator of one token (`;`) is read.
#[test]
fn the_rules_of_a_macro_of_the_c0_details_are_denied() {
    let plants = [
        "macro_rules! m { ($m:meta) => { #[$m] fn a() {} } }\n",
        "macro_rules! m { ($h:tt) => { $h [x] fn a() {} } }\n",
        "macro_rules! m { () => { $h [x] fn a() {} } }\n",
        "macro_rules! m { ($h:tt) => { $h ! [x] } }\n",
        "macro_rules! m { ($h:tt $g:tt) => { $h $g fn a() {} } }\n",
        "macro_rules! m { ($h:tt $($t:literal)*) => { $h $([x = $t])* fn a() {} } }\n",
        "macro_rules! m { ($($t:tt)*) => { $($t)* } }\n",
        "macro_rules! m { ($i:ident) => { $i!(x); } }\n",
        "macro_rules! m { ($($i:ident)*) => { $($i)* !(x); } }\n",
        "macro_rules! m { ($($i:tt)*) => { $($i)!* ; } }\n",
        "macro_rules! m { ($($a:literal)*) => { $(! ($a))* ; } }\n",
        "macro_rules! m { ($i:ident $b:tt) => { $i $b (x); } }\n",
        "macro_rules! m { ($($i:ident $b:tt)?) => { $($i $b)? (x); } }\n",
        "macro_rules! m { ($n:ident) => { macro_rules! $n { () => {} } } }\n",
        "macro_rules! m { ($h:tt $($t:literal)=>*) => { $h $([x = $t])=>* fn a() {} } }\n",
        "macro_rules! m { ($h:tt $($d:tt)::*) => { $h $($d)::* fn a() {} } }\n",
        "macro_rules! m { ($($h:tt)&&* ; $t:literal) => { $($h)&&* [x = $t] fn a() {} } }\n",
        "macro_rules! m { ($i:ident $($a:literal)..*) => { $i $(! ($a))..* ; } }\n",
        "macro_rules! m { ($h:tt $($t:literal)'a*) => { $h $([x = $t])'a* fn a() {} } }\n",
        "macro_rules! m { ($($i:ident)*=*) => { $($i)*=* !(x); } }\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    let legal = [
        "macro_rules! m { ($(#[$d:meta])* $n:ident) => { $(#[$d])* struct $n; } }\n",
        "macro_rules! m { ($($a:ident);*) => { $(f($a));* } }\n",
        "macro_rules! m { ($a:expr) => { $a[0] } }\n",
        "macro_rules! m { ($a:expr, $o:tt, $b:expr) => { $a $o $b } }\n",
        "macro_rules! m { ($n:ident $f:tt) => { pub struct $n $f } }\n",
        "macro_rules! m { ($($t:tt),*) => { f($($t),*) } }\n",
    ];
    assert_eq!(refused(&legal), []);
}

// CORE-1, ADR 0049, the C0 details: "Code from outside `src`: `include` in `include!`, a `use`, a
// `macro_rules!` or the arguments of a macro call, also as `r#include`; a `#[path]` out of `src`
// or to a file that is not `.rs`."
#[test]
fn the_code_from_outside_src_of_the_c0_details_is_denied() {
    let plants = [
        "include!(\"x.rs\");\n",
        "use core::include as i;\n",
        "macro_rules! m { () => { include } }\n",
        "m!(include);\n",
        "r#match!(include, !);\n",
        "r#include!(\"x.rs\");\n",
        "#[path = \"../../../x.rs\"]\nmod x;\n",
        "#[path = \"x.txt\"]\nmod x;\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    let legal = [
        "const K: &str = include_str!(\"../../keymap.toml\");\n",
        "const B: &[u8] = include_bytes!(\"../../font.bin\");\n",
        "#[path = \"resolve.rs\"]\nmod resolve;\n",
        "fn f(m: &M) -> bool { m.include.is_empty() }\n",
        "fn g(m: &M) { if !(m.include.is_empty()) {} }\n",
    ];
    assert_eq!(refused(&legal), []);
}

// CORE-1, ADR 0049 Limitations: "the checks of base and the core deny, by rules on tokens stricter
// than rustc and rustdoc: `include` in `include!`, a `use`, a `macro_rules!` or the arguments of a
// macro call; a `#[path]` out of `src` or to a file that is not `.rs`; a doc form that can hold a
// doc test, also in the unit tests; and, in a rule of a macro, a `#` or a `!` that a metavariable
// can join to what the rule gets, a repetition whose separator is several tokens (`=>`, `::`, a
// lifetime), which these rules do not read, and a `macro_rules!` inside a rule. […]
// `include_str!` and `include_bytes!` stay."
#[test]
fn the_limitations_of_adr_0049_hold() {
    let plants = [
        "include!(\"x.rs\");\n",
        "use std::include;\n",
        "macro_rules! m { () => { include!(\"x.rs\") } }\n",
        "m!(include);\n",
        "#[path = \"/abs/x.rs\"]\nmod x;\n",
        "#[path = \"x.txt\"]\nmod x;\n",
        "/// ```\n/// x\n/// ```\nfn a() {}\n",
        "macro_rules! m { ($h:tt $t:literal) => { $h [doc = $t] fn a() {} } }\n",
        "macro_rules! m { ($i:ident, $b:tt) => { $i $b (\"x.rs\"); } }\n",
        "macro_rules! m { ($n:ident) => { macro_rules! $n { () => {} } } }\n",
        "macro_rules! m { ($h:tt $($t:literal)=>*) => { $h $([doc = $t])=>* fn a() {} } }\n",
        "macro_rules! m { ($h:tt $($d:tt)::*) => { $h $($d)::* fn a() {} } }\n",
        "macro_rules! m { ($h:tt $($t:literal)'a*) => { $h $([doc = $t])'a* fn a() {} } }\n",
    ];
    assert_eq!(passed(&plants), Vec::<&str>::new());
    let legal = [
        "const K: &str = include_str!(\"x.toml\");\n",
        "const B: &[u8] = include_bytes!(\"x.bin\");\n",
    ];
    assert_eq!(refused(&legal), []);
}
