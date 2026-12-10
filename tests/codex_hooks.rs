//! The hooks of zendo for Codex in a terminal (docs/zendo/codex-hooks.md): the mock command line in
//! its Codex mode in the place of `codex`, and a Codex home of each test.

mod common;
use common::*;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app::overlays::Overlay;
use zendo::core::app::{Focus, session_key};
use zendo::runtime::Driver as App;
use zendo::session::{Command, State};

/// The mock command line as Codex: `resume` before the thread ID, and the hooks only when its
/// config trusts them.
fn codex_mock() -> Command {
    Command { program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(), args: vec!["resume".into()], claude: false, codex: Some(false) }
}

/// A repository, its app with Codex as the program of the hand-off and the Codex home `home`, and
/// agent session 0 with a thread.
fn codex_app(name: &str, config: Option<&str>) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-12-10-a.md", "# A\n")]);
    let home = root.join("codex-home");
    std::fs::create_dir_all(root.join("locks")).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    if let Some(text) = config {
        std::fs::write(home.join("config.toml"), text).unwrap();
    }
    let cfg = zendo::core::app::Config { programs: zendo::core::app::Programs { handoff: Some(codex_mock()), shell: Some("/bin/sh".into()), ..Default::default() }, ..config_of(&root) };
    let machine = zendo::core::app::Machine { codex: Some(home.clone()), locks: root.join("locks"), ..zendo::runtime::machine() };
    let mut a = App::on_machine(cfg, machine).unwrap();
    a.transcript(zendo::core::transcript::Msg::Session { key: session_key(0), id: "s1".into(), resumed: false });
    a.open_panel();
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    (root, home.join("config.toml"), a)
}

fn config_of(root: &Path) -> zendo::core::app::Config {
    config(root)
}

/// Tick until `done` holds, at most 10 seconds.
fn wait(a: &mut App, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done(a) {
        assert!(Instant::now() < end, "timeout");
        a.tick();
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn flash(a: &App) -> String {
    a.status.flash().as_ref().map(|(m, _)| m.clone()).unwrap_or_default()
}

fn trusted(config: &Path) -> bool {
    zendo::setup::codex_trust::is_trusted(config)
}

fn popup(a: &App) -> bool {
    a.overlays.has(Overlay::CodexTrust)
}

const USER: &str = "# my Codex settings\nmodel = \"gpt\"\n\n[projects.\"/src/a\"]\ntrust_level = \"trusted\"\n";

// CODEXCLI-5: Codex whose config trusts the hooks of zendo starts with them, and a hook of the mock
// command line changes the state of the session.
#[tokio::test(flavor = "multi_thread")]
async fn codex_gets_the_hooks_of_zendo() {
    let (root, config, mut a) = codex_app("codex-hooks-trusted", None);
    zendo::setup::codex_trust::record(&root.join("locks"), &config).unwrap();
    ctrl(&mut a, 'o');
    wait(&mut a, |a| a.terminal_text(0).contains("resume s1"));
    assert!(!popup(&a), "no question while the config trusts the hooks");
    assert!(a.terminal_text(0).contains("hooks.SessionStart="), "{}", a.terminal_text(0));
    typ(&mut a, "w");
    wait(&mut a, |a| a.agent.cli().state(0) == Some(State::Waits));
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// CODEXCLI-6, CODEXCLI-7: without the trust, a popup asks; *trust* records it in the config, keeps
// the rest of the config, and Codex starts with the hooks.
#[tokio::test(flavor = "multi_thread")]
async fn a_popup_asks_to_trust_the_hooks_of_zendo() {
    let (root, config, mut a) = codex_app("codex-hooks-popup", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, popup);
    assert!(!a.agent.cli().running(0), "Codex waits for the answer");
    typ(&mut a, "y");
    wait(&mut a, |a| a.terminal_text(0).contains("hooks.SessionStart="));
    assert!(!popup(&a));
    assert!(trusted(&config));
    assert!(std::fs::read_to_string(&config).unwrap().starts_with(USER.trim_end()), "the config of the user stays");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// CODEXCLI-6: *not now* starts Codex without the hooks, and the config stays.
#[tokio::test(flavor = "multi_thread")]
async fn not_now_starts_codex_without_the_hooks() {
    let (root, config, mut a) = codex_app("codex-hooks-not-now", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, popup);
    typ(&mut a, "n");
    wait(&mut a, |a| a.terminal_text(0).contains("resume s1"));
    assert!(!a.terminal_text(0).contains("hooks."), "{}", a.terminal_text(0));
    assert_eq!(std::fs::read_to_string(&config).unwrap(), USER);
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// CODEXCLI-7, CODEXCLI-8: a record that fails leaves the config, says so, starts Codex without the
// hooks, and opens Codex with them in the `F5` terminal for its own review.
#[tokio::test(flavor = "multi_thread")]
async fn a_record_that_fails_opens_the_review_of_codex() {
    let (root, config, mut a) = codex_app("codex-hooks-fails", Some("model = [\n"));
    ctrl(&mut a, 'o');
    wait(&mut a, popup);
    typ(&mut a, "y");
    wait(&mut a, |a| a.terminal_text(0).contains("resume s1"));
    assert_eq!(std::fs::read_to_string(&config).unwrap(), "model = [\n");
    assert!(!a.terminal_text(0).contains("hooks."), "{}", a.terminal_text(0));
    assert!(flash(&a).contains("could not record"), "{}", flash(&a));
    let f5 = zendo::session::shell(0);
    // The mock command line itself prints its options: the line that the shell echoes does not count.
    wait(&mut a, |a| a.terminal_text(f5).contains("mock cli: -c hooks."));
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// CODEXCLI-8: *trust in Codex* opens Codex with the hooks of zendo in the `F5` terminal and tells
// the user to trust them there; the session starts without them.
#[tokio::test(flavor = "multi_thread")]
async fn trust_in_codex_opens_its_review_in_f5() {
    let (root, _config, mut a) = codex_app("codex-hooks-in-codex", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, popup);
    typ(&mut a, "c");
    assert!(flash(&a).contains("trust the hooks of zendo there"), "{}", flash(&a));
    let f5 = zendo::session::shell(0);
    // The mock command line itself prints its options: the line that the shell echoes does not count.
    wait(&mut a, |a| a.terminal_text(f5).contains("mock cli: -c hooks."));
    wait(&mut a, |a| a.terminal_text(0).contains("resume s1"));
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}
