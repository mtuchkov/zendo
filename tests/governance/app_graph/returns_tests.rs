//! The tests of the values of the calls (issue #254, second shape) on small fixtures: the value of
//! a method call or of a call of a free function of the program has the type that the method or
//! the function gives, so a field read or a method call on it reads that type, as through a field
//! chain; the graph does not guess a type through a generic, a trait or an associated type.

use super::tea_tests::{APP, pairs_of, tree};
use super::{EdgeKind, edges_of, fixture};

/// The types of `core::a` that a chain of calls goes through: `seen` gives a `Reader`, its page a
/// `Page`, and its scroll a `Scroll`.
const READER: &str = "pub struct Reader { pub top: usize }\n\
                      pub struct Page { pub n: usize }\n\
                      pub struct Scroll { pub top: usize }\n\
                      pub fn seen(n: usize) -> Reader { todo!() }\n\
                      pub fn many(n: usize) -> Vec<Reader> { todo!() }\n\
                      impl Reader { pub fn page(&self) -> &Page { todo!() } \
                      pub fn again(&mut self) -> &mut Self { self } }\n\
                      impl Page { pub fn scroll(&self) -> Scroll { todo!() } \
                      pub fn maybe(&self) -> Option<Scroll> { None } }\n\
                      impl Scroll { pub fn line(&self) -> usize { self.top } }\n";

/// The reads of a graph where `runtime` holds `code`, beside `READER` in `core::a`.
fn reads_of(code: &str) -> Vec<String> {
    let graph = fixture(&[("core::a", READER), ("runtime", code)]);
    edges_of(&graph, EdgeKind::Reads)
}

// COMP-2 (issue #254, decision of 2026-12-18): the value of a method call has the type that the
// method gives when the graph knows the type of the receiver and the method is in an `impl` of
// that type: a field read or a method call on it reads that type, through `&`, `&mut` and
// `Self`, also at the end of a chain of three calls. A call on a parameter that is no model of
// another component reads nothing itself, as before.
#[test]
fn the_value_of_a_method_call_has_the_type_that_the_method_gives() {
    let code = "pub fn f(r: &mut crate::core::a::Reader) -> usize {\n\
                r.page().scroll().line() + r.page().n + r.again().top }\n";
    assert_eq!(
        reads_of(code),
        [
            "runtime::fn → core::a::Page.n",
            "runtime::fn → core::a::Page.scroll",
            "runtime::fn → core::a::Reader.top",
            "runtime::fn → core::a::Scroll.line",
        ]
    );
}

// COMP-2 (issue #254, decision of 2026-12-18): the value of a call of a free function of the
// program has the type that the function gives (`seen(pass).view().scroll()`), also through a
// name that a `use` gives the function and through a name that a `let` binds to the value. A
// function that gives a `Vec`, an option or a type of another crate gives no type.
#[test]
fn the_value_of_a_free_function_has_the_type_that_it_gives() {
    let read = [
        "runtime::fn → core::a::Page.n",
        "runtime::fn → core::a::Reader.page",
    ];
    let codes = [
        "pub fn f() -> usize { crate::core::a::seen(1).page().n }\n",
        "use crate::core::a::seen as look;\npub fn f() -> usize { look(1).page().n }\n",
        "use crate::core::a::seen;\npub fn f() -> usize { let r = seen(1); r.page().n }\n",
    ];
    for code in codes {
        assert_eq!(reads_of(code), read, "{code}");
    }
    let none =
        "pub fn f() -> usize { crate::core::a::many(1)[0].top + crate::core::a::many(1).len() }\n";
    assert_eq!(reads_of(none), Vec::<String>::new());
}

/// Methods whose value has no type that the graph can know: a name that two blocks give
/// different types, a type parameter of the block or of the method, an associated type, an
/// option, a default method of a trait, a method of the unit tests, and a generic function.
const LIMITS: &str = "pub struct Got { pub n: usize }\n\
                      pub struct Two;\n\
                      pub struct Wrap<T>(pub T);\n\
                      pub trait Named { fn get(&self) -> usize; fn name(&self) -> Got { todo!() } }\n\
                      impl Two { pub fn get(&self) -> Got { todo!() } \
                      pub fn pick<T>(&self) -> T { todo!() } \
                      pub fn maybe(&self) -> Option<Got> { None } }\n\
                      impl Named for Two { fn get(&self) -> usize { 0 } }\n\
                      impl std::ops::Deref for Two { type Target = Got; \
                      fn deref(&self) -> &Self::Target { todo!() } }\n\
                      #[cfg(test)]\nimpl Two { fn hidden(&self) -> Got { todo!() } }\n\
                      impl<T> Wrap<T> { pub fn inner(&self) -> T { todo!() } \
                      pub fn whole(&self) -> &Self { self } }\n\
                      pub fn any<T>() -> T { todo!() }\n";

// COMP-2 (issue #254): the graph does not guess the type of the value of a call. A method whose
// name two `impl` blocks of the type give different types, a type parameter of the method or of
// its block, an associated type (`Self::Target`), an option, a default method of a trait that the
// type does not override, a method of the unit tests and a generic function give no type: the
// reads on their value give no edge. `Self` of a generic block is the type of the block.
#[test]
fn the_value_of_a_call_has_no_type_that_the_graph_cannot_resolve() {
    let code = "pub fn f(t: &crate::core::a::Two, w: &crate::core::a::Wrap<crate::core::a::Got>) -> usize {\n\
                t.get().n + t.pick::<crate::core::a::Got>().n + t.deref().n + t.maybe().unwrap().n\n\
                + t.name().n + t.hidden().n + w.inner().n + crate::core::a::any::<crate::core::a::Got>().n\n\
                + w.whole().0.n }\n";
    let graph = fixture(&[("core::a", LIMITS), ("runtime", code)]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Reads),
        ["runtime::fn → core::a::Wrap.0"]
    );
}

/// A component `a` whose view gives a `Gesture` with a getter and a public field, whose query
/// `size` gives a number, and whose query `sized` gives a `Size`, a fact of `a`.
const VIEWED: &str = "pub struct A { n: usize }\n\
                      pub enum Msg { Go }\n\
                      pub enum Out { Done }\n\
                      pub struct Gesture { pub sel: usize }\n\
                      impl Gesture { pub fn sel(&self) -> usize { self.sel } }\n\
                      pub struct Size { pub n: usize }\n\
                      impl Size { pub fn twice(&self) -> usize { 2 * self.n } }\n\
                      impl A { pub fn update(&mut self, m: Msg) {} \
                      pub fn view(&self) -> Gesture { todo!() } \
                      pub fn size(&self) -> usize { self.n } \
                      pub fn sized(&self) -> Size { todo!() } }\n";

/// The pairs of `graph_foreign_reads` and of `graph_core_cross_edges` of the tree where `a` is
/// `VIEWED` and the root holds `code` beside `APP`.
fn root_reads(code: &str) -> (Vec<String>, Vec<String>) {
    let app = format!("{APP}{code}");
    let graph = tree(&[("core::a", VIEWED), ("core::app", &app)], &[]);
    let foreign = pairs_of(&graph, "graph_foreign_reads");
    (foreign, pairs_of(&graph, "graph_core_cross_edges"))
}

// COMP-2, COMP-7 (issue #254, decision of 2026-12-18): a parent reads its direct child freely
// only through a view or a query. The call of the view or of the query stays free, and so does a
// read on the fact that a query gives, a method of std or a read of a fact of the child: the
// value of a query has no type for the graph, so the read adds no edge to a type of the program.
#[test]
fn the_call_of_a_view_or_a_query_of_a_child_and_a_fact_stay_free() {
    let codes = [
        "impl App { pub fn g(&self) -> usize { let _ = self.a.view(); self.a.size().pow(2) } }\n",
        "pub fn g(a: &crate::core::a::A) -> usize { let _ = a.view(); a.size().max(1) }\n",
        "impl App { pub fn g(&self) -> usize { let n = self.a.size(); n.min(3) } }\n",
        "impl App { pub fn g(&self) -> usize { self.a.sized().n + self.a.sized().twice() } }\n",
        "impl App { pub fn g(&self) -> usize { let s = self.a.sized(); s.twice() } }\n",
    ];
    for code in codes {
        assert_eq!(root_reads(code), (vec![], vec![]), "{code}");
    }
}

// COMP-2, COMP-7 (issue #254, decision of 2026-12-18): the value that a view of a child gives is
// not free: a getter or a field read on a type of the child that the view gives reads that type,
// as the skill says (`Pointer::view() -> Gesture`, then `.sel()`), also where the view has the
// shape of a query, through a parameter and through a name that a `let` binds to the value. It counts in `graph_foreign_reads` and in
// `graph_core_cross_edges`.
#[test]
fn a_read_on_the_value_of_the_view_of_a_child_counts() {
    let codes = [
        (
            "impl App { pub fn g(&self) -> usize { self.a.view().sel() } }\n",
            "core::app::App",
        ),
        (
            "impl App { pub fn g(&self) -> usize { self.a.view().sel } }\n",
            "core::app::App",
        ),
        (
            "impl App { pub fn g(&self) -> usize { let g = self.a.view(); g.sel() } }\n",
            "core::app::App",
        ),
        (
            "pub fn g(a: &crate::core::a::A) -> usize { a.view().sel() }\n",
            "core::app::fn",
        ),
    ];
    for (code, from) in codes {
        let pair = format!("{from} → core::a::Gesture (reads)");
        let (foreign, cross) = root_reads(code);
        assert_eq!(
            (&foreign[..], &cross[..]),
            (&[pair.clone()][..], &[pair][..]),
            "{code}"
        );
    }
}

// COMP-2 (issue #254, decision of 2026-12-18): a chain of three method calls through the types of
// another component reads each type that it goes through: the sibling `b` reads `Reader`, `Page`
// and `Scroll` of `a` from the value of the free function `seen`.
#[test]
fn a_chain_of_calls_through_the_types_of_another_component_counts() {
    let a = format!("{VIEWED}{READER}");
    let b = "pub struct B;\npub enum Msg { Go }\npub enum Out { Done }\n\
             impl B { pub fn update(&mut self, m: Msg) {} \
             pub fn view(&self) -> crate::view::Ui { todo!() } }\n\
             pub fn top() -> usize { crate::core::a::seen(1).page().scroll().line() }\n";
    let graph = tree(&[("core::a", &a), ("core::b", b)], &[]);
    let mut foreign = pairs_of(&graph, "graph_foreign_reads");
    foreign.sort();
    assert_eq!(
        foreign,
        [
            "core::b::fn → core::a::Page (reads)",
            "core::b::fn → core::a::Reader (reads)",
            "core::b::fn → core::a::Scroll (reads)",
        ]
    );
}
