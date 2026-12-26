//! The tests of the common macros of the standard library in the graph (issue #251) on small
//! fixtures: the same read, call or name inside a macro and outside it gives the same items.

use super::returns_tests::family;
use super::tea_root_tests::{a_to_b, routed};
use super::{EdgeKind, edges_of, fixture};

/// A holder of a selection of `text`, and the selection with a field and a method.
const TEXT: &str = "pub struct Holder { pub sel: Selection }\n\
                    pub struct Selection { pub region: usize }\n\
                    impl Selection { pub fn at(&self, n: usize) -> usize { n } }\n\
                    pub fn width(n: usize) -> usize { n }\n";

/// A command of `core::a` that carries a selection of `text`.
const CMD: &str = "pub enum Cmd { Read(crate::text::Selection), Other }\n";

/// The reads of a graph where `runtime` binds `expr` in a function with a holder `h`.
fn reads_of(expr: &str) -> Vec<String> {
    let runtime = format!(
        "pub fn f(h: crate::text::Holder, ask: crate::core::a::Cmd) {{\nlet _ = {expr}; }}\n"
    );
    let graph = fixture(&[("core::a", CMD), ("text", TEXT), ("runtime", &runtime)]);
    edges_of(&graph, EdgeKind::Reads)
}

/// The forms of the macros that take `h.sel.region` and `h.sel.at(1)` as expressions.
fn forms() -> Vec<String> {
    let mut forms: Vec<String> = [
        "vec![h.sel.region, h.sel.at(1)]",
        "vec![h.sel.region; h.sel.at(1)]",
        "std::format!(\"{n} {}\", h.sel.at(1), n = h.sel.region)",
        "write!(h.sel.at(1), \"{}\", h.sel.region)",
        "writeln!(h.sel.at(1), \"{}\", h.sel.region)",
        "assert!(h.sel.region > h.sel.at(1))",
        "assert!(h.sel.region > 0, \"{}\", h.sel.at(1))",
        "debug_assert!(h.sel.region > 0, \"{x}\", x = h.sel.at(1))",
        "assert_eq!(h.sel.region, h.sel.at(1))",
        "assert_ne!(h.sel.region, 0, \"{}\", h.sel.at(1))",
        "debug_assert_eq!(h.sel.region, h.sel.at(1))",
        "debug_assert_ne!(h.sel.region, h.sel.at(1), \"no\")",
        "dbg!(h.sel.region, h.sel.at(1))",
        "matches!(h.sel.region, 0 if h.sel.at(1) > 0)",
        "assert!(matches!(h.sel.at(1), 0) || vec![h.sel.region].is_empty())",
    ]
    .map(ToString::to_string)
    .into();
    let format = [
        "format",
        "format_args",
        "print",
        "println",
        "eprint",
        "eprintln",
        "panic",
        "unreachable",
        "todo",
        "unimplemented",
    ];
    let format = format.map(|name| format!("{name}!(\"{{}} {{}}\", h.sel.region, h.sel.at(1))"));
    forms.extend(format);
    forms
}

// COMP-2 (issue #251): a field read and a method call inside a common macro of std read as the
// same read outside it: `vec!` in both forms, the format family without its format string and
// the names of its named arguments, the destination of `write!`, the condition and the values of
// the asserts, `dbg!`, the value and the guard of `matches!`, and a macro inside a macro.
#[test]
fn a_read_inside_a_macro_of_std_is_the_read_outside_it() {
    let outside = reads_of("(h.sel.region, h.sel.at(1))");
    let read = [
        "runtime::fn → text::Holder.sel",
        "runtime::fn → text::Selection.at",
        "runtime::fn → text::Selection.region",
    ];
    assert_eq!(outside, read);
    let differ: Vec<(String, Vec<String>)> = forms()
        .into_iter()
        .map(|form| {
            let found = reads_of(&form);
            (form, found)
        })
        .filter(|(_, found)| *found != outside)
        .collect();
    assert!(differ.is_empty(), "{differ:#?}");
}

// COMP-2 (issue #251): the pattern of `matches!` binds its names for its guard, as the pattern
// of a `match` arm does: a read through a name that it binds by a known variant reads the type
// of the field of the variant.
#[test]
fn the_pattern_of_matches_binds_as_an_arm_does() {
    let outside =
        reads_of("match ask { crate::core::a::Cmd::Read(s) if s.region > 0 => true, _ => false }");
    assert_eq!(outside, ["runtime::fn → text::Selection.region"]);
    let inside = reads_of("matches!(ask, crate::core::a::Cmd::Read(s) if s.region > 0)");
    assert_eq!(inside, outside);
}

/// The uses of a graph where `runtime` binds `expr` in a function with a parameter `n`, and has
/// `width` of `text` and `LIMIT` of `keys`.
fn uses_of(expr: &str) -> Vec<String> {
    let runtime = format!(
        "use crate::text::width;\nuse crate::keys::LIMIT;\n\
         pub fn f(n: usize) {{\nlet _ = {expr}; }}\n"
    );
    let keys = "pub const LIMIT: usize = 3;\n";
    let graph = fixture(&[("text", TEXT), ("keys", keys), ("runtime", &runtime)]);
    edges_of(&graph, EdgeKind::Uses)
}

// COMP-2 (issue #251): a call of a function by its name alone and a constant inside a common
// macro of std are a use, as outside it, also a name of the format string (`{LIMIT}`, `{:w$}`,
// `{LIMIT:?}`); a local name, also one that the pattern of `matches!` binds, a named argument, an
// escaped brace (`{{LIMIT}}`, `{{:LIMIT$}}`), a position (`{0}`) and a width by position (`{:1$}`) are none.
#[test]
fn a_name_inside_a_macro_of_std_is_the_name_outside_it() {
    let both = ["runtime::fn → keys::fn", "runtime::fn → text::fn"];
    assert_eq!(uses_of("(n, width(n), LIMIT)"), both);
    let forms = [
        "format!(\"{} {}\", width(n), LIMIT)",
        "format!(\"{n} {LIMIT} {}\", width(n))",
        "format!(\"{:>LIMIT$}\", width(n))",
        "format!(\"{:>w$} {w}\", width(n), w = LIMIT)",
        "assert!(width(n) > LIMIT)",
        "vec![width(n), LIMIT]",
    ];
    for form in forms {
        assert_eq!(uses_of(form), both, "{form}");
    }
    let text = ["runtime::fn → text::fn"];
    for form in [
        "format!(\"{{LIMIT}} {0} {:1$}\", width(n), n)",
        "format!(\"{{{{LIMIT}}}} {}\", width(n))",
        "format!(\"{{:LIMIT$}} {}\", width(n))",
    ] {
        assert_eq!(uses_of(form), text, "{form}");
    }
    assert_eq!(uses_of("format!(\"{LIMIT:?} {}\", width(n))"), both);
    let named = uses_of("format!(\"{LIMIT}\", LIMIT = width(n))");
    assert_eq!(named, ["runtime::fn → text::fn"], "a named argument");
    let outside = uses_of("match Some(n) { Some(width) if width > LIMIT => true, _ => false }");
    assert_eq!(outside, ["runtime::fn → keys::fn"]);
    let inside = uses_of("matches!(Some(n), Some(width) if width > LIMIT)");
    assert_eq!(inside, outside);
}

// COMP-1 (issue #251): a field of `self` and a call of a method of `self` inside a common macro
// of std link the methods for LCOM4, as outside it.
#[test]
fn a_field_of_self_inside_a_macro_links_the_methods() {
    let split = |y: &str, z: &str| {
        let code = format!(
            "pub struct One {{ a: u8, b: u8 }}\nimpl One {{ fn x(&self) -> u8 {{ self.a }} \
             fn y(&self) {{ {y}; }} fn z(&self) {{ {z}; }} }}\n"
        );
        fixture(&[("core::one", &code)]).split
    };
    let outside = split("let _ = self.b", "let _ = (self.x() > 0, self.b)");
    assert!(outside.is_empty(), "{outside:?}");
    let inside = split(
        "let _ = vec![self.b]",
        "assert!(self.x() > 0, \"{}\", self.b)",
    );
    assert!(inside.is_empty(), "{inside:?}");
}

// COMP-2, COMP-7 (issue #251): an assignment inside a common macro of std changes a name, as
// outside it: a loop that assigns the name inside an `assert!` after a read on its value forgets
// that the name holds the view of the child, and the read counts.
#[test]
fn an_assignment_inside_a_macro_changes_a_name() {
    let read = "core::app::App → core::b::Shown (reads)".to_string();
    let code = |assign: &str| {
        format!(
            "impl App {{ pub fn g(&mut self) -> bool {{\n\
             let mut s = self.b.view(); let mut n = false;\n\
             for _ in 0..2 {{ n = s.lit; {assign}; }} n }} }}\n"
        )
    };
    let outside = family("core::app", &code("s = self.b.take()")).0;
    assert!(outside.contains(&read), "{outside:?}");
    let inside = family("core::app", &code("assert!({ s = self.b.take(); true })")).0;
    assert!(inside.contains(&read), "{inside:?}");
}

// COMP-8 (issue #301, issue #251): a message to a sibling inside a common macro of std, in an arm
// of the root on an out-message, is an edge through the root, as outside it; so is an `if` whose
// condition calls the `update` of a child inside `matches!`, as an `if let` on it is.
#[test]
fn a_route_inside_a_macro_in_the_root_is_an_edge() {
    let route = |body: &str| {
        format!(
            "pub fn route(app: &mut App, out: crate::core::a::Out) {{\nmatch out {{\n\
             crate::core::a::Out::Done => {{ {body} }}\n_ => {{}} }} }}\n"
        )
    };
    assert_eq!(routed(&route("let _ = crate::core::b::Msg::Go;")), a_to_b());
    assert_eq!(
        routed(&route("let _ = vec![crate::core::b::Msg::Go];")),
        a_to_b()
    );
    let decide = |cond: &str| {
        let route = format!("pub fn route(app: &mut App) {{\nif {cond} {{\napp.b.put(); }} }}\n");
        routed(&route)
    };
    let outside = decide("let Some(_) = app.a.update(crate::core::a::Msg::Go).pop()");
    assert_eq!(outside, ["src/core/app.rs:5 core/a → core/b"]);
    let inside = decide("matches!(app.a.update(crate::core::a::Msg::Go).pop(), Some(_))");
    assert_eq!(inside, outside);
}

// COMP-2 (issue #251): a macro of the program or of another crate, and tokens of a macro of std
// that do not parse as the macro takes them, give no read: the graph does not expand them.
#[test]
fn a_macro_out_of_scope_gives_no_read() {
    let none = Vec::<String>::new();
    for form in [
        "mine!(h.sel.region)",
        "other::vec![h.sel.region]",
        "vec![h.sel.region,, 1]",
        "matches!(h.sel.region)",
    ] {
        assert_eq!(reads_of(form), none, "{form}");
    }
}
