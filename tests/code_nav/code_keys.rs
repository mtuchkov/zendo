//! The keys of code (docs/zendo/panes/code-keys.md): in a code file whose language server is on,
//! the keys of the pane `code` come first in read mode, as `g d` for the definition; the status bar
//! shows the keys that can follow the first key of a sequence.
use crate::common;
use common::lsp::{click_on, location, mock, read_cursor, ready, shows};
use common::{app, draw, key, repo, status_bar};
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::{Focus, note_tabs};
use zendo::runtime::platform::Driver;

// NAV-18, NAV-19, HIST-5: the acceptance test of code-keys.md. In `src/main.rs`, whose server is on,
// `g` waits and the status bar shows it with the keys that can follow; `d` opens the definition.
// In `notes/a.md` `g` starts a sequence too, and `g g` goes to the top (HIST-5).
#[tokio::test]
async fn g_d_opens_the_definition_only_where_the_server_is_on() {
    let p = mock("code-keys", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    fs::create_dir_all(p.root.join("notes")).unwrap();
    fs::write(
        p.root.join("notes/a.md"),
        "# A\n\nfirst\n\nsecond\n\nthird\n",
    )
    .unwrap();
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('g'));
    let bar = status_bar(&draw(&mut a, 220, 30));
    for hint in [
        "g then",
        "d definition",
        "y type definition",
        "i implementations",
        "r references",
        "g top",
        "esc cancel",
    ] {
        assert!(bar.contains(hint), "{hint}: {bar}");
    }
    key(&mut a, KeyCode::Char('d'));
    shows(&mut a, &p.root, "src/store.rs").await;
    let tab = note_tabs::tabs(&a)
        .and_then(|t| t.active())
        .map(|d| d.path.clone());
    assert_eq!(
        (tab.as_deref(), read_cursor(&mut a)),
        (Some("src/store.rs"), (6, 11)),
        "a tab of src/store.rs on line 7"
    );
    a.open_file(p.root.join("notes/a.md"));
    a.tick();
    shows(&mut a, &p.root, "notes/a.md").await;
    for _ in 0..4 {
        key(&mut a, KeyCode::Char('j'));
    }
    assert_ne!(read_cursor(&mut a).0, 0);
    key(&mut a, KeyCode::Char('g'));
    let bar = status_bar(&draw(&mut a, 220, 30));
    assert!(
        bar.contains("g top") && bar.contains("d follow link") && !bar.contains("definition"),
        "{bar}"
    );
    key(&mut a, KeyCode::Char('g'));
    assert_eq!(read_cursor(&mut a).0, 0, "the top");
}

/// A note with two links, in read mode with the cursor on the link to `docs/b.md`.
fn on_a_link(name: &str) -> (PathBuf, Driver) {
    let files = [
        (
            "docs/a.md",
            "# A\n\nsee docs/b.md here\n\nand docs/c.md there\n",
        ),
        ("docs/b.md", "# B\n"),
        ("docs/c.md", "# C\n"),
    ];
    let root = repo(&format!("code-keys-{name}"), &files);
    let mut a = app(&root);
    a.open_file(root.join("docs/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    click_on(&mut a, "docs/b.md", 2, KeyModifiers::NONE);
    (root, a)
}

/// The documents of the history of the tabs, the first first: each move adds the document where it
/// lands (HIST-2).
fn visited(a: &Driver) -> Vec<String> {
    let tabs = note_tabs::tabs(a);
    tabs.map(|t| {
        t.history()
            .places()
            .0
            .iter()
            .map(|v| v.place.path.clone())
            .collect()
    })
    .unwrap_or_default()
}

// NAV-19: a key that the pane does not take, as the help `F1`, and a press of the mouse drop the
// sequence that waits: the `d` after them is no `g d`, and the status bar shows no sequence. The
// `g d` on the other link at the end proves the order: its document shows, and the history holds
// that move only, so no `d` before it opened `docs/b.md`.
#[tokio::test]
async fn the_help_and_a_click_drop_the_sequence() {
    let (root, mut a) = on_a_link("drop");
    key(&mut a, KeyCode::Char('g'));
    assert!(status_bar(&draw(&mut a, 220, 30)).contains("SEQUENCE"));
    key(&mut a, KeyCode::F(1));
    key(&mut a, KeyCode::Esc);
    assert!(
        !status_bar(&draw(&mut a, 220, 30)).contains("SEQUENCE"),
        "F1 dropped it"
    );
    key(&mut a, KeyCode::Char('d'));
    key(&mut a, KeyCode::Char('d'));
    key(&mut a, KeyCode::Char('g'));
    click_on(&mut a, "docs/b.md", 2, KeyModifiers::NONE);
    assert!(
        !status_bar(&draw(&mut a, 220, 30)).contains("SEQUENCE"),
        "the click dropped it"
    );
    key(&mut a, KeyCode::Char('d'));
    key(&mut a, KeyCode::Char('d'));
    click_on(&mut a, "docs/c.md", 2, KeyModifiers::NONE);
    key(&mut a, KeyCode::Char('g'));
    key(&mut a, KeyCode::Char('d'));
    shows(&mut a, &root, "docs/c.md").await;
    assert_eq!(
        visited(&a),
        ["docs/a.md", "docs/c.md"],
        "`g d` opened docs/c.md, and no link opened after F1 or the click"
    );
    let _ = fs::remove_dir_all(&root);
}
