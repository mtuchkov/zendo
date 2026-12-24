//! The tests of the values of the calls (issue #254, second shape) on small fixtures: the value of
//! a method call or of a call of a free function of the program has the type that the method or
//! the function gives, so a field read or a method call on it reads that type, as through a field
//! chain; the graph does not guess a type through a generic, a trait or an associated type.

use super::tea_tests::{APP, pairs_of, reads_in, tree};
use super::{EdgeKind, edges_of, fixture};

/// The types of `core::a` that a chain of calls goes through: `seen` gives a `Reader`, its page a
/// `Page`, and its scroll a `Scroll`.
const READER: &str = "pub struct Reader { pub top: usize }\n\
                      pub struct Page { pub n: usize }\n\
                      pub struct Scroll { pub top: usize }\n\
                      pub fn seen(n: usize) -> Reader { todo!() }\n\
                      pub fn many(n: usize) -> Vec<Reader> { todo!() }\n\
                      impl Reader { pub fn page(&self) -> &Page { todo!() } \
                      pub fn again(&mut self) -> &mut Self { self } \
                      pub fn boxed(&self) -> Box<Page> { todo!() } \
                      pub fn shared(&self) -> std::rc::Rc<Page> { todo!() } \
                      pub fn sent(&self) -> std::sync::Arc<Scroll> { todo!() } }\n\
                      impl Page { pub fn scroll(&self) -> Scroll { todo!() } \
                      pub fn again(&self) -> Scroll { todo!() } \
                      pub fn maybe(&self) -> Option<Scroll> { None } }\n\
                      pub trait Turn { fn turn(&self) -> Reader; }\n\
                      impl Turn for Scroll { fn turn(&self) -> Reader { todo!() } }\n\
                      impl Scroll { pub fn line(&self) -> usize { self.top } }\n";

/// The reads of a graph where `runtime` holds `code`, beside `READER` in `core::a`.
fn reads_of(code: &str) -> Vec<String> {
    let graph = fixture(&[("core::a", READER), ("runtime", code)]);
    edges_of(&graph, EdgeKind::Reads)
}

// COMP-2 (issue #254, decision of 2026-12-18): the value of a method call has the type that the
// method gives when the graph knows the type of the receiver and the method is in an `impl` of
// that type, also of a trait: a field read or a method call on it reads that type, through `&`,
// `&mut`, `Box`, `Rc`, `Arc` and `Self`, also at the end of a chain of three calls. One name of
// two receiver types (`again`) gives the type of the method of each receiver. A call on a
// parameter that is no model of another component reads nothing itself, as before.
#[test]
fn the_value_of_a_method_call_has_the_type_that_the_method_gives() {
    let code = "pub fn f(r: &mut crate::core::a::Reader) -> usize {\n\
                r.page().scroll().line() + r.page().n + r.again().top\n\
                + r.boxed().n + r.shared().again().line() + r.sent().turn().top }\n";
    assert_eq!(
        reads_of(code),
        [
            "runtime::fn → core::a::Page.again",
            "runtime::fn → core::a::Page.n",
            "runtime::fn → core::a::Page.scroll",
            "runtime::fn → core::a::Reader.top",
            "runtime::fn → core::a::Scroll.line",
            "runtime::fn → core::a::Scroll.turn",
        ]
    );
}

// COMP-2 (issue #254, finding 5 of critic round 1): a method call on the value of a call whose
// type is the type of the parameter that the chain starts from is the use of that type, as the
// method call on the parameter: `r.again().page()` reads nothing of `Reader`, as `r.page()`
// does not, also through a name that a `let` binds to such a value (N4 of critic round 2). A field
// read on it reads, as `r.top` does.
#[test]
fn a_method_call_on_a_value_of_the_type_of_its_parameter_reads_nothing() {
    let code = "pub fn f(r: &mut crate::core::a::Reader) -> usize {\n\
                r.again().page().n + r.again().again().top\n\
                + { let q = r.again(); q.page(); q.again().top } }\n";
    assert_eq!(
        reads_of(code),
        [
            "runtime::fn → core::a::Page.n",
            "runtime::fn → core::a::Reader.top"
        ]
    );
    // A name that an assignment gives another value keeps nothing of the first (L2 of round 3),
    // also where the assignment is in a nested scope, or of a tuple or through `*` (R1, R3 of
    // round 4). A name that the nested scope binds again keeps the outer name as it was.
    let assigned = [
        "q = crate::core::a::seen(1);",
        "if true { q = crate::core::a::seen(1); }",
        "{ q = crate::core::a::seen(1); }",
        "loop { q = crate::core::a::seen(1); break; }",
        "match 1 { _ => { q = crate::core::a::seen(1); } }",
        "let mut g = || q = crate::core::a::seen(1); g();",
        "(q, _) = (crate::core::a::seen(1), 1);",
        "let p = &mut q; *p = crate::core::a::seen(1);",
        "[q] = [crate::core::a::seen(1)];",
        "std::mem::replace(&mut q, crate::core::a::seen(1));",
    ];
    for code in assigned {
        let code = format!(
            "pub fn f(r: &mut crate::core::a::Reader) -> usize {{\n\
             let mut q = r.again(); {code} q.page().n }}\n"
        );
        let read = [
            "runtime::fn → core::a::Page.n",
            "runtime::fn → core::a::Reader.page",
        ];
        assert_eq!(reads_of(&code), read, "{code}");
    }
    // A loop or a closure that assigns the name later reads the new value on its next run (N3 of
    // round 5).
    let later = [
        "for _ in 0..2 { q.page(); q = crate::core::a::seen(1); }",
        "let mut g = || { q.page(); q = crate::core::a::seen(1); }; g();",
    ];
    for code in later {
        let code = format!(
            "pub fn f(r: &mut crate::core::a::Reader) -> usize {{\n\
             let mut q = r.again(); {code} 0 }}\n"
        );
        assert_eq!(
            reads_of(&code),
            ["runtime::fn → core::a::Reader.page"],
            "{code}"
        );
    }
    let shadowed = "pub fn f(r: &mut crate::core::a::Reader) -> usize {\n\
                    let mut q = r.again();\n\
                    { let mut q = crate::core::a::seen(1); q = crate::core::a::seen(2); }\n\
                    q.page().n }\n";
    assert_eq!(reads_of(shadowed), ["runtime::fn → core::a::Page.n"]);
}

// COMP-2 (issue #254, R2 and R4 of critic round 4): a function nested in a function, and a method
// of an `impl` block or of a trait declared in a function, is a scope of its own: its parameters
// have their types, and the names of the outer function neither type nor hide its names.
#[test]
fn a_nested_function_has_its_own_names() {
    let read = ["runtime::fn → core::a::Page.n"];
    let typed = "pub fn f() -> usize {\n\
                 fn inner(r: &crate::core::a::Reader) -> usize { r.page().n } 0 }\n";
    assert_eq!(reads_of(typed), read);
    let read = ["runtime::fn → core::a::Reader.top"];
    let nested = [
        "use crate::core::a::seen;\npub fn f(seen: usize) -> usize {\n\
         struct L;\nimpl L { fn g(&self) -> usize { seen(1).top } } seen }\n",
        "use crate::core::a::seen;\npub fn f(seen: usize) -> usize {\n\
         trait T { fn g(&self) -> usize { seen(1).top } } seen }\n",
    ];
    for code in nested {
        assert_eq!(reads_of(code), read, "{code}");
    }
    let foreign = "pub fn f() -> bool {\n\
                   fn inner(b: &mut crate::core::b::B) -> bool { b.set() } false }\n";
    let (foreign, _) = reads_in(&[("core::app", foreign)]);
    assert_eq!(foreign, ["core::app::fn → core::b::B (reads)"]);
}

// COMP-2 (issue #254, finding 3 of critic round 1, N1 of round 2): a call of a name that is
// bound in its scope, a closure or a parameter, gives no type, also where a function of the
// program has that name, also a parameter of a function nested in the function (L1 of critic
// round 3). A name bound only after the call (`let seen = seen(1);`, whose value
// comes before its pattern binds) or in another scope (a closure parameter) does not hide it.
#[test]
fn a_call_of_a_local_name_has_no_type() {
    let codes = [
        "use crate::core::a::seen;\n\
         pub fn f() -> usize { let seen = |n: usize| n; seen(1).top }\n",
        "use crate::core::a::seen;\n\
         pub fn f(seen: &dyn Fn(usize) -> usize) -> usize { seen(1).top }\n",
        "use crate::core::a::seen;\npub fn f() -> usize {\n\
         fn inner(seen: fn(usize) -> crate::core::a::Reader) -> usize { seen(1).top } 0 }\n",
    ];
    for code in codes {
        assert_eq!(reads_of(code), Vec::<String>::new(), "{code}");
    }
    let read = ["runtime::fn → core::a::Reader.top"];
    let later = [
        "use crate::core::a::seen;\npub fn f() -> usize { let seen = seen(1); seen.top }\n",
        "use crate::core::a::seen;\n\
         pub fn f() -> usize { let n = seen(1).top; let g = |seen: usize| seen; n + g(1) }\n",
        "use crate::core::a::seen;\n\
         pub fn f() -> usize { { let seen = 1; } seen(1).top }\n",
    ];
    for code in later {
        assert_eq!(reads_of(code), read, "{code}");
    }
}

// COMP-2 (issue #254, decision of 2026-12-18): the value of a call of a free function of the
// program has the type that the function gives (`seen(pass).reader().scroll()`), also through a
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
/// option, a default method of a trait, a method of the unit tests, a generic function, and two
/// free functions of one name that give different types.
const LIMITS: &str = "pub struct Got { pub n: usize }\n\
                      pub struct Two;\n\
                      pub struct Wrap<T>(pub T);\n\
                      pub trait Named { fn get(&self) -> usize; \
                      fn name(&self) -> Got { todo!() } }\n\
                      impl Two { pub fn get(&self) -> Got { todo!() } \
                      pub fn pick<T>(&self) -> T { todo!() } \
                      pub fn maybe(&self) -> Option<Got> { None } }\n\
                      impl Named for Two { fn get(&self) -> usize { 0 } }\n\
                      impl std::ops::Deref for Two { type Target = Got; \
                      fn deref(&self) -> &Self::Target { todo!() } }\n\
                      #[cfg(test)]\nimpl Two { fn hidden(&self) -> Got { todo!() } }\n\
                      impl<T> Wrap<T> { pub fn inner(&self) -> T { todo!() } \
                      pub fn whole(&self) -> &Self { self } }\n\
                      pub fn any<T>() -> T { todo!() }\n\
                      #[cfg(unix)]\npub fn twin() -> Got { todo!() }\n\
                      #[cfg(not(unix))]\npub fn twin() -> Two { todo!() }\n";

// COMP-2 (issue #254): the graph does not guess the type of the value of a call. A method whose
// name two `impl` blocks of the type give different types, a type parameter of the method or of
// its block, an associated type (`Self::Target`), an option, a default method of a trait that the
// type does not override, a method of the unit tests, a generic function and two free functions
// of one name that give different types give no type: the reads on their value give no edge.
// `Self` of a generic block is the type of the block.
#[test]
fn the_value_of_a_call_has_no_type_that_the_graph_cannot_resolve() {
    let code = "use crate::core::a::{Got, Two, Wrap, any};\n\
                pub fn f(t: &Two, w: &Wrap<Got>) -> usize {\n\
                t.get().n + t.pick::<Got>().n + t.deref().n + t.maybe().unwrap().n\n\
                + t.name().n + t.hidden().n + w.inner().n + any::<Got>().n\n\
                + w.whole().0.n + crate::core::a::twin().n }\n";
    let graph = fixture(&[("core::a", LIMITS), ("runtime", code)]);
    assert_eq!(
        edges_of(&graph, EdgeKind::Reads),
        ["runtime::fn → core::a::Wrap.0"]
    );
}

/// A component `a` whose model holds a `Gesture` and whose view gives a copy of it, whose query
/// `size` gives a number, and whose query `sized` gives a `Size`, a fact of `a`.
const VIEWED: &str = "pub struct A { n: usize, g: Gesture }\n\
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

/// A component `b` that holds the model of `c` and whose view gives `Shown`, plain data of `b`;
/// `take` changes `b` and gives a `Shown`, and `kept` gives a copy of the `Kept` that the other
/// model `B2` of `b` holds.
const SHOWN: &str = "pub struct B { c: crate::core::c::C }\n\
                     pub enum Msg { Go }\n\
                     pub enum Out { Done }\n\
                     pub struct Shown { pub lit: bool }\n\
                     impl Shown { pub fn on(&self) -> bool { self.lit } }\n\
                     impl B { pub fn update(&mut self, m: Msg) {} \
                     pub fn view(&self) -> Shown { todo!() } \
                     pub fn take(&mut self) -> Shown { todo!() } \
                     pub fn kept(&self) -> Kept { todo!() } \
                     pub fn deep(&self) -> Deep { todo!() } \
                     pub fn take_inner(&mut self) -> Inner { todo!() } }\n\
                     pub struct Deep { pub inner: Inner }\n\
                     pub struct Inner { pub x: bool }\n\
                     pub struct Kept { pub k: bool }\n\
                     pub struct B2 { kept: Kept }\n\
                     impl B2 { pub fn update(&mut self, m: Msg) {} }\n";

/// A component `c`, the child of `b`, whose view gives `Lamp`, plain data of `c`.
const LAMP: &str = "pub struct C;\n\
                    pub enum Msg { Go }\n\
                    pub enum Out { Done }\n\
                    pub struct Lamp { pub on: bool }\n\
                    impl C { pub fn update(&mut self, m: Msg) {} \
                    pub fn view(&self) -> Lamp { todo!() } }\n";

/// The pairs of `graph_foreign_reads` and of `graph_core_cross_edges` of the tree where the root
/// holds `a` and `b`, and `b` holds `c`, with `code` added to `module`.
pub(super) fn family(module: &str, code: &str) -> (Vec<String>, Vec<String>) {
    let texts = [
        ("core::app", APP),
        ("core::a", VIEWED),
        ("core::b", SHOWN),
        ("core::c", LAMP),
    ];
    let texts = texts.map(|(m, t)| {
        (
            m,
            if m == module {
                format!("{t}{code}")
            } else {
                t.into()
            },
        )
    });
    let mut changed: Vec<(&str, &str)> = texts.iter().map(|(m, t)| (*m, t.as_str())).collect();
    if !texts.iter().any(|(m, _)| *m == module) {
        changed.push((module, code));
    }
    let graph = tree(&changed, &[]);
    let foreign = pairs_of(&graph, "graph_foreign_reads");
    (foreign, pairs_of(&graph, "graph_core_cross_edges"))
}

// COMP-2, COMP-7 (issue #254, decision of 2026-12-18, finding 1 of critic round 1): a parent reads
// its direct child freely through a view or a query. The call of the view or of the query stays
// free, and so does a read on the value that it gives where the value is plain data of the child
// by the rule of a fact (`facts.rs`): a method of std on a number, a field or a getter of a value
// of the child (`Shown`, `Size`, `Lamp`), also through a parameter and a name that a `let` binds.
#[test]
fn the_view_or_the_query_of_a_child_and_its_plain_value_stay_free() {
    let codes = [
        (
            "core::app",
            "impl App { pub fn g(&self) -> usize {\n\
             let _ = self.a.view(); self.a.size().pow(2) } }\n",
        ),
        (
            "core::app",
            "pub fn g(a: &crate::core::a::A) -> usize { let _ = a.view(); a.size().max(1) }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> usize { let n = self.a.size(); n.min(3) } }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> usize { self.a.sized().n + self.a.sized().twice() } }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> usize { let s = self.a.sized(); s.twice() } }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> bool { self.b.view().lit && self.b.view().on() } }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> bool { let s = self.b.view(); s.on() } }\n",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> bool { let (n, s) = (1, self.b.view()); s.lit } }\n",
        ),
        (
            "core::app",
            "pub fn g(b: &crate::core::b::B) -> bool { b.view().lit }\n",
        ),
        (
            "core::b",
            "impl B { pub fn g(&self) -> bool { self.c.view().on } }\n",
        ),
    ];
    for (module, code) in codes {
        assert_eq!(family(module, code), (vec![], vec![]), "{code}");
    }
    // The value keeps its call through an annotation, an alias, a rest of a tuple (L3 of critic
    // round 3), and in its parts, by a field chain or a pattern (L4); a code that names a type of
    // the child adds a `uses` of it, which is no read.
    let named = [
        "impl App { pub fn g(&self) -> bool {\n\
         let s: crate::core::b::Shown = self.b.view(); s.lit } }\n",
        "impl App { pub fn g(&self) -> bool {\n\
         let s = self.b.view(); let mut n = 0; let m = &mut n; *m = 1; s.lit } }\n",
        "impl App { pub fn g(&self) -> bool { let s = self.b.view(); let t = s; t.lit } }\n",
        "impl App { pub fn g(&self) -> bool { let s = self.b.view(); let s = s; s.lit } }\n",
        "impl App { pub fn g(&self) -> bool { let (.., s) = (self.b.view(),); s.lit } }\n",
        "impl App { pub fn g(&self) -> bool { self.b.deep().inner.x } }\n",
        "impl App { pub fn g(&self) -> bool { let i = &self.b.deep().inner; i.x } }\n",
        "impl App { pub fn g(&self) -> bool {\n\
         let crate::core::b::Deep { inner: crate::core::b::Inner { x } } = self.b.deep(); x } }\n",
    ];
    for code in named {
        let (foreign, _) = family("core::app", code);
        assert_eq!(foreign, Vec::<String>::new(), "{code}");
    }
}

// COMP-2, COMP-7 (issue #254, decision of 2026-12-18, findings 1 and 2 of critic round 1): the
// value that a view gives is free only for the direct parent and only where it is plain data of
// the child. A copy of a type that the model holds (`Pointer::view() -> Gesture`, then `.sel()`)
// counts, also through a parameter and a name that a `let` binds, and so does a copy of a type
// that another model of the child holds (N3 of critic round 2). A read on the value of a view or
// of a query by a grandparent, a sibling or the runtime counts, and so does a read of the parent
// on a plain value of the child that a method that is no view and no query gives (N2). Each counts
// in `graph_foreign_reads`, and between components in `graph_core_cross_edges`.
#[test]
fn a_read_on_the_value_of_a_view_or_a_query_counts_but_for_its_parent() {
    let gesture = [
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
    for (code, from) in gesture {
        let pair = format!("{from} → core::a::Gesture (reads)");
        let (foreign, cross) = family("core::app", code);
        assert_eq!((foreign, cross), (vec![pair.clone()], vec![pair]), "{code}");
    }
    let others = [
        (
            "core::app",
            "pub fn g(c: &crate::core::c::C) -> bool { c.view().on }\n",
            "core::app::fn → core::c::Lamp",
        ),
        (
            "core::a",
            "pub fn g(b: &crate::core::b::B) -> bool { b.view().lit }\n",
            "core::a::fn → core::b::Shown",
        ),
        (
            "core::b",
            "pub fn g(a: &crate::core::a::A) -> usize { a.sized().n }\n",
            "core::b::fn → core::a::Size",
        ),
        (
            "runtime",
            "pub fn g(b: &crate::core::b::B) -> bool { b.view().lit }\n",
            "runtime::fn → core::b::Shown",
        ),
        (
            "core::app",
            "impl App { pub fn g(&mut self) -> bool { self.b.take().lit } }\n",
            "core::app::App → core::b::Shown",
        ),
        (
            "core::app",
            "impl App { pub fn g(&self) -> bool { self.b.kept().k } }\n",
            "core::app::App → core::b::Kept",
        ),
    ];
    for (module, code, pair) in others {
        let (foreign, cross) = family(module, code);
        let read = format!("{pair} (reads)");
        assert!(foreign.contains(&read), "{code}: {foreign:?}");
        let across = module != "runtime";
        assert_eq!(cross.contains(&read), across, "{code}: {cross:?}");
    }
}

// COMP-2, COMP-7 (issue #254, L2 of critic round 3, R1 and R3 of round 4, N2 to N5 of round 5):
// a name that held the value of a view counts where the code may change it: an assignment to it,
// also in a nested scope, a closure or a destructuring assignment of a tuple, an array, a tuple
// struct or a struct, a `&mut` of it (`*p = …`, `mem::replace`), an assignment to a field of it,
// and a loop or a closure that assigns it after the read. An assignment in a nested scope or to
// a tuple forgets the origin also where the new value has the same origin (the wrap-up critic:
// a swap of a tuple, a labeled block with an early exit), so the read counts.
#[test]
fn a_read_on_a_name_that_an_assignment_changed_counts() {
    let assigned = [
        "s = self.b.take();",
        "if true { s = self.b.take(); }",
        "let mut f = || s = self.b.take(); f();",
        "(s, _) = (self.b.take(), 1);",
        "let p = &mut s; *p = self.b.take();",
        "[s] = [self.b.take()];",
        "W(s) = W(self.b.take());",
        "W2 { s: s, .. } = W2 { s: self.b.take() };",
        "std::mem::replace(&mut s, self.b.take());",
        "if true { s = self.b.view(); }",
        "(s, _) = (self.b.view(), 1);",
        "'a: { s = self.b.take(); if true { break 'a; } s = self.b.view(); }",
    ];
    let read = "core::app::App → core::b::Shown (reads)".to_string();
    let later = [
        "let mut n = false; for _ in 0..2 { n = s.lit; s = self.b.take(); } n",
        "let mut f = || { let n = s.lit; s = self.b.take(); n }; f()",
    ];
    let assigned = assigned.iter().map(|code| format!("{code} s.lit"));
    let codes = assigned.chain(later.iter().map(ToString::to_string));
    let mut codes: Vec<String> = codes
        .map(|code| {
            format!(
                "impl App {{ pub fn g(&mut self) -> bool {{\n\
                 let mut s = self.b.view(); {code} }} }}\n"
            )
        })
        .collect();
    codes.push(
        "impl App { pub fn g(&mut self) -> bool {\n\
         let mut s = self.b.take(); let mut t = self.b.view(); (s, t) = (t, s); t.lit } }\n"
            .to_string(),
    );
    let hidden: Vec<&String> = codes
        .iter()
        .filter(|code| !family("core::app", code).0.contains(&read))
        .collect();
    assert!(hidden.is_empty(), "hidden reads: {hidden:#?}");
    let field = "impl App { pub fn g(&mut self) -> bool {\n\
                 let mut d = self.b.deep(); d.inner = self.b.take_inner(); d.inner.x } }\n";
    let (foreign, _) = family("core::app", field);
    let inner = "core::app::App → core::b::Inner (reads)".to_string();
    assert!(foreign.contains(&inner), "{field}: {foreign:?}");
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
