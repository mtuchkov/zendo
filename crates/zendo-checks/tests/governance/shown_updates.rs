//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. No other file of `core/app` reaches a
//! pillar mutably: no update of a pillar, no pillar taken as `&mut` (with or without parentheses),
//! no pillar bound by `ref mut` or by a struct pattern under any type name (`App`, `Self`, an
//! alias), no other name of `App`, and no `Type::update(&mut …)`; a unit test may. The check reads
//! the code with no comment, no string and no white space, so a form over several lines is one
//! text.
//!
//! The compiler does not hold the rule here. With the pillars in a struct of `shown.rs` and `&`
//! reads through its methods, about 720 reads of a pillar in `core/app` and its tests change form,
//! and the borrow of the whole `App` that such a call takes conflicts with writes to the other
//! fields of the root in the same expression. And about 120 places of the unit tests reach a pillar
//! as `&mut` to build their world (`new_tests::agent_in`, `docs_in`), many from the tests of the
//! agent group that draw an `App` and hand `&mut Agent` to their support functions: with the fields
//! private to `shown.rs` they need a `&mut` way out of `shown.rs` for tests, which is a door, or a
//! rewrite of those support functions into messages of the root. The check holds the rule instead.

use crate::panics::code;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

/// The forms that reach one of the four pillars mutably past `app::shown`, in the code with no
/// comment, no string and no white space: its update through any receiver; the pillar taken as
/// `&mut` through any binding, field chain, deref or parentheses; a pillar bound by `ref mut`;
/// another name of `App` (`as` or `type`); and `Type::update(&mut …)`. A struct pattern that binds
/// a pillar field is found by `patterns`.
const FORMS: [&str; 6] = [
    r"\.(?:docs|agent|sound|look)\.update\(",
    r"&mut[(*]*[A-Za-z_][A-Za-z0-9_.()*]*\.(?:docs|agent|sound|look)\b",
    r"refmut(?:docs|agent|sound|look)\b",
    r"\bAppas[A-Za-z_]",
    r"type[A-Za-z0-9_]+=(?:[A-Za-z_:]*::)?App\b",
    r"::update\(&mut",
];

/// The pillars, as the fields of `App` name them.
const PILLARS: [&str; 4] = ["docs", "agent", "sound", "look"];

/// The struct patterns of the code `code` (no white space) that bind a field named as a pillar,
/// under any type name (`App`, `Self`, an alias): a brace group after a type name that holds
/// `..`, or that `let` opens and `=` closes. A field binds with or without `ref`, `mut` and a new
/// name (`docs: d`).
fn patterns(code: &str) -> Vec<String> {
    let group = Regex::new(r"(let)?([A-Z][A-Za-z0-9_]*)\{([^{}]*)\}(=)?").unwrap();
    let binds = |fields: &str| {
        fields.split(',').any(|field| {
            let name = field.split(':').next().unwrap_or_default();
            let name = name.trim_start_matches("ref").trim_start_matches("mut");
            PILLARS.contains(&name)
        })
    };
    let pattern = |c: &regex::Captures| {
        let rest = c[3].split(',').any(|field| field == "..");
        let bound = c.get(1).is_some() && c.get(4).is_some();
        (rest || bound) && binds(&c[3])
    };
    let found = group.captures_iter(code).filter(pattern);
    found.map(|c| c[0].to_string()).collect()
}

/// The texts of the forms of `FORMS` and of the struct patterns that bind a pillar in the code
/// `text`.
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
    found.chain(patterns(&code)).collect()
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
    let g5 = "let App { ref mut docs, .. } = *app;\n    let _ = docs.update(logs, app.now);";
    assert!(found(g5), "G5: ref mut in a pattern");
    let g6 = "use crate::core::app::App as Root;\nlet Root { docs, now, .. } = &mut *app;";
    assert!(found(g6), "G6: another name of App");
    let alias = "type Root = App;\nlet Root { docs, now, .. } = &mut *app;";
    assert!(found(alias), "an alias of App");
    let this = "let Self { docs, .. } = self;";
    assert!(found(this), "a pattern of Self");
    let g8 = "let d = &mut (app.docs);\n    let _ = d.update(logs, app.now);";
    assert!(found(g8), "G8: parentheses");
    let g7 = "let d = &mut (*app).docs;";
    assert!(found(g7), "G7: a deref");
    assert!(!found("shown::docs(app, msg);"), "through the copy");
    assert!(!found("let open = app.docs.float_open();"), "a read");
    assert!(!found("// app.look.update(msg)"), "a comment");
    let built = "let app = App { docs, agent, now };";
    assert!(!found(built), "a construction of App");
}
