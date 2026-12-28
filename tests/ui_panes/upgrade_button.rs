//! The update suggestion (docs/zendo/cli/upgrade.md): a newer zendo shows as a message and an
//! upgrade button in the top line, not as a key.
use crate::common;
use common::{app, config, draw, key, repo};
use std::fs;
use std::path::PathBuf;
use zendo::core::app as core_app;
use zendo::core::app::query;
use zendo::core::machine::version::{self, RELEASE_BUILD};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime;
use zendo::runtime::Driver as App;

fn with_newer(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-17-a.md", "# A\n\nText.\n")]);
    let mut a = app(&root);
    a.send(core_app::Msg::Version(version::Msg::Found(Some(
        "abc1234".to_string(),
    ))));
    (root, a)
}

/// The first cell of `text` on the screen: column and row.
fn find(rows: &[String], text: &str) -> Option<(u16, u16)> {
    rows.iter().enumerate().find_map(|(y, row)| {
        row.find(text)
            .map(|i| (row[..i].chars().count() as u16, y as u16))
    })
}

fn click(a: &mut App, (column, row): (u16, u16)) {
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

// CMD-11, COMP-5: a newer version, which the root passes on to the version in its message, shows
// as a message and a button; no message names a key or a commit.
#[tokio::test]
async fn a_newer_version_shows_a_message_and_a_button() {
    let (root, mut a) = with_newer("upgrade-button-shows");
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(flash, "a new version of zendo is available");
    let rows = draw(&mut a, 160, 30);
    let top = &rows[0];
    assert!(top.contains("new version available"), "{top}");
    assert!(top.contains("[upgrade]"), "{top}");
    assert!(
        !top.contains("abc1234") && !top.contains("to upgrade"),
        "{top}"
    );
    let _ = fs::remove_dir_all(&root);
}

// CMD-11: a click on the button upgrades zendo and starts it again.
#[tokio::test]
async fn the_upgrade_button_upgrades() {
    let (root, mut a) = with_newer("upgrade-button-click");
    let rows = draw(&mut a, 160, 30);
    let at = find(&rows, "[upgrade]").expect("the upgrade button");
    click(&mut a, at);
    assert!(query::upgrades(&a) && query::quit(&a));
    let _ = fs::remove_dir_all(&root);
}

// CMD-29: in a development build that install-dev.sh made, the upgrade button says to run
// install-dev.sh, and zendo neither quits nor upgrades.
#[tokio::test]
async fn the_upgrade_button_of_a_dev_build_says_to_run_install_dev() {
    let root = repo(
        "upgrade-button-dev",
        &[("docs/notes/2026-11-17-a.md", "# A\n\nText.\n")],
    );
    let machine = core_app::Machine {
        dev: true,
        ..runtime::terminal::machine()
    };
    let mut a = App::on_machine(config(&root), machine).unwrap();
    a.send(core_app::Msg::Version(version::Msg::Found(Some(
        "abc1234".to_string(),
    ))));
    let rows = draw(&mut a, 160, 30);
    let at = find(&rows, "[upgrade]").expect("the upgrade button");
    click(&mut a, at);
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(flash.contains("install-dev.sh"), "{flash}");
    assert!(!query::upgrades(&a) && !query::quit(&a));
    let _ = fs::remove_dir_all(&root);
}

// CMD-34: a release build suggests no update from the commits of main: a newer commit of main
// shows no message and no upgrade button.
#[tokio::test]
async fn a_release_build_suggests_no_update_from_main() {
    let root = repo(
        "upgrade-button-release",
        &[("docs/notes/2026-11-17-a.md", "# A\n\nText.\n")],
    );
    let machine = core_app::Machine {
        release: true,
        ..runtime::terminal::machine()
    };
    let mut a = App::on_machine(config(&root), machine).unwrap();
    a.send(core_app::Msg::Version(version::Msg::Found(Some(
        "abc1234".to_string(),
    ))));
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(!flash.contains("new version"), "{flash}");
    let rows = draw(&mut a, 160, 30);
    assert!(
        !rows[0].contains("new version available") && find(&rows, "[upgrade]").is_none(),
        "{}",
        rows[0]
    );
    let _ = fs::remove_dir_all(&root);
}

// CMD-35: in a release build, `U` names install.sh and `zendo upgrade` in the status bar, whole
// beside the badge in 80 columns, and zendo neither quits nor upgrades.
#[tokio::test]
async fn the_upgrade_key_of_a_release_build_names_install_sh() {
    let root = repo(
        "upgrade-key-release",
        &[("docs/notes/2026-11-17-a.md", "# A\n\nText.\n")],
    );
    let machine = core_app::Machine {
        release: true,
        ..runtime::terminal::machine()
    };
    let mut a = App::on_machine(config(&root), machine).unwrap();
    key(&mut a, KeyCode::Char('U'));
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert_eq!(flash, RELEASE_BUILD);
    let rows = draw(&mut a, 80, 24);
    assert!(
        rows.iter().any(|r| r.contains(&flash)),
        "the whole message in 80 columns: {rows:#?}"
    );
    assert!(!query::upgrades(&a) && !query::quit(&a));
    let _ = fs::remove_dir_all(&root);
}

// KEEP-2: after a width key, the upgrade at the quit asks the question about the settings of the
// run first, as the quit key does; zendo does not quit before the answer.
#[tokio::test]
async fn the_upgrade_asks_the_question_at_the_quit_first() {
    use zendo::core::app::overlays::Overlay;
    let (root, mut a) = with_newer("upgrade-asks-first");
    a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
    let rows = draw(&mut a, 160, 30);
    let at = find(&rows, "[upgrade]").expect("the upgrade button");
    click(&mut a, at);
    let asks = query::overlays(&a).top() == Some(Overlay::KeepSettings);
    assert!(
        asks && !query::quit(&a),
        "asks={asks} quit={}",
        query::quit(&a)
    );
    let _ = fs::remove_dir_all(&root);
}
