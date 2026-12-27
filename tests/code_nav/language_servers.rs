//! The language servers in the TUI (docs/zendo/language-servers.md, ADR 0037): when a server runs,
//! what it gets of the documents, its new start after a failure, its progress on the tab row, and
//! its end. The tests run zendo with the mock agent and the mock language server, named
//! `rust-analyzer` by a link, in a repository of their own; the config names the mock and its
//! script in `[lsp.rust]`.
use crate::common;
use common::lsp::{
    Mock, checkout_files, ctrl_click, current, is_ready, location, read_cursor, rust, tab_row, uri,
};
use common::waits::{over, wait_for_async, within_three_runs_async};
use common::{draw, key, typ, until};
use serde_json::json;
use std::fs;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, jumps, lsp as app_lsp, note_tabs, overlays, wake};
use zendo::core::shared::lsp::client::LIMITS;
use zendo::core::shared::lsp::shows::Shows;
use zendo::core::{app, codenav};
use zendo::keys::KeyCode;
use zendo::procs;
use zendo::runtime::Driver as App;
use zendo::runtime::codenav::lsp_servers::Servers;
use zendo::runtime::platform::clock;
use zendo::runtime::sink::Sink;

/// True while the process `pid` runs and is no zombie, from `/proc` on Linux and libproc on macOS.
fn runs(pid: u32) -> bool {
    procs::runs(pid)
}

// LSP-20: the server of the checkout of the active agent session starts when zendo starts, with
// the checkout as its root; LSP-17: the file of the note pane reaches it with the text of zendo,
// the one before it closes, and an edit in write mode reaches it as a change.
#[tokio::test]
async fn the_server_starts_with_zendo_and_gets_the_text_of_the_note_pane() {
    let p = Mock::new("start", json!({}));
    let mut a = p.app();
    let init = p
        .logged("the initialize", |m| m["method"] == "initialize")
        .await;
    assert_eq!(init["params"]["rootUri"], uri(&p.root));
    until(&mut a, "the server is ready", |a| {
        rust(a, &query::cfg(a).root)
    })
    .await;
    let main = p.root.join("src/main.rs");
    a.open_file(main.clone());
    a.focus_on(Focus::Note);
    a.tick();
    let open = p
        .logged("the open of the document", |m| {
            m["method"] == "textDocument/didOpen"
        })
        .await;
    assert_eq!(
        (
            &open["params"]["textDocument"]["uri"],
            &open["params"]["textDocument"]["text"]
        ),
        (&uri(&main), &json!("fn main() {\n    let x = 1;\n}\n"))
    );
    // A document that the note pane holds no more closes: its file on disk counts again.
    let other = p.root.join("src/other.rs");
    fs::write(&other, "fn other() {}\n").unwrap();
    a.open_file(other.clone());
    a.tick();
    p.logged("the close of src/main.rs", |m| {
        m["method"] == "textDocument/didClose" && m["params"]["textDocument"]["uri"] == uri(&main)
    })
    .await;
    p.logged("the open of src/other.rs", |m| {
        m["method"] == "textDocument/didOpen" && m["params"]["textDocument"]["uri"] == uri(&other)
    })
    .await;
    a.open_file(main.clone());
    a.tick();
    draw(&mut a, 120, 30);
    key(&mut a, KeyCode::Char('i'));
    typ(&mut a, "// ");
    a.tick();
    let change = p
        .logged("the change with the typed text", |m| {
            m["method"] == "textDocument/didChange"
                && m["params"]["contentChanges"][0]["text"]
                    .as_str()
                    .is_some_and(|t| t.contains("// "))
        })
        .await;
    assert_eq!(change["params"]["textDocument"]["uri"], uri(&main));
    assert!(
        !fs::read_to_string(&main).unwrap().contains("// "),
        "the server got the text before a save"
    );
}

// LSP-3: while the choice of the repository is not on, no server starts, and a ctrl-click on a
// name in a code file opens nothing.
#[tokio::test]
async fn a_repository_with_the_choice_off_starts_no_server() {
    let p = Mock::new("off", json!({}));
    let mut a = App::new(p.config("off")).unwrap();
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    a.tick();
    ctrl_click(&mut a, "fn main", 4);
    a.tick();
    // The runtime starts only the servers that the subscriptions of the model name: none holds
    // the start back.
    assert_eq!(app_lsp::subs(&a).count(), 0, "no server is wanted");
    assert_eq!(p.starts(), 0, "the mock did not start");
    assert_eq!(current(&a, &p.root), "src/main.rs", "nothing opened");
    assert_eq!(
        note_tabs::tabs_view(&a).map(|t| t.paths.len()),
        Some(1),
        "no new tab"
    );
    assert!(
        !query::overlays(&a).has(overlays::Overlay::Find),
        "no Symbols tab"
    );
}

// LSP-1, LSP-2: a language that the config adds runs its server in a repository that has it, and a
// ctrl-click on a name in its file opens the place that the server gives.
#[tokio::test]
async fn a_new_language_comes_from_the_config() {
    let p = Mock::new("toy", json!({}));
    fs::write(p.root.join("toy.json"), "{}\n").unwrap();
    fs::write(p.root.join("a.toy"), "let one = 1\n\nshow one\n").unwrap();
    let answers = json!([{"method": "textDocument/definition", "file": "a.toy", "line": 2, "character": 6, "result": location(&p.root, "a.toy", 0, 4)}]);
    let mut script: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(p.dir.join("script.json")).unwrap()).unwrap();
    script["answers"] = answers;
    fs::write(p.dir.join("script.json"), script.to_string()).unwrap();
    let toy = format!(
        "[lsp.toy]\ncommand = {}\nextensions = [\"toy\"]\ndetect = [\"toy.json\"]\non = [{}]\n",
        p.command(),
        json!(p.root)
    );
    let mut a = App::new(p.config_with(&toy)).unwrap();
    until(&mut a, "the toy server is ready", |a| {
        is_ready(a, &query::cfg(a).root, "a.toy")
    })
    .await;
    a.open_file(p.root.join("a.toy"));
    a.focus_on(Focus::Note);
    a.tick();
    ctrl_click(&mut a, "show one", 6);
    until(&mut a, "the landing of the jump", |a| {
        jumps::landing(a).is_some()
    })
    .await;
    assert_eq!(
        read_cursor(&mut a),
        (0, 4),
        "the cursor is on the name that the server gave"
    );
    // The runtime runs only the servers that the subscriptions of the model name (SUB-1).
    let rust_runs = app_lsp::subs(&a).any(
        |s| matches!(s, app::Sub::Code(codenav::Sub::Server(w)) if w.run.key.language == "rust"),
    );
    // A server that started and failed would show its wait on the tab row (LSP-16).
    let waits = matches!(app_lsp::shows(&a), Some(Shows::Waits { .. }));
    assert!(
        !rust_runs && !waits,
        "rust is off: the repository has no choice of it"
    );
}

// LSP-4: a server that is missing turns off code navigation only: the flash line says it once, a
// ctrl-click on a name opens nothing, and the agent gets a question.
#[tokio::test]
async fn a_failed_server_turns_off_only_navigation() {
    let p = Mock::new("missing", json!({}));
    let missing = json!([p.dir.join("bin/no-such-server")]);
    let mut a = App::new(p.config_with(&format!(
        "[lsp.rust]\ncommand = {missing}\non = [{}]\n",
        json!(p.root)
    )))
    .unwrap();
    until(&mut a, "the failure of the server", |a| {
        matches!(app_lsp::shows(a), Some(Shows::Waits { .. }))
    })
    .await;
    // The message and the end of its time: a new flash of the same words ends later.
    let first = query::status(&a)
        .view()
        .said
        .zip(query::status(&a).ends_at());
    let said = first.clone().map(|(text, _)| text).unwrap_or_default();
    assert!(
        said.starts_with("no-such-server is missing, so code navigation of rust is off"),
        "{said}"
    );
    a.open_file(p.root.join("src/main.rs"));
    a.focus_on(Focus::Note);
    a.tick();
    ctrl_click(&mut a, "fn main", 4);
    assert_eq!(current(&a, &p.root), "src/main.rs", "nothing opened");
    assert!(
        !query::overlays(&a).has(overlays::Overlay::Find),
        "no Symbols tab"
    );
    a.open_panel();
    a.focus_on(Focus::Claude);
    typ(&mut a, "what is in it");
    key(&mut a, KeyCode::Enter);
    let key = CHAT_KEY;
    until(&mut a, "the answer of the agent", |a| {
        query::agent(a).threads().get(key).is_some_and(|t| {
            t.busy().is_none() && t.items().iter().any(|i| matches!(i, app::Item::Agent(_)))
        })
    })
    .await;
    let user = query::agent(&a).threads()[key]
        .items()
        .iter()
        .any(|i| matches!(i, app::Item::User(q) if q.contains("what is in it")));
    assert!(
        user,
        "the agent got the question: {:?}",
        query::agent(&a).threads()[key]
            .items()
            .iter()
            .collect::<Vec<_>>()
    );
    // A second word would be a new flash with a later time.
    let now = query::status(&a)
        .view()
        .said
        .zip(query::status(&a).ends_at());
    assert!(
        now.as_ref()
            .is_none_or(|f| !f.0.contains("is missing") || Some(f) == first.as_ref()),
        "said once: {now:?}"
    );
}

// LSP-19: in a location that the user does not trust, no server starts.
#[tokio::test]
async fn no_server_starts_in_a_folder_that_is_not_trusted() {
    let p = Mock::new("untrusted", json!({}));
    let mut cfg = p.config("on");
    cfg.agent_env.untrusted = Some(format!("{} is not trusted", p.root.display()));
    let mut a = App::new(cfg).unwrap();
    a.open_file(p.root.join("src/main.rs"));
    a.tick();
    // The runtime starts only the servers that the subscriptions of the model name: none holds
    // the start back.
    assert_eq!(app_lsp::subs(&a).count(), 0, "no server is wanted");
    assert_eq!(p.starts(), 0, "the mock did not start");
}

// LSP-4, LSP-16: a server that ends at its start is told once in the flash line, starts again at
// once, then waits a minute, and the tab row counts the seconds to its next start.
#[tokio::test]
async fn a_server_that_fails_starts_again_at_once_then_after_a_minute() {
    let p = Mock::new("fails", json!({"exit_at_start": 3}));
    let mut a = p.app();
    a.open_file(p.root.join("src/main.rs"));
    let waits = |a: &App| matches!(app_lsp::shows(a), Some(Shows::Waits { next, .. }) if next > query::now(a).instant);
    until(&mut a, "the wait of the server for its next start", waits).await;
    assert_eq!(p.starts(), 2, "the first new start is at once");
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(
        flash.starts_with("rust-analyzer failed, so code navigation of rust is off"),
        "{flash}"
    );
    // VIEW-11: the model wakes at each second that the tab row shows, then at the new start; the
    // frames draw with the time of the model.
    let Some(Shows::Waits { next: second, .. }) = app_lsp::shows(&a) else {
        panic!()
    };
    let timer = |a: &App| {
        wake::timers(a)
            .into_iter()
            .find(|(name, _)| *name == "language server")
            .and_then(|(_, at)| at)
    };
    let now = query::now(&a);
    assert!(
        tab_row(&mut a, now)
            .trim_end()
            .ends_with("rust-analyzer: starts again in 60 s")
    );
    let mut wakes = 0;
    while let Some(at) = timer(&a).filter(|at| *at <= second) {
        assert!(
            wakes < 60,
            "more wakes than the seconds of the wait and the start"
        );
        let left = second - at;
        assert_eq!(
            left.subsec_nanos(),
            0,
            "a wake at a whole second before the start"
        );
        a.send_at(app::Msg::Tick, clock::at(at));
        wakes += 1;
        if at < second {
            let now = query::now(&a);
            let row = tab_row(&mut a, now);
            assert!(
                row.trim_end().ends_with(&format!(
                    "rust-analyzer: starts again in {} s",
                    left.as_secs()
                )),
                "{row}"
            );
        }
    }
    assert_eq!(wakes, 60, "59 seconds and the start");
    until(
        &mut a,
        "the next failure of the server, a minute later",
        |a| matches!(app_lsp::shows(a), Some(Shows::Waits { next, .. }) if next > second),
    )
    .await;
    assert_eq!(p.starts(), 3, "it started again a minute later");
    // A second word would come with the failure of this step and show for its 4 s.
    assert!(
        query::status(&a)
            .view()
            .said
            .is_none_or(|t| !t.starts_with("rust-analyzer")),
        "said once: {:?}",
        query::status(&a).view().said
    );
}

// LSP-21: the choice of an agent session whose checkout has the language starts its server; the
// server of the checkout before it runs on.
#[tokio::test]
async fn choosing_a_session_starts_the_server_of_its_checkout() {
    let p = Mock::new("session", json!({}));
    let wt = p.root.join(".worktrees/1");
    checkout_files(&wt);
    fs::create_dir_all(p.root.join(".git/worktrees/1")).unwrap();
    fs::write(
        p.root.join(".git/worktrees/1/HEAD"),
        "ref: refs/heads/agent\n",
    )
    .unwrap();
    fs::write(p.root.join(".git/worktrees/1/commondir"), "../..\n").unwrap();
    fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", p.root.join(".git/worktrees/1").display()),
    )
    .unwrap();
    let mut a = p.app();
    p.logged("the initialize of the root", |m| {
        m["method"] == "initialize" && m["params"]["rootUri"] == uri(&p.root)
    })
    .await;
    a.switch_session(1);
    a.tick();
    p.logged("the initialize of the checkout of the session", |m| {
        m["method"] == "initialize" && m["params"]["rootUri"] == uri(&wt)
    })
    .await;
    assert_eq!(app_lsp::subs(&a).count(), 2);
}

// LSP-24: the end of zendo stops each server: no process of the mock is left.
#[tokio::test]
async fn the_end_of_zendo_stops_its_servers() {
    let p = Mock::new("quit", json!({}));
    let a = p.app();
    let pid = p.logged("its pid", |m| m["pid"].is_u64()).await["pid"]
        .as_u64()
        .unwrap() as u32;
    assert!(runs(pid));
    drop(a);
    ended(pid).await;
}

/// Waits until the process `pid` of a mock server ends, at most `WITHIN`.
async fn ended(pid: u32) {
    wait_for_async(&format!("the end of the mock server {pid}"), || {
        if runs(pid) {
            Err(String::new())
        } else {
            Ok(())
        }
    })
    .await;
}

// B4B-3, WRITE-7: the quit takes no time of the exit for a server that hangs: the writes of the
// documents keep the whole limit; the server ends by itself after its stop.
// The 500 ms are a bound of a run: a run over it runs again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hung_server_takes_no_time_of_the_quit() {
    let mut run = 0;
    within_three_runs_async(|| {
        run += 1;
        quit_with_a_hung_server(run)
    })
    .await;
}

/// The quit of the servers while one hangs, in a folder of the run `run`: the error of a quit
/// over 500 ms. The server ends by itself after its stop.
async fn quit_with_a_hung_server(run: usize) -> Result<(), String> {
    let p = Mock::new(&format!("finish-{run}"), json!({"deaf": true}));
    let (sink, _inbox) = mpsc::unbounded_channel();
    let mut servers = Servers::new(Sink::new(&sink));
    let key = codenav::Key {
        checkout: p.root.clone(),
        language: "rust".into(),
    };
    let command = vec![
        p.dir.join("bin/rust-analyzer").display().to_string(),
        p.dir.join("script.json").display().to_string(),
    ];
    servers.sync(&[app::Sub::Code(codenav::Sub::Server(codenav::Wanted {
        run: codenav::Run { key, start: 1 },
        command,
        options: None,
        limits: LIMITS,
    }))]);
    p.logged("its deaf start", |m| m["deaf"] == json!(true))
        .await;
    let pid = p
        .log()
        .iter()
        .find_map(|m| m["pid"].as_u64())
        .expect("the pid of the mock") as u32;
    let started = Instant::now();
    servers.finish();
    let took = started.elapsed();
    ended(pid).await;
    over(
        "the quit waits for no server",
        took,
        Duration::from_millis(500),
    )
}
