//! The keys help: f1 or alt-? in every pane and mode, and its hint in the status bar.
use crate::common;
use crate::common::docs_mode;
use common::{app, config, draw, key, repo, status_bar};
use std::fs;
use zendo::core::app::query;
use zendo::core::app::{Focus, Machine, Mode, overlays};
use zendo::core::docs;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};

use zendo::core::agent;
use zendo::keys::Pane;
use zendo::runtime::Driver;
use zendo::runtime::terminal;
use zendo::setup::doctor;

// PANES-16, PANES-26: f1 shows the keys of the pane in focus or of the mode, and the status bar always names it.
#[tokio::test]
async fn f1_shows_the_keys_of_the_pane_from_everywhere() {
    let root = repo(
        "help-keys",
        &[("docs/notes/2026-11-12-a.md", "# A\n\ntext\n")],
    );
    let mut a = app(&root);
    let bar = |a: &mut Driver| status_bar(&draw(a, 160, 30));
    for (setup, pane) in [
        (0, Pane::Read),
        (1, Pane::Write),
        (2, Pane::Chat),
        (3, Pane::Tree),
        (4, Pane::Global),
    ] {
        a.editor(docs::Msg::editor_mode(Mode::Read));
        a.agent_msg(agent::Msg::view_hide());
        a.focus_on(Focus::Note);
        match setup {
            1 => key(&mut a, KeyCode::Char('i')),
            2 => {
                a.open_panel();
                a.focus_on(Focus::Claude);
            }
            // `o`: the Notes view of the tree.
            3 => key(&mut a, KeyCode::Char('o')),
            4 => a.open_find(),
            _ => {}
        }
        let b = bar(&mut a);
        assert!(b.contains("alt-? keys"), "{pane:?}: {b}");
        key(&mut a, KeyCode::F(1));
        assert_eq!(
            (
                query::overlays(&a).top(),
                query::key_help(&a).view(false).first().copied()
            ),
            (Some(overlays::Overlay::Help), Some(pane)),
            "{pane:?}"
        );
        key(&mut a, KeyCode::Esc);
        assert!(
            !query::overlays(&a).has(overlays::Overlay::Help),
            "any key closes the help"
        );
        if docs_mode(query::docs(&a)) == Mode::Write {
            key(&mut a, KeyCode::Esc);
        }
    }
    a.on_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::ALT));
    assert!(
        query::overlays(&a).has(overlays::Overlay::Help),
        "alt-? works where f1 does not reach zendo"
    );
    let _ = fs::remove_dir_all(&root);
}

// STRUCT-19, PANES-27: without project-structure.toml, the status bar asks the user to run zendo init.
#[test]
fn the_status_bar_asks_for_zendo_init_without_a_structure_file() {
    let root = repo("no-structure", &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let mut a = app(&root);
    let bar = draw(&mut a, 160, 30)
        .into_iter()
        .rev()
        .find(|r| r.contains("READ"))
        .unwrap();
    assert!(
        bar.contains("no project-structure.toml · run zendo init"),
        "{bar}"
    );
    fs::write(
        root.join("project-structure.toml"),
        "[project]\nname = \"x\"\n",
    )
    .unwrap();
    a.load_structure();
    let bar = draw(&mut a, 160, 30)
        .into_iter()
        .rev()
        .find(|r| r.contains("READ"))
        .unwrap();
    assert!(!bar.contains("zendo init"), "{bar}");
    let _ = fs::remove_dir_all(&root);
}

// PANES-30, PANES-31, CORE-6: the help shows the keys in groups, the keymap file, and the version
// without the notes for the config. The version comes in `Machine`, from `setup::doctor`, as the
// program gives it (ADR 0049).
#[test]
fn the_help_shows_groups_the_keymap_file_and_the_version() {
    let root = repo(
        "help-groups",
        &[("docs/notes/2026-11-12-a.md", "# A\n\ntext\n")],
    );
    let machine = Machine {
        version: doctor::help_version(),
        ..terminal::machine()
    };
    let mut a = Driver::on_machine(config(&root), machine).unwrap();
    key(&mut a, KeyCode::F(1));
    let screen = draw(&mut a, 200, 70).join("\n");
    for s in [
        "navigation",
        "text selection",
        "features",
        "keymap: ",
        &format!("zendo {}", env!("CARGO_PKG_VERSION")),
    ] {
        assert!(screen.contains(s), "{s}:\n{screen}");
    }
    assert!(!screen.contains("Other keys"), "{screen}");
    let _ = fs::remove_dir_all(&root);
}
