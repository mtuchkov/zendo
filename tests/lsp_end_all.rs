//! The end of the language servers of the process without the end of its runtime (ADR 0037): the
//! upgrade starts the new zendo in place of this one, so no drop ends the process groups of the
//! servers. A test binary of its own: `end_all` ends every server of its process.

mod common;
use common::waits::{WITHIN, wait_for_async, wait_until};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tokio::time;
use zendo::core::shared::lsp::client;
use zendo::core::shared::lsp::client::LIMITS;
use zendo::lsp::Start;
use zendo::procs;
use zendo::runtime::codenav::lsp_client;
use zendo_test_support::test_folder;

fn log(dir: &Path) -> Vec<Value> {
    let text = fs::read_to_string(dir.join("log")).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// True while the process `pid` runs and is no zombie, from `/proc` on Linux and libproc on macOS.
fn runs(pid: u32) -> bool {
    procs::runs(pid)
}

// LSP-24: a server that ignores its stop and the end of its input, with a program of its own, ends
// with its group when zendo ends the servers before it starts the new version.
#[tokio::test]
async fn end_all_ends_the_groups_of_the_servers() {
    let dir = test_folder::temp("zendo-lsp-end-all");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script = json!({"deaf": true, "no_exit": true, "child": true, "log": dir.join("log")});
    fs::write(dir.join("script.json"), script.to_string()).unwrap();
    let command = vec![
        env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string(),
        dir.join("script.json").display().to_string(),
    ];
    let (server, _events) = lsp_client::start(Start {
        language: "rust".into(),
        command,
        root: dir.clone(),
        limits: LIMITS,
        options: None,
        version: "1.2.3",
    });
    let pids = wait_for_async("the mock, deaf, and its program run", || {
        let lines = log(&dir);
        let pid = lines.iter().find_map(|m| m["pid"].as_u64());
        let child = lines.iter().find_map(|m| m["child"].as_u64());
        match (pid, child, lines.iter().any(|m| m["deaf"] == json!(true))) {
            (Some(pid), Some(child), true) => Ok([pid as u32, child as u32]),
            _ => Err(format!("{lines:?}")),
        }
    })
    .await;
    lsp_client::end_all();
    wait_until(
        &format!("the end of the group of the server: {pids:?}"),
        || !pids.iter().any(|p| runs(*p)),
    );
    drop(server);
    a_server_that_starts_after_the_end_ends_at_once(&dir).await;
}

/// After `end_all` the registry of the groups is closed: a server that starts later, as one whose
/// program was spawned while `end_all` ran, ends at once with its group.
async fn a_server_that_starts_after_the_end_ends_at_once(dir: &Path) {
    let late = dir.join("late");
    fs::create_dir_all(&late).unwrap();
    let script = json!({"no_exit": true, "child": true, "log": late.join("log")});
    fs::write(late.join("script.json"), script.to_string()).unwrap();
    let command = vec![
        env!("CARGO_BIN_EXE_zendo-mock-lsp").to_string(),
        late.join("script.json").display().to_string(),
    ];
    let (_server, mut events) = lsp_client::start(Start {
        language: "rust".into(),
        command,
        root: late.clone(),
        limits: LIMITS,
        options: None,
        version: "1.2.3",
    });
    let end = time::timeout(WITHIN, async {
        while let Some(event) = events.recv().await {
            if matches!(event, client::Event::Ended { .. }) {
                return true;
            }
        }
        false
    });
    assert_eq!(
        end.await,
        Ok(true),
        "a server that starts after the end ends at once"
    );
    let lines = log(&late);
    let pids: Vec<u32> = lines
        .iter()
        .filter_map(|m| m["pid"].as_u64().or_else(|| m["child"].as_u64()))
        .map(|p| p as u32)
        .collect();
    wait_until(
        &format!("the end of the programs of the late server: {pids:?}"),
        || !pids.iter().any(|p| runs(*p)),
    );
}
