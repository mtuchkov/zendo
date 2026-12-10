//! The result of the last command of a terminal (docs/zendo/terminal/terminal-output.md): `alt-o` in the input
//! of a chat, the OSC 133 marks that the shell of the user sends, and a shell without marks.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app::{Focus, Item, session_key};
use zendo::runtime::Driver as App;
use zendo::session::shell;

/// An app with `program` for the terminals, a home directory with `bashrc`, and the chat open.
fn app_with(name: &str, program: &str, bashrc: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let home = root.join(".home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join(".bashrc"), bashrc).unwrap();
    let programs = zendo::core::app::Programs { shell: Some(program.into()), home: Some(home), ..Default::default() };
    let mut a = zendo::runtime::Driver::new(zendo::core::app::Config { programs, ..common::config(&root) }).unwrap();
    a.open_panel();
    (root, a)
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// Tick until `done` holds, at most `secs` seconds.
fn wait(a: &mut App, secs: u64, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done(a) {
        assert!(Instant::now() < end, "timeout:\n{}", (5..10).map(|n| a.terminal_text(n)).collect::<Vec<_>>().join("\n----\n"));
        a.tick();
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Run `command` in terminal `i` when its prompt is ready, and wait for its result.
fn run(a: &mut App, i: usize, command: &str) {
    a.term_put(i, command, true);
    wait(a, 10, |a| a.agent.cli().result(shell(i)).is_some_and(|o| o.done && o.command.contains(command)));
}

/// Back in the input of the chat of agent session 1.
fn to_input(a: &mut App) {
    alt(a, 'q');
    a.focus_on(Focus::Claude);
    a.agent_msg(zendo::core::agent::Msg::View(zendo::core::app::ViewMsg::Focus(false)));
}

fn input(a: &App) -> String {
    zendo::core::app::info::composer(a).input().lines.join("\n")
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = std::fs::remove_dir_all(root);
}

/// A `.bashrc` that sends the OSC 133 marks itself, as a shell integration of the user does.
const BASHRC_WITH_MARKS: &str = r#"PS1='PROMPT> '
__marks_end() { local s=$?; printf '\033]133;D;%s\007' "$s"; return $s; }
PROMPT_COMMAND=__marks_end
PS1="\[\033]133;A\007\]${PS1}\[\033]133;B\007\]"
PS0=$'\033]133;C\007'
"#;

// TERM-23, TERM-24, TERM-25, TERM-26: alt-o puts the command, the exit code and the output into the
// input, without the prompt, and does not send it. The marks come from the `.bashrc` of the user.
#[tokio::test(flavor = "multi_thread")]
async fn alt_o_puts_the_result_into_the_input_and_does_not_send_it() {
    let (root, mut a) = app_with("out-alt-o", "bash", BASHRC_WITH_MARKS);
    key(&mut a, KeyCode::F(5));
    run(&mut a, 0, "echo zendo-out; false");
    to_input(&mut a);
    alt(&mut a, 'o');
    let text = input(&a);
    assert!(text.contains("echo zendo-out; false") && text.contains("exit 1") && text.contains("zendo-out"), "{text}");
    assert!(!text.contains("PROMPT>"), "no prompt: {text}");
    let sent = a.agent.threads().get(&session_key(0)).is_some_and(|t| t.items.iter().any(|i| matches!(i, Item::User(_))));
    assert!(!sent, "the agent got no message");
    done(&root, &mut a);
}

// TERM-27: a shell without marks gives the output, and the exit code is unknown.
#[tokio::test(flavor = "multi_thread")]
async fn a_shell_without_marks_gives_the_output_and_no_exit_code() {
    let (root, mut a) = app_with("out-sh", "/bin/sh", "");
    key(&mut a, KeyCode::F(5));
    run(&mut a, 0, "echo plain-out");
    to_input(&mut a);
    alt(&mut a, 'o');
    let text = input(&a);
    assert!(text.contains("plain-out") && text.contains("exit code unknown"), "{text}");
    done(&root, &mut a);
}

/// The F5 terminal ran `echo first` and a `[>]` terminal `echo second`; the user viewed `[>]`,
/// then `F5`, and is back in the input.
fn two_results(name: &str) -> (PathBuf, App) {
    let (root, mut a) = app_with(name, "/bin/sh", "");
    key(&mut a, KeyCode::F(5));
    a.term_put(0, "sleep 1; echo first", true);
    wait(&mut a, 10, |a| a.agent.cli().busy(0));
    a.agent_msg(zendo::core::agent::Msg::Terms(zendo::core::terms_io::choice::Msg::Put { command: "echo second".into(), run: true }));
    assert_eq!(a.agent.cli().pane(), Some(shell(1)), "the [>] terminal");
    wait(&mut a, 10, |a| a.agent.cli().result(shell(1)).is_some_and(|o| o.done && o.text.contains("second")));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    assert_eq!(a.agent.cli().pane(), Some(shell(0)), "the F5 terminal");
    wait(&mut a, 10, |a| a.agent.cli().result(shell(0)).is_some_and(|o| o.done && o.text.contains("first")));
    to_input(&mut a);
    (root, a)
}

// TERM-24: alt-o takes the terminal that the user viewed last.
#[tokio::test(flavor = "multi_thread")]
async fn alt_o_takes_the_terminal_viewed_last() {
    let (root, mut a) = two_results("out-last");
    alt(&mut a, 'o');
    let text = input(&a);
    assert!(text.contains("first") && !text.contains("second"), "{text}");
    done(&root, &mut a);
}

// TERM-28, TERM-29: alt-o again goes to the next terminal, and then from the start again; the
// terminal without a result does not count.
#[tokio::test(flavor = "multi_thread")]
async fn alt_o_again_goes_through_the_terminals() {
    let (root, mut a) = two_results("out-again");
    a.open_shell(2, &root);
    for want in ["first", "second", "first"] {
        alt(&mut a, 'o');
        let text = input(&a);
        assert!(text.contains(want) && text.matches("echo ").count() == 1, "{want}: {text}");
    }
    done(&root, &mut a);
}

// TERM-30: the result of a command that runs is the output so far, marked as not complete.
#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_runs_gives_output_that_is_not_complete() {
    let (root, mut a) = app_with("out-runs", "/bin/sh", "");
    key(&mut a, KeyCode::F(5));
    a.term_put(0, "echo part; sleep 30", true);
    wait(&mut a, 10, |a| a.agent.cli().result(shell(0)).is_some_and(|o| o.text.contains("part")));
    to_input(&mut a);
    alt(&mut a, 'o');
    let text = input(&a);
    assert!(text.contains("part") && text.contains("not complete"), "{text}");
    done(&root, &mut a);
}

// TERM-31: without a result, alt-o puts nothing and tells why.
#[tokio::test(flavor = "multi_thread")]
async fn no_result_puts_nothing() {
    let (root, mut a) = app_with("out-none", "/bin/sh", "");
    a.focus_on(Focus::Claude);
    alt(&mut a, 'o');
    assert_eq!(input(&a), "");
    assert!(a.status.flash().as_ref().is_some_and(|(s, _)| s.contains("no terminal")), "{:?}", a.status.flash());
    done(&root, &mut a);
}

// TERM-32: of a long output, the last 500 lines, and how many lines were dropped.
#[tokio::test(flavor = "multi_thread")]
async fn a_long_output_keeps_the_last_500_lines() {
    let (root, mut a) = app_with("out-long", "bash", "");
    key(&mut a, KeyCode::F(5));
    run(&mut a, 0, "seq 1 600");
    to_input(&mut a);
    alt(&mut a, 'o');
    let text = input(&a);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"101") && lines.contains(&"600") && !lines.contains(&"100"), "{text}");
    assert!(text.contains("100 earlier lines dropped"), "{text}");
    done(&root, &mut a);
}

/// TERM-77: zendo starts `program` as it is: the shell reads `rc` at `file` in the home of the user,
/// shows the prompt of the user, and gets no startup file, no `ZDOTDIR` and no `ENV` from zendo.
/// zendo writes no file of a shell, and the file of the user stays the same.
fn the_shell_starts_as_it_is(name: &str, program: &str, file: &str, rc: &str) {
    if std::process::Command::new(program).arg("-c").arg("true").status().is_err() {
        return eprintln!("{program} is not installed: skipped");
    }
    let (root, mut a) = app_with(name, program, "");
    let path = root.join(".home").join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, rc).unwrap();
    key(&mut a, KeyCode::F(5));
    run(&mut a, 0, "echo \"rc=$ZENDO_RC z=$ZDOTDIR e=$ENV\"");
    let o = a.agent.cli().result(shell(0)).unwrap();
    assert_eq!(o.text.as_str(), "rc=from-rc z= e=", "{program}: only the files of the user");
    let screen = a.terminal_text(shell(0));
    assert!(screen.contains("PROMPT>"), "{program}: the prompt of the user:\n{screen}");
    assert!(!root.join(".zendo/shell").exists(), "{program}: zendo wrote no file of a shell");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), rc);
    done(&root, &mut a);
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_starts_as_it_is() {
    the_shell_starts_as_it_is("out-rc", "bash", ".bashrc", "export ZENDO_RC=from-rc\nPS1='PROMPT> '\n");
}

// TERM-77: the same for zsh, with a prompt as oh-my-zsh sets it.
#[tokio::test(flavor = "multi_thread")]
async fn zsh_starts_as_it_is() {
    let rc = "export ZENDO_RC=from-rc\nsetopt prompt_subst\nPROMPT='%F{cyan}PROMPT>%f '\n";
    the_shell_starts_as_it_is("out-zsh", "zsh", ".zshrc", rc);
}

// TERM-77: the same for fish.
#[tokio::test(flavor = "multi_thread")]
async fn fish_starts_as_it_is() {
    let rc = "set -gx ZENDO_RC from-rc\nfunction fish_prompt; echo -n 'PROMPT> '; end\n";
    the_shell_starts_as_it_is("out-fish", "fish", ".config/fish/config.fish", rc);
}

// TERM-27, TERM-33: a shell without marks and a prompt of a theme (oh-my-zsh): the command that the
// user typed is the result, without the prompt (issue #96).
#[tokio::test(flavor = "multi_thread")]
async fn a_typed_command_without_marks_has_no_prompt() {
    let (root, mut a) = app_with("out-typed", "bash", "PS1='➜  at-repo git:(x) ✗ '\n");
    key(&mut a, KeyCode::F(5));
    wait(&mut a, 10, |a| a.terminal_text(5).contains("✗"));
    "echo zendo-out; false".chars().for_each(|c| key(&mut a, KeyCode::Char(c)));
    key(&mut a, KeyCode::Enter);
    wait(&mut a, 10, |a| a.agent.cli().result(shell(0)).is_some_and(|o| o.done && o.text.contains("zendo-out")));
    let o = a.agent.cli().result(shell(0)).unwrap();
    assert_eq!((o.command.as_str(), o.exit, o.text.as_str()), ("echo zendo-out; false", None, "zendo-out"));
    done(&root, &mut a);
}
