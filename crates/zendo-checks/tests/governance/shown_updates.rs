//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. No other file of `core/app` calls the
//! update of one of the four pillars, takes one of them as `&mut`, or calls an `update` in the
//! form `Type::update(&mut …)`; a unit test may. The check reads the code with no comment and no
//! white space, so an update over several lines is one text.

use crate::panics::code;
use std::fs;
use std::path::PathBuf;

/// The updates of the four pillars, and the forms that reach them past `app::shown`, as the code
/// with no white space names them.
const UPDATES: [&str; 9] = [
    ".docs.update(",
    ".agent.update(",
    ".sound.update(",
    ".look.update(",
    "&mutapp.docs",
    "&mutapp.agent",
    "&mutapp.sound",
    "&mutapp.look",
    "::update(&mut",
];

/// The updates of a pillar in the code `text`.
fn updates(text: &str) -> Vec<&'static str> {
    let code = code(text);
    UPDATES.into_iter().filter(|u| code.contains(u)).collect()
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

// D-R1-2: a call over two lines, as rustfmt writes a long one, a pillar taken as `&mut` and a call
// in the form `Type::update(&mut …)` are found; a call through `app::shown` and a comment are not.
#[test]
fn an_update_over_two_lines_is_found() {
    let planted =
        "app.docs\n        .update(docs::Msg::tabs_renamed(old, new, sessions), app.now);";
    assert_eq!(updates(planted), [".docs.update("]);
    let agent = "app.agent\n    .update(agent::Msg::view_settle_selection(), app.now);";
    assert_eq!(updates(agent), [".agent.update("]);
    let held = "let pillar = &mut app.docs;\n    let _ = pillar.update(logs, app.now);";
    assert_eq!(updates(held), ["&mutapp.docs"]);
    let typed = "crate::core::docs::Docs::update(&mut app.docs, msg, app.now);";
    assert_eq!(updates(typed), ["&mutapp.docs", "::update(&mut"]);
    assert!(updates("shown::docs(app, msg);").is_empty());
    assert!(updates("// app.look.update(msg)").is_empty());
}
