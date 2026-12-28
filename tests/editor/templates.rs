//! Templates of project-structure.toml: a new file starts from the template of its folder, and
//! `ctrl-t` in the chat adds a template for the agent.

use crate::common;
use crate::common::docs_mode;
use common::{app, ctrl, draw, key, repo, typ};
use std::fs;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::core::docs;
use zendo::core::shared::edit_mode::Mode;
use zendo::keys::KeyCode;

const STRUCTURE: &str = "[project]\nname = \"t\"\n[[entry]]\npath = \"docs/specs\"\nmain = true\ntemplate = \"docs/templates/spec.md\"\n";
const TEMPLATE: &str =
    "---\nstatus: draft\n---\n\n# Title of the specification\n\n## Requirements\n";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![
        ("project-structure.toml", STRUCTURE),
        ("docs/templates/spec.md", TEMPLATE),
        ("docs/templates/adr.md", "# Decision\n"),
        ("docs/specs/old.md", "# Old\n"),
        ("docs/notes/2026-11-12-idea.md", "# Idea\n"),
    ]
}

// FILES-19: f3 in a folder with a template: the new file starts as the template, with its title.
#[test]
fn a_new_file_starts_from_the_template_of_its_folder() {
    let root = repo("tmpl-new", &files());
    let mut a = app(&root);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    draw(&mut a, 120, 30);
    let row = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .position(|r| r.rel.ends_with("docs/specs"))
        .expect("the specs row");
    a.tree(docs::Msg::tree_select_row(row));
    key(&mut a, KeyCode::F(3));
    typ(&mut a, "audit-log");
    key(&mut a, KeyCode::Enter);
    let text = fs::read_to_string(root.join("docs/specs/audit-log.md")).unwrap();
    assert!(text.starts_with("---\nstatus: draft\n---"), "{text}");
    assert!(
        text.contains("# Audit log\n") && text.contains("## Requirements"),
        "{text}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CLAUDE-25, CLAUDE-87: ctrl-t in the chat suggests only templates; tab adds one as a chip with its
// use, whose label names that use; the status line says what was added.
#[tokio::test]
async fn ctrl_t_suggests_only_templates() {
    let root = repo("tmpl-pick", &files());
    let mut a = app(&root);
    a.open_panel();
    a.focus_on(Focus::Claude);
    ctrl(&mut a, 't');
    let hits: Vec<String> = common::input::at_hits(&a).expect("the suggestions");
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(
        hits.iter().all(|h| h.starts_with("docs/templates/")),
        "{hits:?}"
    );
    typ(&mut a, "spec");
    key(&mut a, KeyCode::Tab);
    assert!(common::input::at_hits(&a).is_none());
    let label = common::input::chips(&a).pop().expect("a chip");
    assert_eq!(label, "⟦use this template: ates/spec.md⟧");
    let said = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(said, "added use this template: ates/spec.md");
    let ctx = common::input::chip_text(&a, &label).unwrap_or_default();
    assert!(
        ctx.contains("docs/templates/spec.md") && ctx.contains("docs/specs"),
        "{ctx}"
    );
    assert!(common::input::chip_file(&a, &label).is_some());
    let _ = fs::remove_dir_all(&root);
}

// FILES-19, DOC-12: write mode of a new file of the tree is on the new file, also while another
// document showed when it opened.
#[test]
fn a_new_file_of_the_tree_opens_to_write_itself() {
    let root = repo("tmpl-write", &files());
    let mut a = app(&root);
    a.open_file(root.join("docs/specs/old.md"));
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    draw(&mut a, 120, 30);
    let row = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .position(|r| r.rel.ends_with("docs/specs"))
        .expect("the specs row");
    a.tree(docs::Msg::tree_select_row(row));
    key(&mut a, KeyCode::F(3));
    typ(&mut a, "audit-log");
    key(&mut a, KeyCode::Enter);
    a.tick();
    let new = root.join("docs/specs/audit-log.md");
    assert_eq!(
        (docs_mode(query::docs(&a)), query::docs(&a).edit_path()),
        (Mode::Write, Some(&new)),
        "write mode on the new file"
    );
    assert_eq!(query::docs(&a).library_view().current, Some(&new));
    let _ = fs::remove_dir_all(&root);
}
