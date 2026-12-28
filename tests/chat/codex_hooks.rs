//! The hooks of zendo for Codex in a terminal (docs/zendo/codex-hooks.md): the mock command line in
//! its Codex mode in the place of `codex`, and a Codex home of each test.
use crate::common;
use crate::common::session_key;
use common::waits::tick_until_told;
use common::{config, ctrl, repo, typ};
use std::path::{Path, PathBuf};
use std::{fs, slice};
use zendo::core::agent;
use zendo::core::app;
use zendo::core::app::Focus;
use zendo::core::app::overlays::Overlay;
use zendo::core::app::query;
use zendo::core::shared::session::{Command, State};
use zendo::runtime;
use zendo::runtime::Driver as App;
use zendo::setup::answers::{Answers, CODEX_TRUST};
use zendo::setup::{answers, codex_trust};
use zendo::text::terminal;

/// The mock command line as Codex: `resume` before the thread ID, and the hooks only when its
/// config trusts them.
fn codex_mock() -> Command {
    Command {
        program: env!("CARGO_BIN_EXE_zendo-mock-cli").into(),
        args: vec!["resume".into()],
        claude: false,
        codex: Some(false),
    }
}

/// A repository, its app with Codex as the program of the hand-off and the Codex home `home`, and
/// agent session 0 with a thread.
fn codex_app(name: &str, config: Option<&str>) -> (PathBuf, PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-12-10-a.md", "# A\n")]);
    let home = root.join("codex-home");
    fs::create_dir_all(&home).unwrap();
    if let Some(text) = config {
        fs::write(home.join("config.toml"), text).unwrap();
    }
    let a = app_on(&root, |m| m);
    (root, home.join("config.toml"), a)
}

/// The app of the repository `root`, with its Codex home, its file of answers, and the mock command
/// line as `zendo` too; `machine` changes the rest of the machine.
fn app_on(root: &Path, machine: impl FnOnce(app::Machine) -> app::Machine) -> App {
    fs::create_dir_all(root.join("locks")).unwrap();
    let cfg = app::Config {
        programs: app::Programs {
            handoff: Some(codex_mock()),
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..config_of(root)
    };
    let base = app::Machine {
        codex: Some(root.join("codex-home")),
        answers: Some(root.join("answers.json")),
        zendo: Some(env!("CARGO_BIN_EXE_zendo-mock-cli").into()),
        // As the start of zendo: the questions whose yes did not persist (CMD-33).
        ask_again: Answers::at(root.join("answers.json"), root.join("locks")).retries(),
        ..runtime::terminal::machine()
    };
    let mut a = App::on_machine(cfg, machine(base)).unwrap();
    a.agent_msg(agent::Msg::thread_session(
        session_key(0),
        "s1".into(),
        false,
    ));
    a.open_panel();
    a.switch_session(0);
    a.focus_on(Focus::Claude);
    a
}

fn config_of(root: &Path) -> app::Config {
    config(root)
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows what the program
/// of session 1 printed, also the lines that left its screen.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| a.terminal_printed(0));
}

fn flash(a: &App) -> String {
    query::status(a).view().said.unwrap_or_default()
}

fn trusted(config: &Path) -> bool {
    codex_trust::is_trusted(config)
}

fn popup(a: &App) -> bool {
    query::overlays(a).has(Overlay::CodexTrust)
}

const USER: &str =
    "# my Codex settings\nmodel = \"gpt\"\n\n[projects.\"/src/a\"]\ntrust_level = \"trusted\"\n";

// CODEXCLI-5: Codex whose config trusts the hooks of zendo starts with them, and a hook of the mock
// command line changes the state of the session.
#[tokio::test(flavor = "multi_thread")]
async fn codex_gets_the_hooks_of_zendo() {
    let (root, config, mut a) = codex_app("codex-hooks-trusted", None);
    codex_trust::record(&root.join("locks"), &config).unwrap();
    ctrl(&mut a, 'o');
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    assert!(!popup(&a), "no question while the config trusts the hooks");
    assert!(
        a.terminal_printed(0).contains("hooks.SessionStart="),
        "{}",
        a.terminal_printed(0)
    );
    // The mock command line runs the commands of the hooks of its options, as Codex does.
    typ(&mut a, "w");
    wait(&mut a, "the state waits", |a| {
        query::agent(a).slot_state(0) == Some(State::Waits)
    });
    typ(&mut a, "i");
    wait(&mut a, "the state idle", |a| {
        query::agent(a).slot_state(0) == Some(State::Idle)
    });
    let text = a.terminal_printed(0);
    assert!(
        text.contains("hook ran: PermissionRequest") && text.contains("hook ran: Stop"),
        "{text}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-6, CODEXCLI-7: without the trust, a popup asks; *trust* records it in the config, keeps
// the rest of the config, and Codex starts with the hooks.
#[tokio::test(flavor = "multi_thread")]
async fn a_popup_asks_to_trust_the_hooks_of_zendo() {
    let (root, config, mut a) = codex_app("codex-hooks-popup", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    assert!(!query::agent(&a).slot_runs(0), "Codex waits for the answer");
    typ(&mut a, "y");
    wait(&mut a, "the hooks in the arguments", |a| {
        a.terminal_printed(0).contains("hooks.SessionStart=")
    });
    assert!(!popup(&a));
    assert!(trusted(&config));
    assert!(
        fs::read_to_string(&config)
            .unwrap()
            .starts_with(USER.trim_end()),
        "the config of the user stays"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-6: *no* starts Codex without the hooks, and the config stays.
#[tokio::test(flavor = "multi_thread")]
async fn no_starts_codex_without_the_hooks() {
    let (root, config, mut a) = codex_app("codex-hooks-no", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "n");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    assert!(
        !a.terminal_printed(0).contains("hooks."),
        "{}",
        a.terminal_printed(0)
    );
    assert_eq!(fs::read_to_string(&config).unwrap(), USER);
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-7, CODEXCLI-8: a record that fails leaves the config, says so, starts Codex without the
// hooks, and opens Codex with them in the `F5` terminal for its own review.
#[tokio::test(flavor = "multi_thread")]
async fn a_record_that_fails_opens_the_review_of_codex() {
    let (root, config, mut a) = codex_app("codex-hooks-fails", Some("model = [\n"));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "y");
    // The words of the failure stay for their reading time only: the test sees them when they come,
    // not after the start of the session, which can take longer on a loaded machine.
    wait(&mut a, "the words of the failed record", |a| {
        flash(a).contains("could not record")
    });
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    assert_eq!(fs::read_to_string(&config).unwrap(), "model = [\n");
    assert!(
        !a.terminal_printed(0).contains("hooks."),
        "{}",
        a.terminal_printed(0)
    );
    let f5 = terminal::shell(0);
    // The mock command line itself prints its options: the line that the shell echoes does not count.
    wait(&mut a, "the hooks in the F5 terminal", |a| {
        a.terminal_printed(f5).contains("mock cli: -c hooks.")
    });
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CODEXCLI-8: *trust in Codex* opens Codex with the hooks of zendo in the `F5` terminal and tells
// the user to trust them there; the session starts without them.
#[tokio::test(flavor = "multi_thread")]
async fn trust_in_codex_opens_its_review_in_f5() {
    let (root, _config, mut a) = codex_app("codex-hooks-in-codex", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "c");
    assert!(
        flash(&a).contains("trust the hooks of zendo there"),
        "{}",
        flash(&a)
    );
    let f5 = terminal::shell(0);
    // The mock command line itself prints its options: the line that the shell echoes does not count.
    wait(&mut a, "the hooks in the F5 terminal", |a| {
        a.terminal_printed(f5).contains("mock cli: -c hooks.")
    });
    // The hooks of the review run without zendo: their files are none (CODEXCLI-8).
    wait(&mut a, "the hook files of the F5 terminal", |a| {
        a.terminal_printed(f5)
            .contains("hook files: /dev/null /dev/null")
    });
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-32, CODEXCLI-6: after *no*, the popup does not come again until the hooks of zendo or the
// records of trust in the Codex config change.
#[tokio::test(flavor = "multi_thread")]
async fn no_is_kept_until_the_trust_changes() {
    let (root, config, mut a) = codex_app("codex-hooks-no-kept", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "n");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    a.stop_all();
    drop(a);
    let mut b = app_on(&root, |m| m);
    ctrl(&mut b, 'o');
    wait(&mut b, "the start of the session", |b| {
        b.terminal_printed(0).contains("resume s1")
    });
    assert!(!popup(&b), "the same state: no popup");
    assert!(
        !b.terminal_printed(0).contains("hooks."),
        "{}",
        b.terminal_printed(0)
    );
    b.stop_all();
    drop(b);
    fs::write(&config, format!("{USER}\n[hooks.state.\"/<session-flags>/config.toml:stop:0:0\"]\ntrusted_hash = \"sha256:1\"\n")).unwrap();
    let mut c = app_on(&root, |m| m);
    ctrl(&mut c, 'o');
    wait(&mut c, "the question of the trust", popup);
    c.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// The popup of the font recipe is open.
fn recipe_popup(a: &App) -> bool {
    query::overlays(a).has(Overlay::RecipeQuestion)
}

// CMD-31: after the upgrade of the top bar, zendo asks in popups the questions that the upgrade
// skipped: the trust of the hooks of zendo, where yes records it, and the font recipe, where yes
// runs `zendo setup fonts` in the `F5` terminal.
#[tokio::test(flavor = "multi_thread")]
async fn after_the_upgrade_of_the_top_bar_zendo_asks_what_it_skipped() {
    let (root, config, a) = codex_app("codex-hooks-after-upgrade", Some(USER));
    assert!(
        !popup(&a) && !recipe_popup(&a),
        "no question at a start that follows no upgrade"
    );
    drop(a);
    let recipes = root.join("terminal-fonts.toml");
    let mut b = app_on(&root, |m| app::Machine {
        after_upgrade: true,
        fonts: (Vec::new(), recipes.clone(), "test-term".into()),
        ..m
    });
    wait(&mut b, "the two questions", |b| popup(b) && recipe_popup(b));
    while popup(&b) || recipe_popup(&b) {
        typ(&mut b, "y");
        b.tick();
    }
    wait(&mut b, "the trust in the config of Codex", |_| {
        trusted(&config)
    });
    let f5 = terminal::shell(0);
    wait(&mut b, "the setup in the F5 terminal", |b| {
        b.terminal_printed(f5).contains("mock cli: setup fonts")
    });
    // The F5 shell has a terminal of its own: `zendo setup fonts` gets the one of the popup.
    wait(&mut b, "the name of the terminal", |b| {
        b.terminal_printed(f5).contains("zendo terminal: test-term")
    });
    b.stop_all();
    let _ = fs::remove_dir_all(&root);
}

/// Start the app of `root` again, as a new zendo.
fn again(root: &Path) -> App {
    app_on(root, |m| m)
}

// CMD-32: a yes is not kept: when the record of trust goes, the popup comes again.
#[tokio::test(flavor = "multi_thread")]
async fn a_removed_trust_brings_the_popup_again() {
    let (root, config, mut a) = codex_app("codex-hooks-removed", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "y");
    wait(&mut a, "the trust in the config of Codex", |_| {
        trusted(&config)
    });
    a.stop_all();
    drop(a);
    fs::write(&config, USER).unwrap();
    let mut b = again(&root);
    ctrl(&mut b, 'o');
    wait(&mut b, "the question of the trust", popup);
    b.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-32: a kept no goes when a check finds the hooks trusted, as after a trust in Codex; when the
// trust goes again, the popup comes again.
#[tokio::test(flavor = "multi_thread")]
async fn a_no_goes_when_codex_trusts_the_hooks() {
    let (root, config, mut a) = codex_app("codex-hooks-no-then-trust", Some(USER));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "n");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    a.stop_all();
    drop(a);
    codex_trust::record(&root.join("locks"), &config).unwrap();
    let mut b = again(&root);
    ctrl(&mut b, 'o');
    wait(&mut b, "the hooks in the arguments", |b| {
        b.terminal_printed(0).contains("hooks.SessionStart=")
    });
    b.stop_all();
    drop(b);
    fs::write(&config, USER).unwrap();
    let mut c = again(&root);
    ctrl(&mut c, 'o');
    wait(&mut c, "the question of the trust", popup);
    c.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-31: without a Codex home, the start after the upgrade asks nothing about Codex and makes no
// Codex config.
#[tokio::test(flavor = "multi_thread")]
async fn no_codex_no_question_after_the_upgrade() {
    let root = repo(
        "codex-hooks-upgrade-no-codex",
        &[("docs/notes/2026-12-10-a.md", "# A\n")],
    );
    let recipes = root.join("terminal-fonts.toml");
    let mut a = app_on(&root, |m| app::Machine {
        after_upgrade: true,
        fonts: (Vec::new(), recipes.clone(), "test-term".into()),
        ..m
    });
    wait(&mut a, "the question of the recipe", recipe_popup);
    wait(&mut a, "the answer of the check", |a| {
        !query::machine(a).codex.pending()
    });
    assert!(!popup(&a), "no question about Codex");
    assert!(!root.join("codex-home").exists());
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-33: a yes whose record failed leaves a mark: the next start asks again, with no start of
// Codex.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_record_asks_again_at_the_next_start() {
    let (root, _config, mut a) = codex_app("codex-hooks-retry", Some("model = [\n"));
    ctrl(&mut a, 'o');
    wait(&mut a, "the question of the trust", popup);
    typ(&mut a, "y");
    wait(&mut a, "the start of the session", |a| {
        a.terminal_printed(0).contains("resume s1")
    });
    a.stop_all();
    drop(a);
    let mut b = again(&root);
    wait(&mut b, "the question of the trust", popup);
    b.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-33: a mark whose state is fine now, a recorded trust and a working recipe, asks nothing and
// goes; a mark of the recipe whose recipe does not work asks in a popup.
#[tokio::test(flavor = "multi_thread")]
async fn a_mark_asks_only_while_its_state_is_not_fine() {
    let (root, config, a) = codex_app("codex-hooks-retry-fine", Some(USER));
    drop(a);
    codex_trust::record(&root.join("locks"), &config).unwrap();
    let recipes = root.join("terminal-fonts.toml");
    fs::write(&recipes, "[test-term]\nescape = \"x{font}\"\n").unwrap();
    let answers = Answers::at(root.join("answers.json"), root.join("locks"));
    let recipe_mark = answers::recipe_mark("test-term");
    answers.mark_retry(CODEX_TRUST).unwrap();
    answers.mark_retry(&recipe_mark).unwrap();
    let with_fonts = |m: app::Machine| app::Machine {
        fonts: (
            Vec::new(),
            root.join("terminal-fonts.toml"),
            "test-term".into(),
        ),
        ..m
    };
    let mut b = app_on(&root, with_fonts);
    wait(&mut b, "the end of the retries", |_| {
        answers.retries().is_empty()
    });
    assert!(!popup(&b) && !recipe_popup(&b));
    b.stop_all();
    drop(b);
    fs::remove_file(&recipes).unwrap();
    answers.mark_retry(CODEX_TRUST).unwrap();
    answers.mark_retry(&recipe_mark).unwrap();
    let mut c = app_on(&root, with_fonts);
    wait(&mut c, "the question of the recipe", recipe_popup);
    wait(&mut c, "the answer of the check", |c| {
        !query::machine(c).codex.pending()
    });
    // The check of the trust ran: it dropped the mark of the trust, and found the trust fine.
    assert_eq!(answers.retries(), slice::from_ref(&recipe_mark));
    assert!(!popup(&c), "the trust is fine");
    c.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// CMD-33: the mark of the font recipe asks in its terminal. That another terminal queues no check
// is `a_recipe_mark_counts_only_in_its_terminal`, at the core.
#[tokio::test(flavor = "multi_thread")]
async fn a_recipe_mark_asks_only_in_its_terminal() {
    let root = repo(
        "codex-hooks-recipe-terminal",
        &[("docs/notes/2026-12-10-a.md", "# A\n")],
    );
    let answers = Answers::at(root.join("answers.json"), root.join("locks"));
    let mark = answers::recipe_mark("other-term");
    answers.mark_retry(&mark).unwrap();
    let in_term = |name: &'static str| {
        let recipes = root.join("terminal-fonts.toml");
        move |m: app::Machine| app::Machine {
            fonts: (Vec::new(), recipes, name.into()),
            ..m
        }
    };
    let mut b = app_on(&root, in_term("other-term"));
    wait(&mut b, "the question of the recipe", recipe_popup);
    b.stop_all();
    let _ = fs::remove_dir_all(&root);
}
