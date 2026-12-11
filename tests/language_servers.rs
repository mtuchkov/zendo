//! The language servers in the TUI (docs/zendo/language-servers.md, ADR 0037): when a server runs,
//! what it gets of the documents, its new start after a failure, its progress on the tab row, and
//! its end. The tests run zendo with the mock agent and the mock language server, named
//! `rust-analyzer` by a link, in a repository of their own; the config names the mock and its
//! script in `[lsp.rust]`.
mod common;
use common::*;
use ratatui::crossterm::event::KeyCode;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::lsp::{Shows, State};
use zendo::runtime::Driver as App;

/// The folder of a test: the repository `repo` with `Cargo.toml` and `src/main.rs`, and the mock
/// server `bin/rust-analyzer` with the script `script`, whose log is `log`.
struct Place {
    dir: PathBuf,
    root: PathBuf,
}

impl Place {
    fn new(name: &str, script: Value) -> Place {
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
        Place { dir, root }
    }

    /// The config of the run: `[lsp.rust]` with the mock, and the repository in `choice` (`on` or
    /// `off`).
    fn config(&self, choice: &str) -> zendo::core::app::Config {
        let command = json!([self.dir.join("bin/rust-analyzer"), self.dir.join("script.json")]);
        let text = format!("music = false\n\n[lsp.rust]\ncommand = {command}\n{choice} = [{}]\n", json!(self.root));
        let cfg = config(&self.root);
        std::fs::write(&cfg.user_config, text).unwrap();
        cfg
    }

    fn app(&self) -> App {
        App::new(self.config("on")).unwrap()
    }

    fn log(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.dir.join("log")).unwrap_or_default();
        text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    /// Waits until the log of the mock has a line that `found` takes.
    async fn logged(&self, found: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..1200 {
            if let Some(line) = self.log().into_iter().find(&found) {
                return line;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the log never had the line: {:?}", self.log());
    }

    /// The starts of the mock: one line with its pid each.
    fn starts(&self) -> usize {
        self.log().iter().filter(|m| m["pid"].is_u64()).count()
    }
}

/// `Cargo.toml` and `src/main.rs` in the checkout `root`.
fn checkout_files(root: &Path) {
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {\n    let x = 1;\n}\n").unwrap();
}

fn uri(path: &Path) -> Value {
    json!(format!("file://{}", path.display()))
}

fn rust(a: &App, checkout: &Path) -> State {
    zendo::core::app::lsp::state(a, checkout, "rust").clone()
}

/// Feed the events of the servers and ticks until `done` holds, at most 60 s: a mock server starts
/// slowly on a loaded machine.
async fn until_long(app: &mut App, done: impl Fn(&App) -> bool) {
    let end = std::time::Instant::now() + Duration::from_secs(60);
    while !done(app) {
        assert!(std::time::Instant::now() < end, "timeout");
        app.tick();
        app.next_message(Duration::from_millis(50)).await;
    }
}

/// True while the process `pid` runs and is no zombie.
fn runs(pid: u32) -> bool {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
    stat.rsplit_once(") ").is_some_and(|(_, rest)| !rest.starts_with('Z'))
}

/// The row of tabs of a frame at `at`, 120 by 30.
fn tab_row(a: &mut App, at: zendo::core::app::At) -> String {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    term.draw(|f| a.draw_at(f, at)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..120).map(|x| buf[(x, 1)].symbol().to_string()).collect()
}

// LSP-20: the server of the checkout of the active agent session starts when zendo starts, with
// the checkout as its root; LSP-17: the file of the note pane reaches it with the text of zendo,
// the one before it closes, and an edit in write mode reaches it as a change.
#[tokio::test]
async fn the_server_starts_with_zendo_and_gets_the_text_of_the_note_pane() {
    let p = Place::new("start", json!({}));
    let mut a = p.app();
    let init = p.logged(|m| m["method"] == "initialize").await;
    assert_eq!(init["params"]["rootUri"], uri(&p.root));
    until_long(&mut a, |a| rust(a, &a.cfg.root) == State::Ready).await;
    let main = p.root.join("src/main.rs");
    a.open_file(main.clone());
    a.focus_on(zendo::core::app::Focus::Note);
    a.tick();
    let open = p.logged(|m| m["method"] == "textDocument/didOpen").await;
    assert_eq!(
        (&open["params"]["textDocument"]["uri"], &open["params"]["textDocument"]["text"]),
        (&uri(&main), &json!("fn main() {\n    let x = 1;\n}\n"))
    );
    // A document that the note pane holds no more closes: its file on disk counts again.
    let other = p.root.join("src/other.rs");
    std::fs::write(&other, "fn other() {}\n").unwrap();
    a.open_file(other.clone());
    a.tick();
    p.logged(|m| m["method"] == "textDocument/didClose" && m["params"]["textDocument"]["uri"] == uri(&main)).await;
    p.logged(|m| m["method"] == "textDocument/didOpen" && m["params"]["textDocument"]["uri"] == uri(&other)).await;
    a.open_file(main.clone());
    a.tick();
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "// ");
    a.tick();
    let change = p
        .logged(|m| m["method"] == "textDocument/didChange" && m["params"]["contentChanges"][0]["text"].as_str().is_some_and(|t| t.contains("// ")))
        .await;
    assert_eq!(change["params"]["textDocument"]["uri"], uri(&main));
    assert!(!std::fs::read_to_string(&main).unwrap().contains("// "), "the server got the text before a save");
}

// LSP-3: while the choice of the repository is not on, no server starts.
#[tokio::test]
async fn a_repository_with_the_choice_off_starts_no_server() {
    let p = Place::new("off", json!({}));
    let mut a = App::new(p.config("off")).unwrap();
    a.open_file(p.root.join("src/main.rs"));
    a.tick();
    assert_eq!(zendo::core::app::lsp::subs(&a).count(), 0);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(p.starts(), 0, "the mock did not start");
}

// LSP-19: in a location that the user does not trust, no server starts.
#[tokio::test]
async fn no_server_starts_in_a_folder_that_is_not_trusted() {
    let p = Place::new("untrusted", json!({}));
    let mut cfg = p.config("on");
    cfg.agent_env.untrusted = Some(format!("{} is not trusted", p.root.display()));
    let mut a = App::new(cfg).unwrap();
    a.open_file(p.root.join("src/main.rs"));
    a.tick();
    assert_eq!(zendo::core::app::lsp::subs(&a).count(), 0);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(p.starts(), 0, "the mock did not start");
}

// LSP-4, LSP-16: a server that ends at its start is told once in the flash line, starts again at
// once, then waits a minute, and the tab row counts the seconds to its next start.
#[tokio::test]
async fn a_server_that_fails_starts_again_at_once_then_after_a_minute() {
    let p = Place::new("fails", json!({"exit_at_start": 3}));
    let mut a = p.app();
    a.open_file(p.root.join("src/main.rs"));
    let waits = |a: &App| matches!(rust(a, &a.cfg.root), State::Failed { next, .. } if next > a.now.instant);
    until_long(&mut a, waits).await;
    assert_eq!(p.starts(), 2, "the first new start is at once");
    let flash = a.status.flash().clone().map(|(text, _)| text).unwrap_or_default();
    assert!(flash.starts_with("rust-analyzer failed, so code navigation of rust is off"), "{flash}");
    // VIEW-11: the model wakes at each second that the tab row shows, then at the new start; the
    // frames draw with the time of the model.
    let State::Failed { next: second, .. } = rust(&a, &a.cfg.root) else { panic!() };
    let timer = |a: &App| zendo::core::app::wake::timers(a).into_iter().find(|(name, _)| *name == "language server").and_then(|(_, at)| at);
    let now = a.now;
    assert!(tab_row(&mut a, now).trim_end().ends_with("rust-analyzer: starts again in 60 s"));
    let mut wakes = 0;
    while let Some(at) = timer(&a).filter(|at| *at <= second) {
        assert!(wakes < 60, "more wakes than the seconds of the wait and the start");
        let left = second - at;
        assert_eq!(left.subsec_nanos(), 0, "a wake at a whole second before the start");
        a.send_at(zendo::core::app::Msg::Tick, zendo::runtime::clock::at(at));
        wakes += 1;
        if at < second {
            let now = a.now;
            let row = tab_row(&mut a, now);
            assert!(row.trim_end().ends_with(&format!("rust-analyzer: starts again in {} s", left.as_secs())), "{row}");
        }
    }
    assert_eq!(wakes, 60, "59 seconds and the start");
    until_long(&mut a, |a| matches!(rust(a, &a.cfg.root), State::Failed { next, .. } if next > second)).await;
    assert_eq!(p.starts(), 3, "it started again a minute later");
    // A second word would come with the failure of this step and show for its 4 s.
    assert!(a.status.flash().as_ref().is_none_or(|(t, _)| !t.starts_with("rust-analyzer")), "said once: {:?}", a.status.flash());
}

// NAV-4: while the server of the active checkout reads the code, the right end of the tab row
// shows its name, its progress and an animation that moves.
#[tokio::test]
async fn the_progress_of_the_server_shows_in_the_tab_row() {
    let p = Place::new("progress", json!({"progress": [{"title": "Indexing", "percents": [42], "end": false}]}));
    let mut a = p.app();
    a.open_file(p.root.join("src/main.rs"));
    until_long(&mut a, |a| matches!(rust(a, &a.cfg.root), State::Reading { percent: Some(42), .. })).await;
    assert!(matches!(zendo::core::app::lsp::shows(&a), Some(Shows::Reading { .. })));
    let now = a.now;
    let first = tab_row(&mut a, now);
    let later = zendo::core::app::At { instant: now.instant + Duration::from_millis(300), local: now.local };
    let second = tab_row(&mut a, later);
    assert!(first.trim_end().ends_with("rust-analyzer 42%") && second.trim_end().ends_with("rust-analyzer 42%"), "{first}\n{second}");
    assert_ne!(first, second, "the animation moves");
    assert!(zendo::core::app::wake::frame_wait(&a).is_some(), "the loop draws the animation");
    // TABS-12: in a narrow note pane the server takes its short form, and the active tab shows.
    let narrow = draw(&mut a, 40, 20);
    assert!(narrow[1].contains("main.rs") && narrow[1].trim_end().ends_with("42%") && !narrow[1].contains("rust-analyzer"), "{narrow:#?}");
}

// LSP-21: the choice of an agent session whose checkout has the language starts its server; the
// server of the checkout before it runs on.
#[tokio::test]
async fn choosing_a_session_starts_the_server_of_its_checkout() {
    let p = Place::new("session", json!({}));
    let wt = p.root.join(".worktrees/1");
    checkout_files(&wt);
    std::fs::create_dir_all(p.root.join(".git/worktrees/1")).unwrap();
    std::fs::write(p.root.join(".git/worktrees/1/HEAD"), "ref: refs/heads/agent\n").unwrap();
    std::fs::write(p.root.join(".git/worktrees/1/commondir"), "../..\n").unwrap();
    std::fs::write(wt.join(".git"), format!("gitdir: {}\n", p.root.join(".git/worktrees/1").display())).unwrap();
    let mut a = p.app();
    p.logged(|m| m["method"] == "initialize" && m["params"]["rootUri"] == uri(&p.root)).await;
    a.switch_session(1);
    a.tick();
    p.logged(|m| m["method"] == "initialize" && m["params"]["rootUri"] == uri(&wt)).await;
    assert_eq!(zendo::core::app::lsp::subs(&a).count(), 2);
}

// The end of zendo stops each server: no process of the mock is left.
#[tokio::test]
async fn the_end_of_zendo_stops_its_servers() {
    let p = Place::new("quit", json!({}));
    let a = p.app();
    let pid = p.logged(|m| m["pid"].is_u64()).await["pid"].as_u64().unwrap() as u32;
    assert!(runs(pid));
    drop(a);
    for _ in 0..200 {
        if !runs(pid) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the mock server {pid} still runs");
}

// B4B-3, WRITE-7: the quit takes no time of the exit for a server that hangs: the writes of the
// documents keep the whole limit; the server ends by itself after its stop.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hung_server_takes_no_time_of_the_quit() {
    let p = Place::new("finish", json!({"deaf": true}));
    let (sink, _inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut servers = zendo::runtime::lsp_servers::Servers::new(sink);
    let key = zendo::core::lsp::Key { checkout: p.root.clone(), language: "rust".into() };
    let command = vec![p.dir.join("bin/rust-analyzer").display().to_string(), p.dir.join("script.json").display().to_string()];
    servers.sync(&[zendo::core::app::Sub::Lsp(zendo::core::lsp::Wanted { run: zendo::core::lsp::Run { key, start: 1 }, command })]);
    p.logged(|m| m["deaf"] == json!(true)).await;
    let pid = p.log().iter().find_map(|m| m["pid"].as_u64()).expect("the pid of the mock") as u32;
    let started = std::time::Instant::now();
    servers.finish();
    assert!(started.elapsed() < Duration::from_millis(500), "the quit waits for no server: {:?}", started.elapsed());
    for _ in 0..1200 {
        if !runs(pid) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the mock server {pid} still runs");
}
