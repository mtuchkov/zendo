//! A repository of a test with the mock language server (ADR 0037): the mock, named
//! `rust-analyzer` by a link, its script and its log, and the config that names it in `[lsp.rust]`.
use super::*;
use serde_json::{Value, json};
use zendo::core::lsp::State;

/// The folder of a test: the repository `repo` with `Cargo.toml` and `src/main.rs`, and the mock
/// server `bin/rust-analyzer` with the script `script`, whose log is `log`.
pub struct Mock {
    pub dir: PathBuf,
    pub root: PathBuf,
}

impl Mock {
    pub fn new(name: &str, script: Value) -> Mock {
        let dir = zendo::runtime::test_folder::temp(&format!("zendo-lsp-ui-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("repo");
        make_repo(&root);
        checkout_files(&root);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_zendo-mock-lsp"), dir.join("bin/rust-analyzer")).unwrap();
        let mut script = script;
        script["log"] = json!(dir.join("log"));
        std::fs::write(dir.join("script.json"), script.to_string()).unwrap();
        Mock { dir, root }
    }

    /// The command of the mock with its script.
    pub fn command(&self) -> Value {
        json!([self.dir.join("bin/rust-analyzer"), self.dir.join("script.json")])
    }

    /// The config of the run: `[lsp.rust]` with the mock, and the repository in `choice` (`on` or
    /// `off`).
    pub fn config(&self, choice: &str) -> Config {
        self.config_with(&format!("[lsp.rust]\ncommand = {}\n{choice} = [{}]\n", self.command(), json!(self.root)))
    }

    /// The config of the run with the text `text` after `music = false`.
    pub fn config_with(&self, text: &str) -> Config {
        let cfg = config(&self.root);
        std::fs::write(&cfg.user_config, format!("music = false\n\n{text}")).unwrap();
        cfg
    }

    pub fn app(&self) -> App {
        App::new(self.config("on")).unwrap()
    }

    pub fn log(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.dir.join("log")).unwrap_or_default();
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    /// Waits until the log of the mock has a line that `found` takes.
    pub async fn logged(&self, found: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..1200 {
            if let Some(line) = self.log().into_iter().find(&found) {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the log never had the line: {:?}", self.log());
    }

    /// The starts of the mock: one line with its pid each.
    pub fn starts(&self) -> usize {
        self.log().iter().filter(|m| m["pid"].is_u64()).count()
    }
}

/// `Cargo.toml` and `src/main.rs` in the checkout `root`.
pub fn checkout_files(root: &Path) {
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {\n    let x = 1;\n}\n").unwrap();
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
    zendo::core::app::lsp::state(a, checkout, language).clone()
}

pub fn rust(a: &App, checkout: &Path) -> State {
    server(a, checkout, "rust")
}

/// Feed the events of the servers and ticks until `done` holds, at most 60 s: a mock server starts
/// slowly on a loaded machine.
pub async fn until_long(app: &mut App, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !done(app) {
        assert!(Instant::now() < end, "timeout");
        app.tick();
        app.next_message(Duration::from_millis(50)).await;
    }
}

/// The row of tabs of a frame at `at`, 120 by 30.
pub fn tab_row(a: &mut App, at: zendo::core::app::At) -> String {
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
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers });
    }
    a.tick();
}

/// A ctrl-click on the char `at` of `text` on the screen.
pub fn ctrl_click(a: &mut App, text: &str, at: usize) {
    click_on(a, text, at, KeyModifiers::CONTROL);
}

/// The document of the note pane, from the root of the repository.
pub fn current(a: &App, root: &Path) -> String {
    a.docs.files().current().map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string()).unwrap_or_default()
}

/// The source line and char, from 0, of the read cursor.
pub fn read_cursor(a: &mut App) -> (usize, usize) {
    draw(a, 120, 30);
    let pass = zendo::core::editor::Pass::Front;
    let note = zendo::core::app::info::note(a).expect("a document shows");
    let src = zendo::core::ui::doc_lines(a, pass, note);
    let shown = zendo::core::app::fit::shown(a, pass);
    zendo::core::app::cursor_map::shown_to_source_in(&shown.text, &shown.rows, (&shown.code, &shown.note), &src[..], a.docs.writer().view().cursor())
}
