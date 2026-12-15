//! A repository of a test with the mock language server (ADR 0037): the mock, named
//! `rust-analyzer` by a link, its script and its log, and the config that names it in `[lsp.rust]`.
use super::{
    App, Config, KeyModifiers, Path, PathBuf, Terminal, TestBackend, config, draw, make_repo, until,
};
use crate::common::waits::wait_for_async;
use serde_json::{Value, json};
use std::fs as std_fs;
use std::os::unix::fs as unix_fs;
use zendo::core::app::{Focus, cursor_map, fit, info, lsp};
use zendo::core::lsp::State;
use zendo::core::{app, editor, ui};
use zendo::runtime::test_folder;

/// The folder of a test: the repository `repo` with `Cargo.toml` and `src/main.rs`, and the mock
/// server `bin/rust-analyzer` with the script `script`, whose log is `log`.
pub struct Mock {
    pub dir: PathBuf,
    pub root: PathBuf,
}

impl Mock {
    pub fn new(name: &str, script: Value) -> Mock {
        let dir = test_folder::temp(&format!("zendo-lsp-ui-{name}"));
        let _ = std_fs::remove_dir_all(&dir);
        let root = dir.join("repo");
        make_repo(&root);
        checkout_files(&root);
        std_fs::create_dir_all(dir.join("bin")).unwrap();
        unix_fs::symlink(
            env!("CARGO_BIN_EXE_zendo-mock-lsp"),
            dir.join("bin/rust-analyzer"),
        )
        .unwrap();
        let mut script = script;
        script["log"] = json!(dir.join("log"));
        std_fs::write(dir.join("script.json"), script.to_string()).unwrap();
        Mock { dir, root }
    }

    /// The command of the mock with its script.
    pub fn command(&self) -> Value {
        json!([
            self.dir.join("bin/rust-analyzer"),
            self.dir.join("script.json")
        ])
    }

    /// The config of the run: `[lsp.rust]` with the mock, and the repository in `choice` (`on` or
    /// `off`).
    pub fn config(&self, choice: &str) -> Config {
        self.config_with(&format!(
            "[lsp.rust]\ncommand = {}\n{choice} = [{}]\n",
            self.command(),
            json!(self.root)
        ))
    }

    /// The config of the run with the text `text` after `music = false`.
    pub fn config_with(&self, text: &str) -> Config {
        let cfg = config(&self.root);
        std_fs::write(&cfg.user_config, format!("music = false\n\n{text}")).unwrap();
        cfg
    }

    pub fn app(&self) -> App {
        App::new(self.config("on")).unwrap()
    }

    pub fn log(&self) -> Vec<Value> {
        let text = std_fs::read_to_string(self.dir.join("log")).unwrap_or_default();
        text.lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }

    /// Waits until the log of the mock has a line that `found` takes, at most `WITHIN`; the failure
    /// names `what` and shows the log.
    pub async fn logged(&self, what: &str, found: impl Fn(&Value) -> bool) -> Value {
        wait_for_async(&format!("the log of the mock has {what}"), || {
            self.log()
                .into_iter()
                .find(&found)
                .ok_or_else(|| format!("{:?}", self.log()))
        })
        .await
    }

    /// The starts of the mock: one line with its pid each.
    pub fn starts(&self) -> usize {
        self.log().iter().filter(|m| m["pid"].is_u64()).count()
    }
}

/// `Cargo.toml` and `src/main.rs` in the checkout `root`.
pub fn checkout_files(root: &Path) {
    std_fs::create_dir_all(root.join("src")).unwrap();
    std_fs::write(root.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    std_fs::write(root.join("src/main.rs"), "fn main() {\n    let x = 1;\n}\n").unwrap();
}

pub fn uri(path: &Path) -> Value {
    json!(format!("file://{}", path.display()))
}

/// A `Location` of the protocol at the line and the char of `file` in `root`.
pub fn location(root: &Path, file: &str, line: u32, character: u32) -> Value {
    json!({"uri": uri(&root.join(file)), "range": {"start": {"line": line, "character": character}, "end": {"line": line, "character": character + 1}}})
}

/// The state of the server of `language` in `checkout`.
pub fn server(a: &App, checkout: &Path, language: &str) -> State {
    lsp::state(a, checkout, language).clone()
}

pub fn rust(a: &App, checkout: &Path) -> State {
    server(a, checkout, "rust")
}

/// The row of tabs of a frame at `at`, 120 by 30.
pub fn tab_row(a: &mut App, at: app::At) -> String {
    let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw_at(f, at)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..120).map(|x| buf[(x, 1)].symbol().to_string()).collect()
}

/// A click with `modifiers` on the char `at` of the first row of a frame of 120 by 30 that shows
/// `text`.
pub fn click_on(a: &mut App, text: &str, at: usize, modifiers: KeyModifiers) {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let rows = draw(a, 120, 30);
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x as u16,
            row: y as u16,
            modifiers,
        });
    }
    a.tick();
}

/// A ctrl-click on the char `at` of `text` on the screen.
pub fn ctrl_click(a: &mut App, text: &str, at: usize) {
    click_on(a, text, at, KeyModifiers::CONTROL);
}

/// The document of the note pane, from the root of the repository.
pub fn current(a: &App, root: &Path) -> String {
    a.docs
        .library_view()
        .current
        .map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string())
        .unwrap_or_default()
}

/// The source line and char, from 0, of the read cursor.
pub fn read_cursor(a: &mut App) -> (usize, usize) {
    draw(a, 120, 30);
    let pass = editor::Pass::Front;
    let note = info::note(a).expect("a document shows");
    let src = ui::doc_lines(a, pass, note);
    let shown = fit::shown(a, pass);
    cursor_map::shown_to_source_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        a.docs.writer().view().cursor(),
    )
}

pub const MAIN: &str =
    "mod store;\nuse store::Store;\n\nfn main() {\n    let _ = Store::new();\n}\n";
pub const STORE: &str = "//! The store.\n\n/// The notes.\n///\n/// One store.\n#[derive(Default)]\npub struct Store;\n\nimpl Store {\n    pub fn new() -> Store {\n        Store\n    }\n}\n";

/// The line 4 of `src/main.rs`, from 0, holds the name `Store` from the char 12.
pub const NAME: (u32, u32) = (4, 12);

/// A repository with `src/main.rs` and `src/store.rs`, and a mock server with the answers that
/// `answers` gives for the repository, each at the name `Store` of `src/main.rs`.
pub fn mock(name: &str, answers: impl Fn(&Path) -> Vec<(&'static str, Value)>) -> Mock {
    let p = Mock::new(name, json!({}));
    let fixed: Vec<Value> = answers(&p.root).into_iter().map(|(method, result)| json!({"method": method, "file": "src/main.rs", "line": NAME.0, "character": NAME.1 + 2, "result": result})).collect();
    let script = json!({"answers": fixed, "log": p.dir.join("log")});
    std_fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    std_fs::write(p.root.join("src/main.rs"), MAIN).unwrap();
    std_fs::write(p.root.join("src/store.rs"), STORE).unwrap();
    p
}

/// zendo with the config `extra` after `[lsp.rust]`, its server ready, and `src/main.rs` in the
/// note pane in read mode.
pub async fn ready(p: &Mock, extra: &str) -> App {
    let lsp = format!(
        "[lsp.rust]\ncommand = {}\non = [{}]\n\n{extra}",
        p.command(),
        json!(p.root)
    );
    let mut a = App::new(p.config_with(&lsp)).unwrap();
    until(&mut a, "the server is ready", |a| {
        rust(a, &a.cfg.root) == State::Ready
    })
    .await;
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    a.tick();
    a
}

/// Wait until the note pane shows `doc`.
pub async fn shows(a: &mut App, root: &Path, doc: &str) {
    let path = root.join(doc);
    until(a, &format!("the note pane shows {doc}"), |a| {
        a.docs.library_view().current == Some(&path) && a.docs.library_view().opening.is_none()
    })
    .await;
    draw(a, 120, 30);
}
