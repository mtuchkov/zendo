//! How the check of one arm reads the source: the rules of "What the check must read right" of
//! issue #186, each on a source of its own, and the end of the chains (issue #187).

use super::{arms, faults, variants};

const ENUM: &str = "pub enum Msg { A, B(u8), C { path: String, why: Option<String> } }";

/// The function of the `match` of the sources of these tests.
const FUNCTION: &str = "on_msg";

/// The faults of the function of the match with the body `body`, a `match` on a `Msg`.
fn faults_of(body: &str) -> Vec<String> {
    faults(
        ENUM,
        "Msg",
        &format!("fn on_msg(msg: Msg) {{ {body} }}"),
        FUNCTION,
    )
    .unwrap()
}

// Issue #186: an arm with several variants counts for each of them, also behind a binding.
#[test]
fn an_arm_with_several_variants_counts_for_each() {
    assert!(faults_of("match msg { Msg::A | Msg::B(_) => {} Msg::C { .. } => {} }").is_empty());
    assert!(
        faults_of("match msg { c @ (Msg::A | Msg::B(_) | Msg::C { .. }) => drop(c) }").is_empty()
    );
    let read = arms(
        "fn on_msg(msg: Msg) { match msg { Msg::A | crate::core::app::Msg::B(..) => {} _ => {} } }",
        "Msg",
        FUNCTION,
    )
    .unwrap();
    assert_eq!(
        read.count.into_iter().collect::<Vec<_>>(),
        [("A".to_string(), 1), ("B".to_string(), 1)]
    );
}

// Issue #187: the match on the enum names each variant; an arm that takes the rest, `_ =>` or
// `other =>`, fails, and a variant that only it takes has no arm. The compiler accepts such an
// arm, so it would take a new variant without a word.
#[test]
fn an_arm_that_takes_the_rest_fails() {
    for rest in ["_ => {}", "other => drop(other)", "ref other => {}"] {
        let found = faults_of(&format!(
            "match msg {{ Msg::A => {{}} Msg::B(_) => {{}} {rest} }}"
        ));
        assert_eq!(found.len(), 2, "{rest}: {found:?}");
        assert_eq!(found[0], "Msg::C: no arm", "{rest}");
        assert!(
            found[1].contains("Msg: an arm that takes the rest"),
            "{rest}: {found:?}"
        );
    }
    // A match on another value, in the function or in an arm, may take the rest.
    let other =
        "match msg { Msg::A => {} Msg::B(n) => match n { 0 => {} _ => {} }, Msg::C { .. } => {} }";
    assert!(faults_of(other).is_empty());
}

// Issue #186: `matches!(msg, …)` before the match is not an arm.
#[test]
fn matches_is_no_arm() {
    let body = "let tick = matches!(msg, Msg::A | Msg::B(_)); match msg { Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} }";
    assert!(faults_of(body).is_empty());
}

// Issue #186: a variant with two arms, in one `match` or in two, fails.
#[test]
fn a_variant_with_two_arms_fails() {
    let body = "match msg { Msg::A => {} Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} } match msg { Msg::B(_) => {} Msg::C { .. } => {} Msg::A => {} }";
    assert_eq!(
        faults_of(body),
        ["Msg::A: 3 arms", "Msg::B: 2 arms", "Msg::C: 2 arms"]
    );
}

// Issue #186: an arm with an `if` guard fails.
#[test]
fn an_arm_with_a_guard_fails() {
    let found = faults_of("match msg { Msg::A if true => {} Msg::B(_) => {} Msg::C { .. } => {} }");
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
        faults_of("match msg { Msg::A => {} Msg::B(ref n) => {} Msg::C { path, why: (w) } => {} }")
            .is_empty()
    );
    assert!(faults_of("match (msg, 1) { (m, _) => {} } match msg { Msg::A | Msg::B(_) => {} Msg::C { why: w @ _, .. } => {} }").is_empty());
}

// Issue #186: a pattern with a literal, a path or a nested variant narrows its field.
#[test]
fn a_literal_a_path_or_a_nested_variant_narrows() {
    for narrow in ["Msg::B(1)", "Msg::B(N)", "Msg::B(1..=3)", "Msg::B(u8::MAX)"] {
        let found = faults_of(&format!(
            "match msg {{ Msg::A => {{}} {narrow} => {{}} Msg::C {{ .. }} => {{}} }}"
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
            "match msg {{ Msg::A => {{}} Msg::B(_) => {{}} {narrow} => {{}} }}"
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
    let found =
        faults_of("match msg { #[cfg(test)] Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} }");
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
    let read = arms("fn on_msg(msg: Msg) { match msg { crate::core::docs::Msg::Library(_) | docs::Msg::A => {} Msg::A => {} _ => {} } }", "Msg", FUNCTION).unwrap();
    assert_eq!(
        read.count.into_iter().collect::<Vec<_>>(),
        [("A".to_string(), 1)]
    );
    let found =
        faults_of("match msg { Msg::A => {} Msg::B(_) => {} Msg::C { .. } => {} Msg::Z => {} }");
    assert_eq!(found, ["Msg::Z: no such variant in `enum Msg`"]);
}

// Issue #186 (review): the arms count in the function of the match, also in a closure or a nested
// function there; an arm of the enum in another function fails, and so does a source without the
// function. A match on another enum in a helper is no arm of the enum, as the `match` on `why` of
// the one arm of `Msg::WasRead`.
#[test]
fn the_arms_count_only_in_the_function_of_the_match() {
    let body = "match msg { Msg::A => {} Msg::B(_) => {} Msg::C { why, .. } => was_read(why) }";
    let helper = "fn was_read(why: Option<String>) { match why { Some(_) => {} None => {} } }";
    let source = format!("fn on_msg(msg: Msg) {{ {body} }} {helper}");
    assert!(faults(ENUM, "Msg", &source, FUNCTION).unwrap().is_empty());
    let nested = "fn on_msg(msg: Msg) { let f = |m: Msg| match m { Msg::A | Msg::B(_) => {} Msg::C { .. } => {} }; }";
    assert!(faults(ENUM, "Msg", nested, FUNCTION).unwrap().is_empty());
    let nested = "fn on_msg(msg: Msg) { fn inner(m: Msg) { match m { Msg::A | Msg::B(_) | Msg::C { .. } => {} } } }";
    assert!(faults(ENUM, "Msg", nested, FUNCTION).unwrap().is_empty());
    let all = "Msg::A | Msg::B(_) | Msg::C { .. }";
    let outside = format!(
        "fn on_msg(msg: Msg) {{ match msg {{ {all} => {{}} }} }} fn other(msg: Msg) {{ if let Msg::A = msg {{}} match msg {{ Msg::A => {{}} Msg::B(_) | Msg::C {{ .. }} => {{}} }} }}"
    );
    let found = faults(ENUM, "Msg", &outside, FUNCTION).unwrap();
    assert!(
        found.len() == 3 && found[0].contains("Msg::A: an arm in `other`, outside `on_msg`"),
        "{found:?}"
    );
    let method = format!(
        "fn on_msg(msg: Msg) {{ match msg {{ {all} => {{}} }} }} impl X {{ fn on_msg(msg: Msg) {{ match msg {{ {all} => {{}} }} }} }}"
    );
    let found = faults(ENUM, "Msg", &method, FUNCTION).unwrap();
    assert!(
        found.len() == 3 && found[0].contains("an arm in `method on_msg`"),
        "{found:?}"
    );
    let found = faults(ENUM, "Msg", "fn on_input(msg: Msg) {}", FUNCTION).unwrap();
    assert_eq!(
        found,
        [
            "Msg::A: no arm",
            "Msg::B: no arm",
            "Msg::C: no arm",
            "no function `on_msg` in the source"
        ]
    );
}
