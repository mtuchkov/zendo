//! Code navigation in the TUI (docs/zendo/panes/code-navigation.md, ADR 0037): a ctrl-click or an
//! action of the pane `code` on a name opens the place that the mock language server gives, more
//! places in the Symbols tab of the find panel, or the way back; the tab row shows the progress of
//! the server.
use crate::common;
use common::lsp::{
    MAIN, Mock, click_on, ctrl_click, current, location, mock, read_cursor, ready, rust, shows,
    tab_row,
};
use common::{draw, key, typ, until};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::time::Duration;
use zendo::core::app;
use zendo::core::app::query;
use zendo::core::app::{Focus, Mode, code_nav, jumps, lsp, note_tabs, overlays, wake};
use zendo::core::codenav::lsp::State;
use zendo::core::docs::editor;
use zendo::core::docs::find::FindMode;
use zendo::core::shared::lsp::client;
use zendo::core::shared::lsp::shows::Shows;
use zendo::keys;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use zendo::runtime::platform::Driver as App;

fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.on_key(KeyEvent::new(code, modifiers));
    a.tick();
}

/// The find panel shows its Symbols tab (NAV-6).
fn symbols_tab(a: &App) -> bool {
    query::overlays(a).has(overlays::Overlay::Find)
        && query::docs(a).find_view().mode == FindMode::Symbols
}

fn active_tab(a: &App) -> Option<String> {
    note_tabs::tabs(a)
        .and_then(|t| t.active())
        .map(|d| d.path.clone())
}

// NAV-1, NAV-3: a ctrl-click on a name opens its definition in a tab, with the cursor on the name
// of the definition; `read.jump_back` makes the tab of the name active again, at the name.
#[tokio::test]
async fn a_ctrl_click_on_a_name_opens_its_definition_in_a_tab() {
    let p = mock("click", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    let mut a = ready(&p, "").await;
    ctrl_click(&mut a, "Store::new", 2);
    shows(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(active_tab(&a).as_deref(), Some("src/store.rs"));
    assert_eq!(
        read_cursor(&mut a),
        (6, 11),
        "the cursor is on the name of the definition, line 7"
    );
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    shows(&mut a, &p.root, "src/main.rs").await;
    assert_eq!(active_tab(&a).as_deref(), Some("src/main.rs"));
    assert_eq!(
        read_cursor(&mut a),
        (4, 14),
        "the cursor is on `Store` again"
    );
}

// NAV-2, NAV-6, NAV-9: each of the four actions asks the server for the place of its kind: a place
// in another file opens in its tab, a place in the open file is a jump, and more places show in the
// Symbols tab of the find panel, where `enter` opens one.
#[tokio::test]
async fn each_action_asks_the_server_for_its_place() {
    let p = mock("actions", |root| {
        vec![
            (
                "textDocument/definition",
                location(root, "src/store.rs", 6, 11),
            ),
            (
                "textDocument/typeDefinition",
                location(root, "src/store.rs", 8, 5),
            ),
            (
                "textDocument/implementation",
                location(root, "src/main.rs", 1, 11),
            ),
            (
                "textDocument/references",
                json!([
                    location(root, "src/main.rs", 4, 12),
                    location(root, "src/store.rs", 10, 8)
                ]),
            ),
        ]
    });
    let keys = "[keys.code]\ntype_definition = \"f11\"\nimplementations = \"shift-f11\"\nreferences = \"shift-f12\"\n";
    let mut a = ready(&p, keys).await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    assert_eq!(read_cursor(&mut a), (4, 14));
    each_jump_goes_and_comes_back(&mut a, &p.root).await;
    the_uses_show_in_the_symbols_tab(&mut a, &p.root).await;
}

/// The definition, the type definition and the implementation each jump to their place, and
/// `read.jump_back` comes back to the name.
async fn each_jump_goes_and_comes_back(a: &mut App, root: &Path) {
    let cases = [
        (KeyCode::F(12), KeyModifiers::NONE, "src/store.rs", (6, 11)),
        (KeyCode::F(11), KeyModifiers::NONE, "src/store.rs", (8, 5)),
        (KeyCode::F(11), KeyModifiers::SHIFT, "src/main.rs", (1, 11)),
    ];
    for (code, modifiers, doc, at) in cases {
        let before = jumps::landing(a);
        press(a, code, modifiers);
        until(a, &format!("the jump to {doc}"), |a| {
            query::docs(a).library_view().current == Some(&query::cfg(a).root.join(doc))
                && query::docs(a).library_view().opening.is_none()
                && jumps::landing(a) != before
        })
        .await;
        assert_eq!(read_cursor(a), at, "{code:?} {modifiers:?}");
        press(a, KeyCode::Left, KeyModifiers::ALT);
        shows(a, root, "src/main.rs").await;
        assert_eq!(
            read_cursor(a),
            (4, 14),
            "back at the name after {code:?} {modifiers:?}"
        );
    }
}

/// The references show in the Symbols tab of the find panel: `esc` closes the panel, and nothing
/// opens; `enter` opens the place of a row.
async fn the_uses_show_in_the_symbols_tab(a: &mut App, root: &Path) {
    // `esc` closes the panel, and nothing opens.
    press(a, KeyCode::F(12), KeyModifiers::SHIFT);
    until(a, "the Symbols tab", symbols_tab).await;
    key(a, KeyCode::Esc);
    assert!(!symbols_tab(a));
    assert_eq!(current(a, root), "src/main.rs");
    press(a, KeyCode::F(12), KeyModifiers::SHIFT);
    until(a, "the Symbols tab", symbols_tab).await;
    let rows = draw(a, 160, 30);
    assert!(
        rows.iter().any(|r| r.contains("uses of Store")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("src/main.rs:5") && r.contains("let _ = Store::new();")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|r| r.contains("src/store.rs:11") && r.contains("Store")),
        "{rows:#?}"
    );
    key(a, KeyCode::Down);
    key(a, KeyCode::Enter);
    a.tick();
    shows(a, root, "src/store.rs").await;
    assert_eq!(read_cursor(a), (10, 8));
    assert!(!symbols_tab(a), "the panel closed");
}

// NAV-4, NAV-7: while the server of the active checkout reads the code, the right end of the tab
// row shows its name, its progress and an animation that moves; a ctrl-click on a name waits and
// opens no place, and `esc` cancels the request.
#[tokio::test]
async fn the_progress_of_the_server_shows_in_the_tab_row() {
    let p = Mock::new(
        "progress",
        json!({"progress": [{"title": "Indexing", "percents": [42], "end": false}], "silent": ["textDocument/definition"]}),
    );
    let mut a = p.app();
    // The clock moves only by the test, from before the handshake: a stall of the machine between
    // the handshake and the first progress does not end the wait for the first indexing (NAV-40).
    a.freeze();
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    until(&mut a, "the server reads at 42 %", |a| {
        matches!(
            rust(a, &query::cfg(a).root),
            State::Reading {
                percent: Some(42),
                ..
            }
        )
    })
    .await;
    assert!(matches!(lsp::shows(&a), Some(Shows::Reading { .. })));
    ctrl_click(&mut a, "fn main", 4);
    // The flash line says it as the request goes: it shows for a few seconds only.
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(flash.starts_with("rust-analyzer reads the code"), "{flash}");
    until(&mut a, "the request of the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    })
    .await;
    let now = query::now(&a);
    let first = tab_row(&mut a, now);
    let later = app::At {
        instant: now.instant + Duration::from_millis(300),
        local: now.local,
    };
    let second = tab_row(&mut a, later);
    assert!(
        first.trim_end().ends_with("rust-analyzer 42%")
            && second.trim_end().ends_with("rust-analyzer 42%"),
        "{first}\n{second}"
    );
    assert_ne!(first, second, "the animation moves");
    assert!(
        wake::frame_wait(&a).is_some(),
        "the loop draws the animation"
    );
    // TABS-12: in a narrow note pane the server takes its short form, and the active tab shows.
    let narrow = draw(&mut a, 40, 20);
    assert!(
        narrow[1].contains("main.rs")
            && narrow[1].trim_end().ends_with("42%")
            && !narrow[1].contains("rust-analyzer"),
        "{narrow:#?}"
    );
    assert_eq!(current(&a, &p.root), "src/main.rs", "no place opened");
    key(&mut a, KeyCode::Esc);
    until(&mut a, "the cancel of the request", |_| {
        p.log().iter().any(|m| m["method"] == "$/cancelRequest")
    })
    .await;
    assert_eq!(current(&a, &p.root), "src/main.rs");
}

// NAV-5: a ctrl-click on a link in a code file opens the link, and the server gets no request.
#[tokio::test]
async fn a_link_under_the_pointer_wins_over_the_server() {
    let p = mock("link", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    fs::write(
        p.root.join("src/main.rs"),
        format!("// see src/store.rs:3\n{MAIN}"),
    )
    .unwrap();
    let mut a = ready(&p, "").await;
    ctrl_click(&mut a, "src/store.rs:3", 4);
    shows(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(read_cursor(&mut a).0, 2, "the line of the link");
    assert!(
        !p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition"),
        "no request"
    );
}

// NAV-1, NAV-10: in write mode a name shows as its source, with no added char, and a ctrl-click on
// it opens its definition; the way back leads to the name.
#[tokio::test]
async fn a_ctrl_click_in_write_mode_opens_the_definition() {
    let p = mock("write", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    let mut a = ready(&p, "").await;
    let read_row = draw(&mut a, 120, 30)
        .into_iter()
        .find(|r| r.contains("Store::new"))
        .expect("the row of the name");
    key(&mut a, KeyCode::Char('i'));
    a.tick();
    assert_eq!(query::docs(&a).writer().mode(), Mode::Write);
    let rows = draw(&mut a, 120, 30);
    let row = rows
        .iter()
        .find(|r| r.contains("Store::new"))
        .expect("the row of the name");
    assert!(
        row.contains("    let _ = Store::new();") && !row.contains('[') && !row.contains('`'),
        "{row}"
    );
    assert_eq!(
        row.trim_end(),
        read_row.trim_end(),
        "the same row as in read mode"
    );
    ctrl_click(&mut a, "Store::new", 2);
    shows(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(read_cursor(&mut a), (6, 11));
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    shows(&mut a, &p.root, "src/main.rs").await;
    assert_eq!(
        read_cursor(&mut a),
        (4, 14),
        "back at the name that the click put the cursor on"
    );
}

// NAV-2, TABS-16, HIST-2, seam 4 (step 13): a definition that opens from write mode ends write
// mode as `done` does: the typed text is saved, the read cursor takes the char of the write cursor
// on the name, and the way back leads there.
#[tokio::test]
async fn a_definition_from_write_mode_saves_the_typed_text() {
    let p = mock("write-saves", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    let mut a = ready(&p, "").await;
    key(&mut a, KeyCode::Char('i'));
    a.tick();
    // A space at the end of the first line: the places of the names stay.
    a.editor(editor::Msg::Cursor { row: 0, col: 99 });
    typ(&mut a, " ");
    ctrl_click(&mut a, "Store::new", 2);
    shows(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(query::docs(&a).writer().mode(), Mode::Read);
    let main = fs::read_to_string(p.root.join("src/main.rs")).unwrap();
    assert!(
        main.lines().next().is_some_and(|l| l.ends_with(' ')),
        "{main}"
    );
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    shows(&mut a, &p.root, "src/main.rs").await;
    assert_eq!(
        read_cursor(&mut a),
        (4, 14),
        "back at the name of the write cursor"
    );
}

// NAV-8: when the server knows no place, the flash line says so and nothing opens.
#[tokio::test]
async fn no_place_is_said_in_the_flash_line() {
    let p = mock("none", |_| Vec::new());
    let mut a = ready(&p, "").await;
    ctrl_click(&mut a, "Store::new", 2);
    let said = |a: &App| query::status(a).view().said.unwrap_or_default();
    until(
        &mut a,
        "the word that the server knows no definition",
        |a| said(a).contains("knows no definition"),
    )
    .await;
    assert_eq!(current(&a, &p.root), "src/main.rs");
    assert_eq!(
        note_tabs::tabs(&a).map(|t| t.docs().len()),
        Some(1),
        "no new tab"
    );
}

// NAV-7: a change of the tab cancels the request that waits, and its late answer opens nothing:
// the server answers in order, so once the answer of a later request opened its place, the late
// answer came before it and was dropped.
#[tokio::test]
async fn a_change_of_the_tab_cancels_the_request_that_waits() {
    let p = mock("cancel", |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/store.rs", 6, 11),
        )]
    });
    let mut script: Value =
        serde_json::from_str(&fs::read_to_string(p.dir.join("script.json")).unwrap()).unwrap();
    script["hold"] = json!(["textDocument/definition"]);
    let later = json!({"method": "textDocument/typeDefinition", "file": "src/other.rs", "result": location(&p.root, "src/other.rs", 0, 3)});
    script["answers"].as_array_mut().unwrap().push(later);
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    fs::write(p.root.join("src/other.rs"), "fn other() {}\n").unwrap();
    let mut a = ready(&p, "[keys.code]\ntype_definition = \"f11\"\n").await;
    ctrl_click(&mut a, "Store::new", 2);
    until(&mut a, "the request of the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    })
    .await;
    a.open_file(p.root.join("src/other.rs"));
    until(&mut a, "the cancel of the request", |_| {
        p.log().iter().any(|m| m["method"] == "$/cancelRequest")
    })
    .await;
    until(&mut a, "the answer of the mock to the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["sent"] == "textDocument/definition")
    })
    .await;
    shows(&mut a, &p.root, "src/other.rs").await;
    press(&mut a, KeyCode::F(11), KeyModifiers::NONE);
    until(&mut a, "the landing of the jump", |a| {
        jumps::landing(a).is_some()
    })
    .await;
    assert_eq!(
        current(&a, &p.root),
        "src/other.rs",
        "the late answer opened nothing"
    );
    assert_eq!(
        read_cursor(&mut a),
        (0, 3),
        "the later request opened its place"
    );
}

// NAV-21: while the pane `code` applies, the help shows its keys above the keys of read mode; in
// a file of no server it shows none.
#[tokio::test]
async fn the_help_shows_the_keys_of_code_while_they_apply() {
    let p = mock("help", |_| Vec::new());
    fs::write(p.root.join("a.md"), "# A\n\nsome text\n").unwrap();
    let mut a = ready(&p, "").await;
    draw(&mut a, 120, 40);
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    let rows = draw(&mut a, 120, 40).join("\n");
    let (code, read) = (
        rows.find("CODE").expect("the keys of code"),
        rows.find("READ").expect("the keys of read"),
    );
    assert!(
        code < read && rows.contains("g d · f12       the definition of the"),
        "{rows}"
    );
    key(&mut a, KeyCode::Esc);
    a.open_file(p.root.join("a.md"));
    shows(&mut a, &p.root, "a.md").await;
    press(&mut a, KeyCode::F(1), KeyModifiers::NONE);
    let rows = draw(&mut a, 120, 40).join("\n");
    assert!(rows.contains("READ") && !rows.contains("CODE"), "{rows}");
}

/// zendo with a mock whose definition of `Store` is `src/other.rs` and waits for a cancel, and
/// whose type definition anywhere is line 9 of `src/store.rs` (key `f11`), with `src/main.rs` in
/// the note pane in read mode, or in write mode where `write`.
async fn holding(name: &str, write: bool) -> (Mock, App) {
    let p = mock(name, |root| {
        vec![(
            "textDocument/definition",
            location(root, "src/other.rs", 0, 3),
        )]
    });
    let mut script: Value =
        serde_json::from_str(&fs::read_to_string(p.dir.join("script.json")).unwrap()).unwrap();
    script["hold"] = json!(["textDocument/definition"]);
    let later = json!({"method": "textDocument/typeDefinition", "result": location(&p.root, "src/store.rs", 8, 5)});
    script["answers"].as_array_mut().unwrap().push(later);
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    fs::write(p.root.join("src/other.rs"), "fn other() {}\n").unwrap();
    let mut a = ready(&p, "[keys.code]\ntype_definition = \"f11\"\n").await;
    if write {
        key(&mut a, KeyCode::Char('i'));
        a.tick();
    }
    (p, a)
}

/// `holding` after a ctrl-click on `Store` in read mode: the request waits.
async fn waiting(name: &str) -> (Mock, App) {
    let (p, mut a) = holding(name, false).await;
    ctrl_click(&mut a, "Store::new", 2);
    until(&mut a, "the request of the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    })
    .await;
    (p, a)
}

/// The mock got a cancel and sent its held answer.
async fn cancelled(p: &Mock, a: &mut App) {
    until(a, "the cancel of the request", |_| {
        p.log().iter().any(|m| m["method"] == "$/cancelRequest")
    })
    .await;
    until(a, "the answer of the mock to the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["sent"] == "textDocument/definition")
    })
    .await;
}

/// The late answer was dropped: the server answers in order, so once the answer of a later request
/// (`f11`, from the note pane) opened `src/store.rs`, the late answer came before it, and no tab of
/// `src/other.rs`, its place, opened.
async fn dropped(p: &Mock, a: &mut App) {
    draw(a, 120, 30);
    press(a, KeyCode::F(11), KeyModifiers::NONE);
    shows(a, &p.root, "src/store.rs").await;
    assert_eq!(read_cursor(a), (8, 5), "the later request opened its place");
    let tabs: Vec<String> = note_tabs::tabs(a)
        .map(|t| t.docs().iter().map(|d| d.path.clone()).collect())
        .unwrap_or_default();
    assert!(
        !tabs.iter().any(|t| t.ends_with("other.rs")),
        "the late answer opened nothing: {tabs:?}"
    );
}

// NAV-7: while a request waits, a start of write mode, the float of a new note or typing in the
// chat cancels it: its late place ends no writing and takes no keys.
#[tokio::test]
async fn writing_the_float_or_the_chat_cancels_the_request_that_waits() {
    let (p, mut a) = waiting("leave-write").await;
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "zz");
    cancelled(&p, &mut a).await;
    assert_eq!(
        (query::docs(&a).writer().mode(), current(&a, &p.root)),
        (Mode::Write, "src/main.rs".to_string())
    );
    assert!(
        query::docs(&a).writer().editor().text().contains("zz"),
        "the text that the user typed stays in write mode"
    );
    dropped(&p, &mut a).await;
    let (p, mut a) = waiting("leave-float").await;
    press(&mut a, KeyCode::Char('n'), KeyModifiers::ALT);
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float opened"
    );
    typ(&mut a, "a note");
    cancelled(&p, &mut a).await;
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float stays"
    );
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert!(
        query::docs(&a).writer().float().is_none(),
        "esc closed the float"
    );
    dropped(&p, &mut a).await;
    let (p, mut a) = waiting("leave-chat").await;
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "a question");
    cancelled(&p, &mut a).await;
    assert_eq!(
        (query::focus(&a), current(&a, &p.root)),
        (Focus::Claude, "src/main.rs".to_string())
    );
    assert!(!symbols_tab(&a));
    a.focus_on(Focus::Note);
    dropped(&p, &mut a).await;
}

// NAV-7: an edit of the text in write mode cancels the request that the user made in write mode:
// its place counts in the text before the edit, and its late answer ends no writing.
#[tokio::test]
async fn an_edit_cancels_the_request_of_write_mode() {
    let (p, mut a) = holding("edit", true).await;
    ctrl_click(&mut a, "Store::new", 2);
    until(&mut a, "the request of the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    })
    .await;
    typ(&mut a, "zz");
    cancelled(&p, &mut a).await;
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "write mode stays"
    );
    dropped(&p, &mut a).await;
}

// NAV-7: `esc` in write mode cancels the request that waits, and write mode stays.
#[tokio::test]
async fn esc_in_write_mode_cancels_the_request_that_waits() {
    let (p, mut a) = holding("esc-write", true).await;
    ctrl_click(&mut a, "Store::new", 2);
    until(&mut a, "the request of the definition", |_| {
        p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    })
    .await;
    key(&mut a, KeyCode::Esc);
    cancelled(&p, &mut a).await;
    assert_eq!(
        query::docs(&a).writer().mode(),
        Mode::Write,
        "esc only cancelled"
    );
    assert_eq!(current(&a, &p.root), "src/main.rs");
    dropped(&p, &mut a).await;
}

/// zendo with the Symbols tab of the `n` uses of `Store` that the mock gives, over `src/main.rs`.
async fn listed(name: &str, n: u32) -> (Mock, App) {
    listed_with(name, n, "").await
}

/// `listed` with the keys `keys` of the config.
async fn listed_with(name: &str, n: u32, keys: &str) -> (Mock, App) {
    let p = mock(name, move |root| {
        vec![(
            "textDocument/references",
            json!(
                (0..n)
                    .map(|i| location(root, "src/store.rs", i % 13, 0))
                    .collect::<Vec<_>>()
            ),
        )]
    });
    let mut a = ready(
        &p,
        &format!("[keys.code]\nreferences = \"shift-f12\"\n{keys}"),
    )
    .await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    press(&mut a, KeyCode::F(12), KeyModifiers::SHIFT);
    until(&mut a, "the Symbols tab", symbols_tab).await;
    draw(&mut a, 120, 30);
    (p, a)
}

fn selected(a: &App) -> usize {
    query::docs(a).find_view().sel
}

/// A turn of the wheel or a click at the cell `(x, y)`.
fn mouse(a: &mut App, kind: keys::MouseEventKind, (x, y): (u16, u16)) {
    a.on_mouse(MouseEvent {
        kind,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
    a.tick();
}

/// The cell of the first row of the screen that shows `text`.
fn cell_of(a: &mut App, text: &str) -> (u16, u16) {
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        rows[y][..rows[y].find(text).unwrap()].chars().count() as u16,
        y as u16,
    )
}

// NAV-6, FIND-79, FIND-80: in the Symbols tab a page key moves the selection by the rows of the
// list, `end` and `home` to the last and the first place, and a turn of the wheel by several places.
#[tokio::test]
async fn the_symbols_tab_moves_by_pages_and_the_wheel() {
    use zendo::keys::MouseEventKind;
    let (_p, mut a) = listed("pages", 60).await;
    assert_eq!(selected(&a), 0);
    key(&mut a, KeyCode::PageDown);
    let page = selected(&a);
    assert!(page > 5, "a page of rows: {page}");
    key(&mut a, KeyCode::PageDown);
    key(&mut a, KeyCode::PageUp);
    assert_eq!(selected(&a), page);
    key(&mut a, KeyCode::PageUp);
    assert_eq!(selected(&a), 0);
    key(&mut a, KeyCode::End);
    assert_eq!(selected(&a), 59);
    key(&mut a, KeyCode::Home);
    assert_eq!(selected(&a), 0);
    let at = cell_of(&mut a, "src/store.rs:1");
    mouse(&mut a, MouseEventKind::ScrollDown, at);
    assert!(
        selected(&a) > 1,
        "a turn moves several places: {}",
        selected(&a)
    );
}

// NAV-6, FIND-78: a click on a row of the Symbols tab opens its place, a click off the panel closes
// it.
#[tokio::test]
async fn a_click_on_a_row_opens_its_place_and_a_click_off_the_panel_closes_it() {
    use zendo::keys::{MouseButton, MouseEventKind};
    let (p, mut a) = listed("click-list", 3).await;
    let off = (0, 29);
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), off);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), off);
    assert!(!symbols_tab(&a), "a click off the panel closes it");
    assert_eq!(current(&a, &p.root), "src/main.rs");
    press(&mut a, KeyCode::F(12), KeyModifiers::SHIFT);
    until(&mut a, "the Symbols tab", symbols_tab).await;
    let row = cell_of(&mut a, "src/store.rs:3");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), row);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), row);
    shows(&mut a, &p.root, "src/store.rs").await;
    assert_eq!(read_cursor(&mut a), (2, 0));
}

// code-keys.md, NAV-18: in write mode a key of `code` that write mode has keeps its action of
// write mode; in read mode it asks the server.
#[tokio::test]
async fn write_mode_keeps_its_keys() {
    let p = mock("own-keys", |_| Vec::new());
    let mut a = ready(&p, "[keys.code]\nreferences = \"ctrl-y\"\n").await;
    let asked = |p: &Mock| {
        p.log()
            .iter()
            .filter(|m| m["method"] == "textDocument/references")
            .count()
    };
    key(&mut a, KeyCode::Char('i'));
    press(&mut a, KeyCode::Char('y'), KeyModifiers::CONTROL);
    // A request goes in the step of its key: none waits, so none went.
    assert_eq!(code_nav::waits(&a), None, "ctrl-y is redo in write mode");
    key(&mut a, KeyCode::Esc);
    a.tick();
    draw(&mut a, 120, 30);
    press(&mut a, KeyCode::Char('y'), KeyModifiers::CONTROL);
    until(&mut a, "the request of the definition", |_| asked(&p) == 1).await;
}

// NAV-1: a ctrl-click right of the end of a line asks nothing, in read mode and in write mode; a
// ctrl-click on a name asks.
#[tokio::test]
async fn a_ctrl_click_past_the_end_of_a_line_asks_nothing() {
    let p = mock("past-end", |_| Vec::new());
    let mut a = ready(&p, "").await;
    let asked = |p: &Mock| {
        p.log()
            .into_iter()
            .filter(|m| m["method"] == "textDocument/definition")
            .map(|m| m["params"]["position"].clone())
            .collect::<Vec<_>>()
    };
    for write in [false, true] {
        if write {
            key(&mut a, KeyCode::Char('i'));
            a.tick();
        }
        ctrl_click(&mut a, "Store::new();", 20);
        // A request goes in the step of its click: none waits, so none went.
        assert_eq!(
            code_nav::waits(&a),
            None,
            "past the end asks nothing, write mode {write}"
        );
        ctrl_click(&mut a, "Store::new();", 2);
        assert_eq!(
            code_nav::waits(&a),
            Some(client::Kind::Definition),
            "the click on the name asks, write mode {write}"
        );
        until(&mut a, "the request of the ctrl-click on the name", |_| {
            asked(&p).len() > usize::from(write)
        })
        .await;
        let on_name = |at: &serde_json::Value| {
            at["line"] == 4
                && at["character"]
                    .as_u64()
                    .is_some_and(|c| (12..17).contains(&c))
        };
        let all = asked(&p);
        assert!(
            all.len() == usize::from(write) + 1 && all.iter().all(on_name),
            "the request of the name, write mode {write}: {all:?}"
        );
    }
}

// NAV-2: an action whose place under the cursor zendo does not know yet, as right after write mode
// ends and before the next frame, says so in the flash line and asks nothing. The test makes that
// case with `i`, `esc` and F12 and no draw between: it rests on the rows of read mode being mapped
// only at the next draw; a change of that cache needs another way to make the case.
#[tokio::test]
async fn an_action_with_no_known_place_says_so() {
    let p = mock("unknown", |_| Vec::new());
    let mut a = ready(&p, "").await;
    key(&mut a, KeyCode::Char('i'));
    a.tick();
    key(&mut a, KeyCode::Esc);
    a.tick();
    press(&mut a, KeyCode::F(12), KeyModifiers::NONE);
    let said = query::status(&a).view().said.unwrap_or_default();
    assert!(said.contains("not known yet"), "{said}");
    assert!(
        !p.log()
            .iter()
            .any(|m| m["method"] == "textDocument/definition")
    );
}

// NAV-6, KEYMAP-3: a page key of `[read]` that the find panel takes comes before a global action
// with the same key over the panel.
#[tokio::test]
async fn a_read_key_of_the_list_comes_before_a_global_key() {
    let (_p, mut a) = listed_with("read-key", 60, "[keys.read]\npage_down = \"ctrl-q\"\n").await;
    press(&mut a, KeyCode::Char('q'), KeyModifiers::CONTROL);
    assert!(!query::quit(&a), "ctrl-q pages the list and does not quit");
    assert!(selected(&a) > 1, "a page: {}", selected(&a));
}

// NAV-6: in a narrow panel the list stands over the preview, and a page key moves the selection by
// the rows of the list, not of the preview.
#[tokio::test]
async fn a_page_of_a_narrow_panel_is_the_rows_of_its_list() {
    let (_p, mut a) = listed("narrow-page", 60).await;
    let rows = draw(&mut a, 90, 31);
    let shown = rows.iter().filter(|r| r.contains("src/store.rs:")).count();
    assert!(shown > 3, "{rows:#?}");
    key(&mut a, KeyCode::PageDown);
    assert_eq!(selected(&a), shown, "a page of the rows of the list");
}

// NAV-6, NAV-7: a global key that changes the agent session closes the Symbols tab, with the find
// panel that code opened: its places are of the checkout of the session before.
#[tokio::test]
async fn the_list_closes_when_the_user_changes_the_session() {
    let (_p, mut a) = listed("leave-list", 3).await;
    press(&mut a, KeyCode::F(7), KeyModifiers::ALT);
    assert_eq!(query::state(&a).session, 1);
    assert!(
        !query::overlays(&a).has(overlays::Overlay::Find),
        "the panel closed"
    );
    assert!(query::docs(&a).find_view().tab.is_none());
    assert_eq!(
        query::focus(&a),
        Focus::Claude,
        "the focus of the new session, not the one under the panel"
    );
}

// NAV-7: the find panel that opens while a request waits cancels it: its place would open under
// the panel.
#[tokio::test]
async fn the_find_panel_cancels_the_request_that_waits() {
    let (p, mut a) = waiting("leave-find").await;
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert!(query::overlays(&a).has(overlays::Overlay::Find));
    cancelled(&p, &mut a).await;
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert_eq!(current(&a, &p.root), "src/main.rs", "nothing opened");
    dropped(&p, &mut a).await;
}
