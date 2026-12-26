//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. No other file of `core/app` calls the
//! update of one of the four pillars, takes one of them as `&mut` through any binding, binds one
//! by a pattern of `App`, or calls an `update` in the form `Type::update(&mut …)`; a unit test may.
//! The check reads the code with no comment and no white space, so a form over several lines is
//! one text. The compiler could hold the rule with the pillars behind `app::shown`, but that would
//! change each read of a pillar in the root, the view and the tests; the check holds it instead.

use crate::panics::code;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

/// The forms that reach one of the four pillars past `app::shown`, in the code with no white
/// space: its update through any receiver, the pillar taken as `&mut` through any binding or
/// field chain, a pattern of `App` that binds it (with `let`, or with `..` as only a pattern has
/// it), and an update in the form `Type::update(&mut …)`.
const FORMS: [&str; 5] = [
    r"\.(?:docs|agent|sound|look)\.update\(",
    r"&mut[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*\.(?:docs|agent|sound|look)\b",
    r"letApp\{[^{}]*\b(?:docs|agent|sound|look)\b[^{}]*\}=",
    r"App\{[^{}]*\b(?:docs|agent|sound|look)\b[^{}]*\.\.\}",
    r"::update\(&mut",
];

/// The texts of the forms of `FORMS` in the code `text`.
fn updates(text: &str) -> Vec<String> {
    let code = code(text);
    let found = FORMS.iter().flat_map(|form| {
        let re = Regex::new(form).unwrap();
        let all: Vec<String> = re
            .find_iter(&code)
            .map(|m| m.as_str().to_string())
            .collect();
        all
    });
    found.collect()
}

/// The files of `core/app` that are no unit tests, but `shown.rs`.
fn root_files() -> Vec<PathBuf> {
    let dir = zendo_checks::at("crates/zendo-core/src/core/app");
    let entries = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path());
    let code = |p: &PathBuf| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.ends_with(".rs") && !name.ends_with("_tests.rs") && name != "shown.rs"
    };
    entries.filter(code).collect()
}

// D-R1-2: each update of a pillar of the copy in the root goes through `app::shown`.
#[test]
fn each_update_of_a_pillar_in_the_root_keeps_the_copy() {
    let files = root_files();
    assert!(files.len() > 100, "the files of the root: {}", files.len());
    let found: Vec<String> = files
        .iter()
        .flat_map(|p| {
            let text = fs::read_to_string(p).unwrap();
            let name = p.display().to_string();
            updates(&text)
                .into_iter()
                .map(move |u| format!("{name}: {u}"))
        })
        .collect();
    assert!(
        found.is_empty(),
        "updates of a pillar past `app::shown`: {found:?}"
    );
}

// D-R1-2: a call over two lines, as rustfmt writes a long one, a pillar taken as `&mut` through
// any binding, a pattern of `App` that binds a pillar and a call in the form `Type::update(&mut …)`
// are found; a call through `app::shown`, a read of a pillar and a comment are not.
#[test]
fn an_update_past_the_copy_is_found_in_each_form() {
    let found = |text: &str| !updates(text).is_empty();
    let planted =
        "app.docs\n        .update(docs::Msg::tabs_renamed(old, new, sessions), app.now);";
    assert!(found(planted), "two lines");
    let agent = "app.agent\n    .update(agent::Msg::view_settle_selection(), app.now);";
    assert!(found(agent), "the agent");
    let g1 = "let pillar = &mut app.docs;\n    let _ = pillar.update(logs, app.now);";
    assert!(found(g1), "G1: a binding of the pillar");
    let g2 = "crate::core::docs::Docs::update(&mut app.docs, msg, app.now);";
    assert!(found(g2), "G2: Type::update");
    let g3 = "let App { docs, now, .. } = app;\n    let _ = docs.update(logs, *now);";
    assert!(found(g3), "G3: a pattern of App");
    let g4 = "let a: &mut App = app;\n    let d = &mut a.docs;\n    let _ = d.update(logs, a.now);";
    assert!(found(g4), "G4: another binding");
    assert!(!found("shown::docs(app, msg);"), "through the copy");
    assert!(!found("let open = app.docs.float_open();"), "a read");
    assert!(!found("// app.look.update(msg)"), "a comment");
}
