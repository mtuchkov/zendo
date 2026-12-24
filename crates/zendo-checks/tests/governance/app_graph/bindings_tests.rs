//! The tests of the names that a pattern binds (issue #254, first shape) on small fixtures: a
//! name that a pattern of a known variant or struct binds has the type of its field, so a read
//! through it is an edge `reads`, as the same read through a field chain is.

use super::tea_tests::reads_in;
use super::{EdgeKind, edges_of, fixture};

/// A command of `core::a` that carries a selection of `text`, and the selection with a field and
/// a method.
const A: &str = "pub enum Cmd { Read(crate::text::Selection), Other }\n";
const TEXT: &str = "pub struct Selection { pub region: usize }\n\
                    impl Selection { pub fn at(&self, n: usize) -> usize { n } }\n";

/// The reads of a graph where `runtime` holds `code`, beside `A` and `TEXT`.
fn reads_of(code: &str) -> Vec<String> {
    let graph = fixture(&[("core::a", A), ("text", TEXT), ("runtime", code)]);
    edges_of(&graph, EdgeKind::Reads)
}

// COMP-2, CORE-3 (issue #254, decision of 2026-12-18): a name that a `let`, a `match` arm, an
// `if let` or a `while let` binds by a pattern of a known variant has the type of the field of
// the variant: a field read and a method call through it read that type. The pattern names the
// enum and reads nothing of it.
#[test]
fn a_name_bound_by_a_variant_pattern_has_the_type_of_its_field() {
    let read = [
        "runtime::fn → text::Selection.at",
        "runtime::fn → text::Selection.region",
    ];
    let codes = [
        "pub fn f(ask: crate::core::a::Cmd) -> usize {\n\
         let crate::core::a::Cmd::Read(selection) = ask else { return 0 };\n\
         selection.region + selection.at(1) }\n",
        "use crate::core::a::Cmd;\npub fn f(ask: Cmd) -> usize {\n\
         match ask { Cmd::Read(s) => s.region + s.at(1), Cmd::Other => 0 } }\n",
        "use crate::core::a as a;\npub fn f(ask: a::Cmd) -> usize {\n\
         if let a::Cmd::Read(ref s) = ask { s.region + s.at(1) } else { 0 } }\n",
        "pub fn f(mut asks: Vec<crate::core::a::Cmd>) {\n\
         while let Some(crate::core::a::Cmd::Read(s)) = asks.pop() { s.at(s.region); } }\n",
    ];
    for code in codes {
        assert_eq!(reads_of(code), read, "{code}");
    }
}

// COMP-2 (issue #254): a name is typed only where its pattern binds it: a name of the same
// spelling outside the arm, or bound again by a pattern that the graph cannot type, reads
// nothing.
#[test]
fn a_bound_name_holds_its_type_only_in_its_scope() {
    let codes = [
        "pub fn f(ask: crate::core::a::Cmd, s: Vec<usize>) -> usize {\n\
         match ask { crate::core::a::Cmd::Read(s) => { s.region; } _ => {} }\n\
         s.len() }\n",
        "pub fn f(ask: crate::core::a::Cmd, n: Vec<usize>) -> usize {\n\
         let crate::core::a::Cmd::Read(s) = ask else { return 0 };\n\
         s.region; let s = n; s.len() }\n",
    ];
    for code in codes {
        assert_eq!(
            reads_of(code),
            ["runtime::fn → text::Selection.region"],
            "{code}"
        );
    }
}

// COMP-2 (issue #254, finding 1 and 2 of the critic of a5345282): a name that a pattern binds
// with no type, that a closure takes or that a `for` loop binds hides a bound name and a
// parameter of the same spelling in its scope, and the outer name is back after the scope.
#[test]
fn an_untyped_name_hides_an_outer_name_and_a_parameter() {
    let hidden = [
        "pub fn f(s: crate::text::Selection, o: Option<usize>) -> usize {\n\
         if let Some(s) = o { s.region } else { 0 } }\n",
        "pub fn f(s: crate::text::Selection, o: Option<usize>) -> usize {\n\
         match o { Some(s) => s.region, None => 0 } }\n",
        "pub fn f(s: crate::text::Selection, v: Vec<usize>) -> usize {\n\
         for s in &v { s.region; } v.iter().map(|s| s.region).sum() }\n",
        "pub fn f(ask: crate::core::a::Cmd, v: Vec<usize>) -> usize {\n\
         let crate::core::a::Cmd::Read(s) = ask else { return 0 };\n\
         for s in &v { s.len(); } v.iter().map(|s| s.len()).sum() }\n",
    ];
    for code in hidden {
        assert_eq!(reads_of(code), Vec::<String>::new(), "{code}");
    }
    let back = "pub fn f(s: crate::text::Selection, o: Option<usize>) -> usize {\n\
                if let Some(s) = o { s; } for s in 0..1 { s; } s.region }\n";
    assert_eq!(reads_of(back), ["runtime::fn → text::Selection.region"]);
    let foreign = "pub fn f(b: &mut crate::core::b::B, o: Option<usize>) -> bool {\n\
                   match o { Some(b) => b.set(), None => false } }\n";
    let (foreign, _) = reads_in(&[("core::app", foreign)]);
    assert_eq!(foreign, Vec::<String>::new(), "a model of a parameter");
}

// COMP-2 (issue #254, finding N1 of the critic of 5f73738b): a `let` that binds a name to another
// name, also through `&`, `&mut`, `*` or parentheses, gives it what the graph knows of that name:
// a model of another component that a parameter holds still reads. A `let` of a struct expression
// gives the name its struct, as a parameter of that type does: a field read reads it, a method
// call does not, but on a model of another component. A type annotation changes neither, and a
// tuple takes the type behind `*` of a bound name.
#[test]
fn a_name_bound_to_a_known_name_keeps_its_type() {
    let read = ["core::app::fn → core::b::B (reads)"];
    let aliases = [
        "pub fn f(b: &mut crate::core::b::B) -> bool { let b = &mut *b; b.set() }\n",
        "pub fn f(b: &mut crate::core::b::B) -> bool { let b = b; b.set() }\n",
        "pub fn f(b: &mut crate::core::b::B) -> bool { let c = (b); c.set() }\n",
        "pub fn f(b: &mut crate::core::b::B) -> bool {\n\
         let b: &mut crate::core::b::B = &mut *b; b.set() }\n",
        "pub fn f(b: &mut crate::core::b::B) -> bool {\n\
         let mut b = crate::core::b::B { ..*b }; b.set() }\n",
    ];
    for code in aliases {
        let (foreign, _) = reads_in(&[("core::app", code)]);
        assert_eq!(foreign, read, "{code}");
    }
    let codes = [
        "pub fn f(s: crate::text::Selection) -> usize { let t = &s; t.region + t.at(1) }\n",
        "pub fn f(s: crate::text::Selection) -> usize {\n\
         let s = &crate::text::Selection { ..s }; s.region + s.at(1) }\n",
        "pub fn f(s: &crate::text::Selection) -> usize {\n\
         let s: &crate::text::Selection = s; s.region + s.at(1) }\n",
        "pub fn f(ask: crate::core::a::Cmd) -> usize {\n\
         let crate::core::a::Cmd::Read(d) = &ask else { return 0 };\n\
         let (s, _) = (*d, 0); s.region }\n",
    ];
    for code in codes {
        assert_eq!(
            reads_of(code),
            ["runtime::fn → text::Selection.region"],
            "{code}"
        );
    }
}

// COMP-2 (issue #254, finding F1 of the critic of 7425d368): a name that a `let` binds under a
// type annotation holds the annotated type, also where a deref coercion gives it a value of
// another type: a field read reads the annotated type, as through a parameter of that type, and a
// method call reads a model of another component. An annotation of the type of the value keeps
// what the graph knows of the value, and so does an inferred type (`_`, `&_`); an annotation that
// names no type of the code hides the name. A closure parameter under a type annotation holds its
// type in the same way. A pattern that is no bare name under an annotation binds no type.
#[test]
fn an_annotation_gives_the_name_its_type() {
    let reads = |code: &str| {
        let graph = fixture(&[("core::a", A), ("text", FAR), ("runtime", code)]);
        edges_of(&graph, EdgeKind::Reads)
    };
    let cases = [
        (
            "pub fn f(s: &crate::text::Selection) -> usize {\n\
             let c: &crate::text::Far = s; c.region }\n",
            vec!["runtime::fn → text::Far.region"],
        ),
        (
            "pub fn f(ask: crate::core::a::Cmd) -> usize {\n\
             let crate::core::a::Cmd::Read(s) = ask else { return 0 };\n\
             let c: &crate::text::Far = &s; c.region }\n",
            vec!["runtime::fn → text::Far.region"],
        ),
        (
            "pub fn f(s: &crate::text::Selection) -> usize {\n\
             let c: &crate::text::Selection = s; c.region }\n",
            vec!["runtime::fn → text::Selection.region"],
        ),
        (
            "pub fn f(s: &crate::text::Selection) -> usize {\n\
             let c: &dyn std::any::Any = s; c.region }\n",
            vec![],
        ),
        (
            "pub fn f(v: Vec<crate::text::Far>) -> usize {\n\
             v.iter().map(|f: &crate::text::Far| f.region).sum() }\n",
            vec!["runtime::fn → text::Far.region"],
        ),
        (
            "pub fn f(ask: crate::core::a::Cmd) -> usize {\n\
             let crate::core::a::Cmd::Read(s) = ask else { return 0 };\n\
             let c: &crate::text::Selection = &s; c.at(1) }\n",
            vec!["runtime::fn → text::Selection.at"],
        ),
        (
            "pub fn f(s: &crate::text::Selection) -> usize { let c: &_ = &s; c.region }\n",
            vec!["runtime::fn → text::Selection.region"],
        ),
        (
            "pub fn f(ask: crate::core::a::Cmd) -> usize {\n\
             let crate::core::a::Cmd::Read(s) = ask else { return 0 };\n\
             let (c, _): (&crate::text::Far, u8) = (&s, 0); c.region }\n",
            vec![],
        ),
    ];
    for (code, read) in cases {
        assert_eq!(reads(code), read, "{code}");
    }
    let models = [
        "pub fn f() -> bool { let b: &mut crate::core::b::B = todo!(); b.set() }\n",
        "pub fn f(b: &mut crate::core::b::B) -> bool { let c: &mut _ = b; c.set() }\n",
    ];
    for model in models {
        let (foreign, _) = reads_in(&[("core::app", model)]);
        assert_eq!(foreign, ["core::app::fn → core::b::B (reads)"], "{model}");
    }
}

/// A command and a wrapper of `core::a`, with a selection and a look-alike of `text`.
const WRAP: &str = "pub enum Cmd { Read(crate::text::Selection), Other }\n\
                    impl Cmd { pub fn size(&self) -> usize { 0 } }\n\
                    pub enum Wrap { In(Cmd), Also(crate::text::Selection), \
                    Far(crate::text::Far), Pair(usize, crate::text::Selection) }\n";
const FAR: &str =
    "pub struct Selection { pub region: usize }\npub struct Far { pub region: usize }\n";

// COMP-2 (issue #254, finding 9 of the critic of a5345282): a name of `x @ pat` has the type of
// the place of the pattern; a name of an or-pattern has a type when its cases agree; `(x, .., y)`
// takes the places of a tuple of a known length from both ends; a match guard sees the names of
// its arm.
#[test]
fn subpatterns_or_patterns_rests_and_guards_type_their_names() {
    let reads = |code: &str| {
        let graph = fixture(&[("core::a", WRAP), ("text", FAR), ("runtime", code)]);
        edges_of(&graph, EdgeKind::Reads)
    };
    let cases = [
        (
            "use crate::core::a::{Cmd, Wrap};\npub fn f(w: Wrap) -> usize {\n\
             match w { Wrap::In(c @ Cmd::Read(s)) => c.size() + s.region, _ => 0 } }\n",
            vec![
                "runtime::fn → core::a::Cmd.size",
                "runtime::fn → text::Selection.region",
            ],
        ),
        (
            "use crate::core::a::{Cmd, Wrap};\npub fn f(w: Wrap) -> usize {\n\
             match w { Wrap::In(Cmd::Read(s)) | Wrap::Also(s) => s.region, _ => 0 } }\n",
            vec!["runtime::fn → text::Selection.region"],
        ),
        (
            "use crate::core::a::Wrap;\npub fn f(w: Wrap) -> usize {\n\
             match w { Wrap::Also(s) | Wrap::Far(s) => s.region, _ => 0 } }\n",
            vec![],
        ),
        (
            "use crate::core::a::Wrap;\npub fn f(w: Wrap) -> usize {\n\
             let (first, .., last) = match w { Wrap::Pair(n, s) => (n, 0, s), _ => return 0 };\n\
             first + last.region }\n",
            vec!["runtime::fn → text::Selection.region"],
        ),
        (
            "use crate::core::a::Wrap;\npub fn f(w: Wrap) -> usize {\n\
             match w { Wrap::Also(s) if s.region > 0 => 1, _ => 0 } }\n",
            vec!["runtime::fn → text::Selection.region"],
        ),
    ];
    for (code, read) in cases {
        assert_eq!(reads(code), read, "{code}");
    }
}

// COMP-2, CORE-3 (issue #254, comment on `src/runtime/agent/perform_board.rs`): a struct pattern
// takes the fields of the struct: each field that it binds is a read of the struct, as `x.field`
// is, and the name that it binds has the type of the field; a field that it matches with `_` is no
// read. A tuple struct pattern reads its fields by their number. A closure parameter and the
// pattern of a `for` loop read and type the same way.
#[test]
fn a_struct_pattern_reads_its_fields_and_types_its_names() {
    let b = "pub struct Ask { pub dir: crate::text::Selection, pub ticket: u64, pub n: u8 }\n\
             pub struct Pair(pub crate::text::Selection, pub u64);\n";
    let runtime = "use crate::core::b::{Ask, Pair};\n\
                   pub fn f(ask: Ask, pair: Pair) -> usize {\n\
                   let Ask { dir, ticket: t, n: _, .. } = ask;\n\
                   let Pair(s, _) = pair;\n\
                   dir.region + s.at(1) }\n";
    let graph = fixture(&[("core::b", b), ("text", TEXT), ("runtime", runtime)]);
    let read = [
        "runtime::fn → core::b::Ask.dir",
        "runtime::fn → core::b::Ask.ticket",
        "runtime::fn → core::b::Pair.0",
        "runtime::fn → text::Selection.at",
        "runtime::fn → text::Selection.region",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), read);
    let looped = "use crate::core::b::{Ask, Pair};\n\
                  pub fn f(asks: Vec<Ask>, pairs: Vec<Pair>) -> usize {\n\
                  for Pair(s, _) in pairs { s.at(1); }\n\
                  asks.into_iter().map(|Ask { dir, .. }| dir.region).sum() }\n";
    let graph = fixture(&[("core::b", b), ("text", TEXT), ("runtime", looped)]);
    let read = [
        "runtime::fn → core::b::Ask.dir",
        "runtime::fn → core::b::Pair.0",
        "runtime::fn → text::Selection.at",
        "runtime::fn → text::Selection.region",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), read);
}

/// The command of `core::a` that carries a target of keys or a question, the target with a pane
/// and an action, and the pane of `keys` with a method.
const REKEY: &str = "pub enum Cmd { Write { target: KeyTarget, word: u8 }, Ask { n: u8 }, \
                     Other(crate::keys::Pane, u8) }\n\
                     pub struct KeyTarget { pub pane: crate::keys::Pane, pub action: u8 }\n";
const KEYS: &str = "pub struct Pane;\nimpl Pane { pub fn name(&self) -> u8 { 0 } }\n";

// COMP-2, CORE-3 (issue #254, comment on `src/runtime/platform/perform.rs`): a tuple of names bound
// from a `match` whose arms give tuples of names that the arms bind has, at each place, the type
// that every arm that gives a value agrees on; an arm that returns gives none. A place where two
// arms give different types has no type.
#[test]
fn a_tuple_bound_from_a_match_takes_the_types_of_its_arms() {
    let runtime = "use crate::core::a::Cmd;\npub fn f(ask: Cmd) -> u8 {\n\
                   let (target, word) = match ask {\n\
                   Cmd::Write { target, word } => (target, word),\n\
                   Cmd::Ask { n } => return n,\n\
                   Cmd::Other(..) => panic!(\"no\"), };\n\
                   target.pane.name() + target.action + word }\n";
    let graph = fixture(&[("core::a", REKEY), ("keys", KEYS), ("runtime", runtime)]);
    let read = [
        "runtime::fn → core::a::KeyTarget.action",
        "runtime::fn → core::a::KeyTarget.pane",
        "runtime::fn → keys::Pane.name",
    ];
    assert_eq!(edges_of(&graph, EdgeKind::Reads), read);
    let mixed = "use crate::core::a::Cmd;\npub fn f(ask: Cmd) -> u8 {\n\
                 let (target, word) = match ask {\n\
                 Cmd::Write { target, word } => (target, word),\n\
                 Cmd::Other(pane, word) => (pane, word),\n\
                 Cmd::Ask { n } => return n, };\n\
                 target.action + word }\n";
    let graph = fixture(&[("core::a", REKEY), ("keys", KEYS), ("runtime", mixed)]);
    assert_eq!(edges_of(&graph, EdgeKind::Reads), Vec::<String>::new());
}

// COMP-2, CORE-3 (issue #210, `rekey` of `src/runtime/machine/perform_settings.rs`): an arm that returns
// in a block, as rustfmt writes `=> { return n; }`, gives no value, as the same arm with no block
// does: the tuple that the `match` binds keeps the types of the other arms, and the reads through
// its names are the same in both forms.
#[test]
fn an_arm_that_returns_in_a_block_gives_no_value() {
    let read = [
        "runtime::fn → core::a::KeyTarget.action",
        "runtime::fn → core::a::KeyTarget.pane",
        "runtime::fn → keys::Pane.name",
    ];
    for (ask, other) in [
        ("{ return n; }", "panic!(\"no\")"),
        ("{ return n }", "{ panic!(\"no\"); }"),
        ("{ let m = n; return m; }", "{ panic!(\"no\") }"),
    ] {
        let runtime = format!(
            "use crate::core::a::Cmd;\npub fn f(ask: Cmd) -> u8 {{\n\
             let (target, word) = match ask {{\n\
             Cmd::Write {{ target, word }} => (target, word),\n\
             Cmd::Ask {{ n }} => {ask},\n\
             Cmd::Other(..) => {other}, }};\n\
             target.pane.name() + target.action + word }}\n"
        );
        let graph = fixture(&[("core::a", REKEY), ("keys", KEYS), ("runtime", &runtime)]);
        assert_eq!(edges_of(&graph, EdgeKind::Reads), read, "{ask} and {other}");
    }
}

// Issue #210: the same in a loop, where an arm leaves with `break` or `continue` in a block,
// or with a macro that never returns as the statement of a block.
#[test]
fn an_arm_that_breaks_or_continues_in_a_block_gives_no_value() {
    let read = [
        "runtime::fn → core::a::KeyTarget.action",
        "runtime::fn → core::a::KeyTarget.pane",
        "runtime::fn → keys::Pane.name",
    ];
    for (ask, other) in [
        ("{ break; }", "{ continue; }"),
        ("{ let _m = n; break; }", "{ unreachable!(); }"),
        ("{ continue }", "{ todo!() }"),
    ] {
        let runtime = format!(
            "use crate::core::a::Cmd;\npub fn f(asks: Vec<Cmd>) -> u8 {{\n\
             let mut sum = 0;\n\
             for ask in asks {{\n\
             let (target, word) = match ask {{\n\
             Cmd::Write {{ target, word }} => (target, word),\n\
             Cmd::Ask {{ n }} => {ask},\n\
             Cmd::Other(..) => {other}, }};\n\
             sum += target.pane.name() + target.action + word; }}\n\
             sum }}\n"
        );
        let graph = fixture(&[("core::a", REKEY), ("keys", KEYS), ("runtime", &runtime)]);
        assert_eq!(edges_of(&graph, EdgeKind::Reads), read, "{ask} and {other}");
    }
}

// COMP-2, COMP-5, COMP-7 (issue #254, decision of 2026-12-18): what stays free stays free. A
// component that matches a payload of its own `Msg` reads its own type; a parent that matches a
// variant of an enum of its child, also with fields, reads nothing of the enum; a parent that
// reads its direct child through a query, where a pattern binds the child, adds no pair. A read
// of a public field of the child through the bound name still counts.
#[test]
fn a_pattern_keeps_the_free_reads_free() {
    let none = (vec![], vec![]);
    let own = "pub struct Inner { pub count: usize }\npub enum Note { Go(Inner) }\n\
               impl A { pub fn note(&mut self, m: Note) -> usize { match m { Note::Go(i) => i.count } } }\n";
    assert_eq!(reads_in(&[("core::a", own)]), none, "its own payload");
    let said = "pub enum Said { Moved(usize), Held { at: usize } }\n";
    let root = "pub fn back(s: crate::core::a::Said) -> usize {\n\
                match s { crate::core::a::Said::Moved(n) => n, crate::core::a::Said::Held { at } => at } }\n";
    let (foreign, _) = reads_in(&[("core::a", said), ("core::app", root)]);
    assert_eq!(foreign, Vec::<String>::new(), "a variant of the child");
    let pick = "pub enum Pick { B(crate::core::b::B), No }\n\
                pub fn ready(p: Pick) -> bool { match p { Pick::B(b) => b.ready(), Pick::No => false } }\n";
    assert_eq!(
        reads_in(&[("core::app", pick)]),
        none,
        "a query of the child"
    );
    let field = "pub enum Pick { B(crate::core::b::B), No }\n\
                 pub fn n(p: Pick) -> usize { if let Pick::B(b) = p { b.n } else { 0 } }\n";
    let (foreign, _) = reads_in(&[("core::app", field)]);
    assert_eq!(
        foreign,
        ["core::app::fn → core::b::B (reads)"],
        "a public field"
    );
}
