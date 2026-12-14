//! How the check of one arm reads the source: the rules of "What the check must read right" of
//! issue #186, each on a source of its own.

use super::{arms, faults, variants};

const ENUM: &str = "pub enum Msg { A, B(u8), C { path: String, why: Option<String> } }";

/// The functions of the chain of the sources of these tests.
const CHAIN: [&str; 2] = ["on_input", "on_disk"];

/// The faults of the chain whose first function has the body `body`, a `match` on a `Msg`.
fn faults_of(body: &str) -> Vec<String> {
    faults(ENUM, "Msg", &format!("fn on_input(msg: Msg) -> Option<Msg> {{ {body} }} fn on_disk(msg: Msg) -> Option<Msg> {{ Some(msg) }}"), &CHAIN).unwrap()
}

// Issue #186: an arm with several variants counts for each of them, also behind a binding.
#[test]
fn an_arm_with_several_variants_counts_for_each() {
    assert!(faults_of("match msg { Msg::A | Msg::B(_) => {} Msg::C { .. } => {} other => return Some(other) } None").is_empty());
    assert!(faults_of("match msg { c @ (Msg::A | Msg::B(_) | Msg::C { .. }) => drop(c), other => return Some(other) } None").is_empty());
    let read = arms("fn on_input(msg: Msg) { match msg { Msg::A | crate::core::app::Msg::B(..) => {} _ => {} } } fn on_disk() {}", "Msg", &CHAIN).unwrap();
    assert_eq!(
        read.count.into_iter().collect::<Vec<_>>(),
        [("A".to_string(), 1), ("B".to_string(), 1)]
    );
}

// Issue #186: the `other =>` arms are the chain, not handlers; a variant that only they take has
// no arm.
#[test]
fn the_arm_of_the_chain_is_no_handler() {
    assert_eq!(
        faults_of("match msg { Msg::A => {} Msg::B(_) => {} other => return Some(other) } None"),
        ["Msg::C: no arm"]
    );
}

// Issue #186: `matches!(msg, …)` before the chain is not an arm.
#[test]
fn matches_is_no_arm() {
    let body = "let tick = matches!(msg, Msg::A | Msg::B(_)); match msg { Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} } None";
    assert!(faults_of(body).is_empty());
}

// Issue #186: a variant with two arms, in one `match` or in two of the chain, fails.
#[test]
fn a_variant_with_two_arms_fails() {
    let body = "match msg { Msg::A => {} Msg::A => {} Msg::B(_) => {} other => return Some(other) } match msg { Msg::B(_) => {} Msg::C { .. } => {} _ => {} } None";
    assert_eq!(faults_of(body), ["Msg::A: 2 arms", "Msg::B: 2 arms"]);
}

// Issue #186: an arm with an `if` guard fails.
#[test]
fn an_arm_with_a_guard_fails() {
    let found = faults_of(
        "match msg { Msg::A if true => {} Msg::B(_) => {} Msg::C { .. } => {} other => return Some(other) } None",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("Msg::A: an arm with an `if` guard"),
        "{found:?}"
    );
}

// Issue #186: a pattern that only binds does not narrow: `{ path, .. }`, `(a, b)`, `_`, `ref x`.
#[test]
fn a_pattern_that_only_binds_does_not_narrow() {
    assert!(
        faults_of(
            "match msg { Msg::A => {} Msg::B(ref n) => {} Msg::C { path, why: (w) } => {} } None"
        )
        .is_empty()
    );
    assert!(faults_of("match (msg, 1) { (m, _) => {} } match msg { Msg::A | Msg::B(_) => {} Msg::C { why: w @ _, .. } => {} } None").is_empty());
}

// Issue #186: a pattern with a literal, a path or a nested variant narrows its field.
#[test]
fn a_literal_a_path_or_a_nested_variant_narrows() {
    for narrow in ["Msg::B(1)", "Msg::B(N)", "Msg::B(1..=3)", "Msg::B(u8::MAX)"] {
        let found = faults_of(&format!(
            "match msg {{ Msg::A => {{}} {narrow} => {{}} Msg::C {{ .. }} => {{}} other => return Some(other) }} None"
        ));
        assert!(
            found.len() == 1 && found[0].contains("Msg::B: an arm whose pattern narrows a field"),
            "{narrow}: {found:?}"
        );
    }
    for narrow in [
        "Msg::C { why: None, .. }",
        "Msg::C { why: Some(w), .. }",
        "Msg::C { why: Some(_), path }",
    ] {
        let found = faults_of(&format!(
            "match msg {{ Msg::A => {{}} Msg::B(_) => {{}} {narrow} => {{}} }} None"
        ));
        assert!(
            found.len() == 1 && found[0].contains("Msg::C: an arm whose pattern narrows a field"),
            "{narrow}: {found:?}"
        );
    }
}

// Issue #186: a variant with `#[cfg]` fails with a clear text; so does an arm with `#[cfg]`.
#[test]
fn a_variant_or_an_arm_with_cfg_fails() {
    let error = variants("pub enum Msg { A, #[cfg(test)] B }", "Msg").unwrap_err();
    assert!(error.contains("Msg::B has #[cfg]"), "{error}");
    let found = faults_of(
        "match msg { #[cfg(test)] Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} other => return Some(other) } None",
    );
    assert!(
        found.len() == 1 && found[0].contains("Msg::A: an arm with #[cfg]"),
        "{found:?}"
    );
}

// Issue #186: the check fails when it does not find the enum, so a moved enum does not pass empty.
#[test]
fn an_enum_that_is_not_there_fails() {
    assert!(
        variants("pub enum Cmd { A }", "Msg")
            .unwrap_err()
            .contains("no `enum Msg`")
    );
}

// Issue #186 (review): a variant is `Msg::X` or `crate::core::app::Msg::X`. A variant of another
// enum named `Msg` is not counted, and a name that the enum does not have fails.
#[test]
fn only_a_path_of_the_enum_names_its_variant() {
    let read = arms("fn on_input(msg: Msg) { match msg { crate::core::docs::Msg::Library(_) | docs::Msg::A => {} Msg::A => {} _ => {} } } fn on_disk() {}", "Msg", &CHAIN).unwrap();
    assert_eq!(
        read.count.into_iter().collect::<Vec<_>>(),
        [("A".to_string(), 1)]
    );
    let found = faults_of(
        "match msg { Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} Msg::Z => {} other => return Some(other) } None",
    );
    assert_eq!(found, ["Msg::Z: no such variant in `enum Msg`"]);
}

// Issue #186 (review): the arms count in the functions of the chain, also in a closure or a
// nested function there; an arm of the enum in another function fails, and so does a function of
// the chain that the source does not have. A match on another enum in a helper is no arm of the
// enum, as the `match` on `why` of the one arm of `Msg::WasRead`.
#[test]
fn the_arms_count_only_in_the_functions_of_the_chain() {
    let body = "match msg { Msg::A => {} Msg::B(_) => {} Msg::C { why, .. } => was_read(why), other => return Some(other) } None";
    let helper = "fn was_read(why: Option<String>) { match why { Some(_) => {} None => {} } }";
    assert!(
        faults(
            ENUM,
            "Msg",
            &format!(
                "fn on_input(msg: Msg) -> Option<Msg> {{ {body} }} fn on_disk() {{}} {helper}"
            ),
            &CHAIN
        )
        .unwrap()
        .is_empty()
    );
    let nested = "fn on_input(msg: Msg) { let f = |m: Msg| match m { Msg::A | Msg::B(_) => {} _ => {} }; fn inner(m: Msg) { match m { Msg::C { .. } => {} _ => {} } } } fn on_disk() {}";
    assert!(faults(ENUM, "Msg", nested, &CHAIN).unwrap().is_empty());
    let outside = "fn on_input(msg: Msg) { match msg { Msg::A | Msg::B(_) | Msg::C { .. } => {} } } fn on_disk() {} fn other(msg: Msg) { match msg { Msg::A => {} _ => {} } }";
    let found = faults(ENUM, "Msg", outside, &CHAIN).unwrap();
    assert!(
        found.len() == 1 && found[0].contains("Msg::A: an arm in `other`, outside the chain"),
        "{found:?}"
    );
    let method = "fn on_input(msg: Msg) { match msg { Msg::A | Msg::B(_) | Msg::C { .. } => {} } } fn on_disk() {} impl X { fn on_input(msg: Msg) { match msg { Msg::A => {} _ => {} } } }";
    let found = faults(ENUM, "Msg", method, &CHAIN).unwrap();
    assert!(
        found.len() == 1 && found[0].contains("an arm in `method on_input`"),
        "{found:?}"
    );
    let found = faults(
        ENUM,
        "Msg",
        "fn on_input(msg: Msg) { match msg { Msg::A | Msg::B(_) | Msg::C { .. } => {} } }",
        &CHAIN,
    )
    .unwrap();
    assert_eq!(found, ["no function `on_disk` of the chain in the source"]);
}
