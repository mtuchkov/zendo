//! The result of the last command of a terminal (docs/zendo/terminal/terminal-output.md): `alt-o` in the input
//! of a chat, the OSC 133 marks that the shell of the user sends, and a shell without marks.
use crate::common;
use crate::common::session_key;
use common::waits::tick_until_told;
use common::{key, repo};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::{Path, PathBuf};
use std::{fs, process};
use zendo::core::agent::terms_io;
use zendo::core::app::query;
use zendo::core::app::{Focus, Item, ViewMsg};
use zendo::core::{agent, app};
use zendo::runtime::platform::Driver as App;
use zendo::text::terminal::shell;

/// An app with `program` for the terminals, a home directory with `bashrc`, and the chat open.
fn app_with(name: &str, program: &str, bashrc: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let home = root.join(".home");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join(".bashrc"), bashrc).unwrap();
    let programs = app::Programs {
        shell: Some(program.into()),
        home: Some(home),
        ..Default::default()
    };
    let mut a = App::new(app::Config {
        programs,
        ..common::config(&root)
    })
    .unwrap();
    a.open_panel();
    (root, a)
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows the terminals.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| {
        (5..10)
            .map(|n| a.terminal_text(n))
            .collect::<Vec<_>>()
            .join("\n----\n")
    });
}

/// The result of terminal `i` as the input gets it (TERM-33): whether its command ended, the line
/// of the command, and the output.
fn result(a: &App, i: usize) -> Option<(bool, String, String)> {
    let text = query::agent(a).result_text(shell(i), "t")?;
    let (head, rest) = text.split_once("\n```text\n")?;
    let output = rest.strip_suffix("\n```\n")?;
    let ended = !head.contains("runs, not complete");
    Some((ended, head.to_string(), output.to_string()))
}

/// Run `command` in terminal `i` when its prompt is ready, and wait for its result.
fn run(a: &mut App, i: usize, command: &str) {
    a.term_put(i, command, true);
    wait(a, &format!("the result of {command}"), |a| {
        result(a, i).is_some_and(|(ended, head, _)| ended && head.contains(command))
    });
}

/// Back in the input of the chat of agent session 1.
fn to_input(a: &mut App) {
    alt(a, 'q');
    a.focus_on(Focus::Claude);
    a.agent_msg(agent::Msg::View(ViewMsg::Focus(false)));
}

fn input(a: &App) -> String {
    common::input::text(a)
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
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
    assert!(
        text.contains("echo zendo-out; false")
            && text.contains("exit 1")
            && text.contains("zendo-out"),
        "{text}"
    );
    assert!(!text.contains("PROMPT>"), "no prompt: {text}");
    let sent = query::agent(&a)
        .threads()
        .get(&session_key(0))
        .is_some_and(|t| t.items.iter().any(|i| matches!(i, Item::User(_))));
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
    assert!(
        text.contains("plain-out") && text.contains("exit code unknown"),
        "{text}"
    );
    done(&root, &mut a);
}

/// The F5 terminal ran `echo first` and a `[>]` terminal `echo second`; the user viewed `[>]`,
/// then `F5`, and is back in the input.
fn two_results(name: &str) -> (PathBuf, App) {
    let (root, mut a) = app_with(name, "/bin/sh", "");
    key(&mut a, KeyCode::F(5));
    // The command of the F5 terminal runs until the test makes the file `go`, in the folder of the
    // shell: a short command fits on one line of the terminal, whatever the temporary folder.
    let go = root.join("go");
    a.term_put(
        0,
        "sh -c 'until [ -e go ]; do sleep 0.01; done'; echo first",
        true,
    );
    wait(&mut a, "the F5 terminal runs its command", |a| {
        query::agent(a).terminal_busy(0)
    });
    a.agent_msg(agent::Msg::Terms(terms_io::Msg::Put {
        command: "echo second".into(),
        run: true,
    }));
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "the [>] terminal"
    );
    wait(&mut a, "the result of the [>] terminal", |a| {
        result(a, 1).is_some_and(|(ended, _, output)| ended && output.contains("second"))
    });
    fs::write(&go, "").unwrap();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "the F5 terminal"
    );
    wait(&mut a, "the result of the F5 terminal", |a| {
        result(a, 0).is_some_and(|(ended, _, output)| ended && output.contains("first"))
    });
    // TERM-78: the whole output, so that a tail of the echo cannot pass (#216).
    for (i, want) in [(0, "first"), (1, "second")] {
        let output = result(&a, i).map(|(_, _, output)| output);
        assert_eq!(output.as_deref(), Some(want), "the output of terminal {i}");
    }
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
        assert!(
            text.contains(want) && text.matches("echo ").count() == 1,
            "{want}: {text}"
        );
    }
    done(&root, &mut a);
}

// TERM-30: the result of a command that runs is the output so far, marked as not complete.
#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_runs_gives_output_that_is_not_complete() {
    let (root, mut a) = app_with("out-runs", "/bin/sh", "");
    key(&mut a, KeyCode::F(5));
    // The command runs until the end of the test.
    a.term_put(0, "echo part; cat >/dev/null", true);
    wait(&mut a, "the output so far", |a| {
        result(a, 0).is_some_and(|(_, _, output)| output.contains("part"))
    });
    to_input(&mut a);
    alt(&mut a, 'o');
    let text = input(&a);
    assert!(
        text.contains("part") && text.contains("not complete"),
        "{text}"
    );
    done(&root, &mut a);
}

// TERM-31: without a result, alt-o puts nothing and tells why.
#[tokio::test(flavor = "multi_thread")]
async fn no_result_puts_nothing() {
    let (root, mut a) = app_with("out-none", "/bin/sh", "");
    a.focus_on(Focus::Claude);
    alt(&mut a, 'o');
    assert_eq!(input(&a), "");
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|s| s.contains("no terminal")),
        "{:?}",
        query::status(&a).view().said
    );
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
    assert!(
        lines.contains(&"101") && lines.contains(&"600") && !lines.contains(&"100"),
        "{text}"
    );
    assert!(text.contains("100 earlier lines dropped"), "{text}");
    done(&root, &mut a);
}

/// TERM-77: zendo starts `program` as it is: the shell reads `rc` at `file` in the home of the user,
/// shows the prompt of the user, and gets no startup file, no `ZDOTDIR` and no `ENV` from zendo.
/// zendo writes no file of a shell, and the file of the user stays the same.
fn the_shell_starts_as_it_is(name: &str, program: &str, file: &str, rc: &str) {
    if process::Command::new(program)
        .arg("-c")
        .arg("true")
        .status()
        .is_err()
    {
        return eprintln!("{program} is not installed: skipped");
    }
    let (root, mut a) = app_with(name, program, "");
    let path = root.join(".home").join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, rc).unwrap();
    key(&mut a, KeyCode::F(5));
    run(&mut a, 0, "echo \"rc=$ZENDO_RC z=$ZDOTDIR e=$ENV\"");
    let (_, _, output) = result(&a, 0).unwrap();
    assert_eq!(
        output.as_str(),
        "rc=from-rc z= e=",
        "{program}: only the files of the user"
    );
    let screen = a.terminal_text(shell(0));
    assert!(
        screen.contains("PROMPT>"),
        "{program}: the prompt of the user:\n{screen}"
    );
    assert!(
        !root.join(".zendo/shell").exists(),
        "{program}: zendo wrote no file of a shell"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), rc);
    done(&root, &mut a);
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_starts_as_it_is() {
    the_shell_starts_as_it_is(
        "out-rc",
        "bash",
        ".bashrc",
        "export ZENDO_RC=from-rc\nPS1='PROMPT> '\n",
    );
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
    wait(&mut a, "the prompt of the theme", |a| {
        a.terminal_text(shell(0)).contains('✗')
    });
    "echo zendo-out; false"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    // The command is the line on the screen at `enter`: the user presses it after the shell echoed
    // the last key.
    wait(&mut a, "the echo of the typed command", |a| {
        a.terminal_text(shell(0)).contains("echo zendo-out; false")
    });
    key(&mut a, KeyCode::Enter);
    wait(&mut a, "the result of the typed command", |a| {
        result(a, 0).is_some_and(|(ended, _, out)| ended && out.contains("zendo-out"))
    });
    let (_, head, output) = result(&a, 0).unwrap();
    assert!(
        head.contains("`echo zendo-out; false`") && !head.contains('✗'),
        "the command without the prompt: {head}"
    );
    assert!(head.contains("exit code unknown"), "{head}");
    assert_eq!(output, "zendo-out");
    done(&root, &mut a);
}
