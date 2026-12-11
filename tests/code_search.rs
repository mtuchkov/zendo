//! The searches of code (docs/zendo/panes/code-search.md) and the occurrences of a name
//! (docs/zendo/panes/code-occurrences.md), against the mock language server: the uses, the calls
//! and the symbols of the project in the Symbols tab of the find panel, and the backgrounds of the
//! occurrences of the name under the cursor.
mod common;
use common::lsp::*;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;
use zendo::core::app::FindMode;
use zendo::core::app::overlays::Overlay;
use zendo::runtime::Driver as App;

/// `src/main.rs` of the searches: `Store` on line 4, `open` defined on line 8 and called on lines
/// 5 and 11.
const CALLS: &str = "mod store;\nuse store::Store;\n\nfn main() {\n    let _ = Store::new();\n    open();\n}\n\nfn open() {}\n\nfn other() {\n    open();\n}\n";

/// A repository with `src/main.rs` and `src/store.rs`, and a mock server with the answers
/// `answers` of the repository.
fn searches(name: &str, answers: impl Fn(&Path) -> Vec<Value>, extra: Value) -> Mock {
    let p = mock(name, |_| Vec::new());
    let mut script = json!({"answers": answers(&p.root), "log": p.dir.join("log")});
    script.as_object_mut().unwrap().extend(extra.as_object().cloned().unwrap_or_default());
    std::fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    std::fs::write(p.root.join("src/main.rs"), CALLS).unwrap();
    p
}

/// An item of the call hierarchy of the function `name` whose name is at the line `line` of
/// `src/main.rs`, from the char 3.
fn item(root: &Path, name: &str, line: u32) -> Value {
    let range = location(root, "src/main.rs", line, 3)["range"].clone();
    json!({"name": name, "kind": 12, "detail": format!("fn {name}()"), "uri": uri(&root.join("src/main.rs")), "range": range, "selectionRange": range})
}

/// A call from the function `from` at the line `line` of `src/main.rs`, at the char 4.
fn call_from(root: &Path, from: &str, at: u32, line: u32) -> Value {
    json!({"from": item(root, from, at), "fromRanges": [location(root, "src/main.rs", line, 4)["range"]]})
}

/// The answers of the uses of `Store`, of the item of `open` and of its two callers, and of the
/// next level: the two callers of `main`.
fn uses_and_calls(root: &Path) -> Vec<Value> {
    let uses = json!([location(root, "src/main.rs", 4, 12), location(root, "src/store.rs", 6, 11), location(root, "src/store.rs", 10, 8)]);
    vec![
        json!({"method": "textDocument/references", "file": "src/main.rs", "line": 4, "character": 14, "result": uses}),
        json!({"method": "textDocument/prepareCallHierarchy", "file": "src/main.rs", "line": 8, "character": 4, "result": [item(root, "open", 8)]}),
        json!({"method": "callHierarchy/incomingCalls", "item": "open", "result": [call_from(root, "main", 3, 5), call_from(root, "other", 10, 11)]}),
        json!({"method": "callHierarchy/incomingCalls", "item": "main", "result": [call_from(root, "start", 1, 1), call_from(root, "run", 2, 2)]}),
    ]
}

fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.on_key(KeyEvent::new(code, modifiers));
    a.tick();
}

/// The keys `g` and then `second`, a sequence of the pane `code`.
fn g(a: &mut App, second: char) {
    key(a, KeyCode::Char('g'));
    let shift = if second.is_uppercase() { KeyModifiers::SHIFT } else { KeyModifiers::NONE };
    press(a, KeyCode::Char(second), shift);
}

/// The find panel shows its Symbols tab.
fn symbols_tab(a: &App) -> bool {
    a.overlays.has(Overlay::Find) && a.docs.files().find().mode() == FindMode::Symbols
}

/// The rows of the Symbols tab: the name and the place of each.
fn rows(a: &App) -> Vec<(String, String, usize)> {
    let tab = a.docs.files().find().symbols().map(|t| t.rows().to_vec()).unwrap_or_default();
    tab.into_iter().map(|r| (r.name, r.place.path.file_name().unwrap().to_string_lossy().into_owned(), r.place.line)).collect()
}

/// The preview of the find panel shows the place of the selected row: its file around its line.
async fn previews(a: &mut App) {
    let wanted = |a: &App| {
        let find = a.docs.files().find();
        find.items().get(find.sel()).map(|i| (i.path.clone(), i.snippets[0].line))
    };
    let shown = |a: &App| {
        let find = a.docs.files().find();
        find.preview().map(|n| n.path.clone()).zip(find.preview_rows().map(|(_, line)| line))
    };
    until_long(a, |a| wanted(a).is_some() && shown(a) == wanted(a)).await;
}

/// The cell under the char `at` of the first row of a frame of 160 by 30 that shows `text`.
fn cell_of(a: &mut App, text: &str, at: usize) -> (u16, u16) {
    let rows = draw(a, 160, 30);
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    ((rows[y][..rows[y].find(text).unwrap()].chars().count() + at) as u16, y as u16)
}

fn click(a: &mut App, (x, y): (u16, u16)) {
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x, row: y, modifiers: KeyModifiers::NONE });
    }
    a.tick();
}

// NAV-29, NAV-30: the acceptance test of code-search.md. `g r` on `Store` shows its three uses in
// the Symbols tab, each with its preview; after the panel closes, `g c` on `open` shows its two
// callers, and `enter` opens the first; the panel of `global.find` has its four modes and no
// Symbols tab.
#[tokio::test]
async fn the_uses_of_a_name_open_in_the_symbols_tab() {
    let p = searches("uses", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    g(&mut a, 'r');
    until_long(&mut a, symbols_tab).await;
    assert_eq!(rows(&a), [("Store".into(), "main.rs".into(), 4), ("Store".into(), "store.rs".into(), 6), ("Store".into(), "store.rs".into(), 10)]);
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("uses of Store") && screen.contains("Symbols 3") && screen.contains("src/store.rs:11"), "{screen}");
    for _ in 0..3 {
        previews(&mut a).await;
        key(&mut a, KeyCode::Down);
    }
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("pub fn new() -> Store {"), "the preview shows the place in its file: {screen}");
    key(&mut a, KeyCode::Esc);
    assert!(!a.overlays.has(Overlay::Find));
    click_on(&mut a, "fn open", 4, KeyModifiers::NONE);
    g(&mut a, 'c');
    until_long(&mut a, symbols_tab).await;
    assert_eq!(rows(&a), [("main".into(), "main.rs".into(), 5), ("other".into(), "main.rs".into(), 11)]);
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("callers of open") && screen.contains("F  main  fn main()") && screen.contains("src/main.rs:6"), "{screen}");
    previews(&mut a).await;
    key(&mut a, KeyCode::Down);
    previews(&mut a).await;
    key(&mut a, KeyCode::Up);
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert!(!a.overlays.has(Overlay::Find), "enter closed the panel");
    until_long(&mut a, |a| zendo::core::app::jumps::landing(a) == Some(6)).await;
    assert_eq!(read_cursor(&mut a), (5, 4), "the first call, in `main`");
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert!(a.overlays.has(Overlay::Find) && a.docs.files().find().symbols().is_none());
    let modes = draw(&mut a, 160, 30).into_iter().find(|r| r.contains("Notes")).unwrap_or_default();
    assert!(modes.contains("Docs") && modes.contains("Code") && modes.contains("All") && !modes.contains("Symbols"), "{modes}");
}

// NAV-29, NAV-37: the acceptance test of code-search.md. `g s` opens the Symbols tab with a query;
// `sto` finds `Store` of the project, and `[deps]` adds `String` of `std`.
#[tokio::test]
async fn the_symbols_tab_finds_a_struct_and_the_dependencies_on_demand() {
    let store = |root: &Path| json!({"name": "Store", "kind": 23, "containerName": "a::store", "location": location(root, "src/store.rs", 6, 11)});
    let string = |root: &Path| json!({"name": "String", "kind": 23, "containerName": "std::string", "location": location(root, "std/string.rs", 3, 11)});
    let answers = |root: &Path| {
        vec![
            json!({"method": "workspace/symbol", "query": "sto", "scope": "workspace", "result": [store(root)]}),
            json!({"method": "workspace/symbol", "query": "sto", "scope": "workspaceAndDependencies", "result": [store(root), string(root)]}),
        ]
    };
    let p = searches("symbols", answers, json!({}));
    let mut a = ready(&p, "").await;
    g(&mut a, 's');
    assert!(symbols_tab(&a), "the tab opens at once");
    assert!(draw(&mut a, 160, 30).join("\n").contains("[deps]"));
    typ(&mut a, "sto");
    until_long(&mut a, |a| rows(a).len() == 1).await;
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("S  Store  a::store") && !screen.contains("std::string"), "{screen}");
    let deps = cell_of(&mut a, "[deps]", 1);
    click(&mut a, deps);
    until_long(&mut a, |a| rows(a).len() == 2).await;
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("S  Store") && screen.contains("S  String  std::string"), "{screen}");
    let asked = p.log().into_iter().filter(|m| m["method"] == "workspace/symbol" && m["params"]["query"] == "sto").map(|m| m["params"]["searchScope"].clone()).collect::<Vec<_>>();
    assert_eq!(asked, [json!("workspace"), json!("workspaceAndDependencies")]);
}

// NAV-33, NAV-36: `g c` on the function where a call opened shows the next level of the calls,
// from the item of that function; the place of the call opened as a move of the history, so the
// way back leads to `open` again.
#[tokio::test]
async fn the_calls_go_one_level_at_a_time() {
    let p = searches("levels", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "fn open", 4, KeyModifiers::NONE);
    g(&mut a, 'c');
    until_long(&mut a, symbols_tab).await;
    key(&mut a, KeyCode::Enter);
    a.tick();
    until_long(&mut a, |a| zendo::core::app::jumps::landing(a) == Some(6)).await;
    let prepared = |p: &Mock| p.log().iter().filter(|m| m["method"] == "textDocument/prepareCallHierarchy").count();
    assert_eq!(prepared(&p), 1);
    g(&mut a, 'c');
    until_long(&mut a, symbols_tab).await;
    assert_eq!(rows(&a), [("start".into(), "main.rs".into(), 1), ("run".into(), "main.rs".into(), 2)], "the callers of `main`");
    assert!(draw(&mut a, 160, 30).join("\n").contains("callers of main"));
    assert_eq!(prepared(&p), 1, "the next level asks with the item of `main`");
    key(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Left, KeyModifiers::ALT);
    cursor_comes(&mut a, (8, 4)).await;
}

// NAV-33: after an edit of the file where a call opened, `g c` asks the name under the cursor
// again, not the next level.
#[tokio::test]
async fn an_edit_ends_the_place_of_a_call() {
    let p = searches("level-edit", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "fn open", 4, KeyModifiers::NONE);
    g(&mut a, 'c');
    until_long(&mut a, symbols_tab).await;
    key(&mut a, KeyCode::Enter);
    a.tick();
    until_long(&mut a, |a| zendo::core::app::jumps::landing(a) == Some(6)).await;
    press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
    typ(&mut a, "z");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    draw(&mut a, 160, 30);
    assert_eq!(read_cursor(&mut a).0, 5, "still on the line of the call");
    let prepared = |p: &Mock| p.log().iter().filter(|m| m["method"] == "textDocument/prepareCallHierarchy").count();
    g(&mut a, 'c');
    until_long(&mut a, |_| prepared(&p) == 2).await;
    assert!(!p.log().iter().any(|m| m["method"] == "callHierarchy/incomingCalls" && m["params"]["item"]["name"] == "main"), "no next level");
}

/// Wait until the read cursor is at `want`.
async fn cursor_comes(a: &mut App, want: (usize, usize)) {
    for _ in 0..1200 {
        if read_cursor(a) == want {
            return;
        }
        a.tick();
        a.next_message(Duration::from_millis(50)).await;
    }
    panic!("the cursor is at {:?}, not at {want:?}", read_cursor(a));
}

/// The screen of 120 by 30 as cells.
fn frame(a: &mut App) -> ratatui::buffer::Buffer {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    term.backend().buffer().clone()
}

/// The row of the frame that shows `text`, and the cell of its first char.
fn place_of(buf: &ratatui::buffer::Buffer, text: &str) -> (u16, u16) {
    let rows: Vec<String> = (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect();
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (rows[y][..rows[y].find(text).unwrap()].chars().count() as u16, y as u16)
}

/// The rows of the frame as text.
fn texts(buf: &ratatui::buffer::Buffer) -> Vec<String> {
    (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect()).collect()
}

const OCCURRENCES: &str = "fn main() {\n    let x = 1; x += 2; f(x);\n}\n";

/// A mock that gives the three occurrences of `x` on line 1 of `src/main.rs`, the second as a write,
/// for each `x` of the line.
fn occurrences(name: &str, extra: Value) -> Mock {
    let range = |from: u32| json!({"start": {"line": 1, "character": from}, "end": {"line": 1, "character": from + 1}});
    let result = json!([{"range": range(8), "kind": 3}, {"range": range(15), "kind": 3}, {"range": range(25), "kind": 2}]);
    let p = searches(name, move |_| vec![json!({"method": "textDocument/documentHighlight", "file": "src/main.rs", "line": 1, "result": result.clone()})], extra);
    std::fs::write(p.root.join("src/main.rs"), OCCURRENCES).unwrap();
    p
}

// NAV-28: the acceptance test of code-occurrences.md. The cursor rests on the first `x` for
// 300 ms: the second `x`, a write, has the selection color, the third, a read, the dim selection
// color, and the text stays; a move of the cursor off the name takes the backgrounds away.
#[tokio::test]
async fn the_occurrences_of_a_name_have_a_background() {
    let p = occurrences("occurrences", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    let before = texts(&frame(&mut a));
    let due = zendo::core::app::wake::timers(&a).into_iter().find(|(name, _)| *name == "occurrences").and_then(|(_, at)| at);
    assert_eq!(due, Some(a.now().instant + Duration::from_millis(300)), "the rest has a wake 300 ms after the move");
    a.pass(Duration::from_millis(300));
    until_long(&mut a, |a| !zendo::core::app::code_nav::occurrences::shown(a).is_empty()).await;
    let buf = frame(&mut a);
    let t = *zendo::core::app::info::theme(&a);
    let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
    let bg = |dx: u16| buf[(x0 + dx, y)].bg;
    assert_eq!(bg(11), zendo::core::ui::occurrence_bg(&t, true), "the second `x` is written: the selection color");
    assert_eq!(bg(21), zendo::core::ui::occurrence_bg(&t, false), "the third `x` is read: the dim selection color");
    assert_ne!(zendo::core::ui::occurrence_bg(&t, true), zendo::core::ui::occurrence_bg(&t, false));
    for dx in [4, 10, 12, 18, 19, 20, 22] {
        assert!(![zendo::core::ui::occurrence_bg(&t, true), zendo::core::ui::occurrence_bg(&t, false)].contains(&bg(dx)), "the cell {dx} has no background of an occurrence");
    }
    assert_eq!(texts(&buf), before, "the text is the same");
    click_on(&mut a, "let x", 1, KeyModifiers::NONE);
    assert!(zendo::core::app::code_nav::occurrences::shown(&a).is_empty(), "the cursor left the name");
}

// NAV-31, NAV-35: while the server reads the code, the rest of the cursor on a name asks nothing
// and shows nothing, and the Symbols tab says that the server reads the code.
#[tokio::test]
async fn while_the_server_reads_the_code_no_occurrence_shows_and_the_tab_says_so() {
    let p = occurrences("reading", json!({"progress": [{"title": "Indexing", "percents": [42], "end": false}]}));
    let lsp = format!("[lsp.rust]\ncommand = {}\non = [{}]\n", p.command(), json!(p.root));
    let mut a = App::new(p.config_with(&lsp)).unwrap();
    until_long(&mut a, |a| matches!(rust(a, &a.cfg.root), zendo::core::lsp::State::Reading { .. })).await;
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(zendo::core::app::Focus::Note);
    a.tick();
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    assert!(zendo::core::app::wake::timers(&a).into_iter().all(|(name, at)| name != "occurrences" || at.is_none()), "no wake while it reads");
    a.pass(Duration::from_millis(400));
    for _ in 0..10 {
        a.tick();
        a.next_message(Duration::from_millis(30)).await;
    }
    assert!(!p.log().iter().any(|m| m["method"] == "textDocument/documentHighlight"), "nothing is asked");
    assert!(zendo::core::app::code_nav::occurrences::shown(&a).is_empty());
    g(&mut a, 's');
    assert!(symbols_tab(&a));
    let screen = draw(&mut a, 160, 30).join("\n");
    assert!(screen.contains("rust-analyzer reads the code"), "{screen}");
}

// NAV-34: `tab` in the Symbols tab goes to the modes that search the text and back; the tab stays
// until the panel closes.
#[tokio::test]
async fn tab_leaves_the_symbols_tab_and_comes_back() {
    let p = searches("tab", uses_and_calls, json!({}));
    let mut a = ready(&p, "").await;
    click_on(&mut a, "Store::new", 2, KeyModifiers::NONE);
    g(&mut a, 'r');
    until_long(&mut a, symbols_tab).await;
    press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(a.docs.files().find().mode(), FindMode::All);
    press(&mut a, KeyCode::BackTab, KeyModifiers::SHIFT);
    assert!(symbols_tab(&a) && rows(&a).len() == 3, "back with its rows");
    key(&mut a, KeyCode::Esc);
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert_eq!(a.docs.files().find().mode(), FindMode::Docs);
    for _ in 0..4 {
        press(&mut a, KeyCode::Tab, KeyModifiers::NONE);
        assert_ne!(a.docs.files().find().mode(), FindMode::Symbols, "the tab went with the panel");
    }
}

// NAV-28: in write mode the occurrences have their backgrounds too, and an edit takes them away.
#[tokio::test]
async fn the_occurrences_show_in_write_mode_and_go_with_an_edit() {
    let p = occurrences("write", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
    assert_eq!(a.docs.writer().mode(), zendo::core::app::Mode::Write);
    a.pass(Duration::from_millis(300));
    until_long(&mut a, |a| !zendo::core::app::code_nav::occurrences::shown(a).is_empty()).await;
    let buf = frame(&mut a);
    let t = *zendo::core::app::info::theme(&a);
    let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
    assert_eq!((buf[(x0 + 11, y)].bg, buf[(x0 + 21, y)].bg), (zendo::core::ui::occurrence_bg(&t, true), zendo::core::ui::occurrence_bg(&t, false)));
    press(&mut a, KeyCode::Char('y'), KeyModifiers::NONE);
    assert!(zendo::core::app::code_nav::occurrences::shown(&a).is_empty(), "the text changed");
}

// NAV-28: a selection keeps its color over an occurrence, in read mode and in write mode: the
// cursor rests on the second `x` at the start of a selection that holds the third, a read.
#[tokio::test]
async fn a_selection_keeps_its_color_over_an_occurrence() {
    for write in [false, true] {
        let p = occurrences(if write { "selected-write" } else { "selected-read" }, json!({}));
        let mut a = ready(&p, "").await;
        a.freeze();
        click_on(&mut a, "f(x);", 3, KeyModifiers::NONE);
        if write {
            press(&mut a, KeyCode::Char('i'), KeyModifiers::NONE);
        }
        for _ in 0..11 {
            press(&mut a, KeyCode::Left, KeyModifiers::SHIFT);
        }
        a.pass(Duration::from_millis(300));
        until_long(&mut a, |a| !zendo::core::app::code_nav::occurrences::shown(a).is_empty()).await;
        let buf = frame(&mut a);
        let t = *zendo::core::app::info::theme(&a);
        let (x0, y) = place_of(&buf, "let x = 1; x += 2; f(x);");
        assert_eq!(buf[(x0 + 4, y)].bg, zendo::core::ui::occurrence_bg(&t, true), "the first `x`, a write outside the selection (write mode {write})");
        assert_eq!(buf[(x0 + 21, y)].bg, zendo::core::ui::selection_bg(&t, false), "the selection over the third `x` (write mode {write})");
    }
}

// NAV-28: an overlay over the note pane takes the backgrounds of the occurrences away.
#[tokio::test]
async fn an_overlay_takes_the_occurrences_away() {
    let p = occurrences("overlay", json!({}));
    let mut a = ready(&p, "").await;
    a.freeze();
    click_on(&mut a, "let x", 4, KeyModifiers::NONE);
    a.pass(Duration::from_millis(300));
    until_long(&mut a, |a| !zendo::core::app::code_nav::occurrences::shown(a).is_empty()).await;
    press(&mut a, KeyCode::Char('/'), KeyModifiers::ALT);
    assert!(a.overlays.has(Overlay::Find));
    assert!(zendo::core::app::code_nav::occurrences::shown(&a).is_empty(), "the find panel stands over the code");
}

// NAV-29: the request of the symbols of the project that waits is cancelled when the panel closes.
#[tokio::test]
async fn closing_the_panel_cancels_the_symbols_that_wait() {
    let p = searches("symbols-close", |_| Vec::new(), json!({"hold": ["workspace/symbol"]}));
    let mut a = ready(&p, "").await;
    g(&mut a, 's');
    typ(&mut a, "sto");
    let asked = p.logged(|m| m["method"] == "workspace/symbol" && m["params"]["query"] == "sto").await;
    let id = asked["id"].clone();
    let cancel_of = move |m: &Value| m["method"] == "$/cancelRequest" && m["params"]["id"] == id;
    assert!(!p.log().iter().any(&cancel_of), "the request of `sto` waits");
    key(&mut a, KeyCode::Esc);
    a.tick();
    assert!(!a.overlays.has(Overlay::Find));
    until_long(&mut a, |_| p.log().iter().any(&cancel_of)).await;
}
