//! The terminals of zendo (docs/zendo/terminal/terminal.md): shell blocks in the chat, `F5`, `alt-F5`, and the
//! `F5` and `[>]` terminals, with `/bin/sh` as the shell.
use crate::common;
use crate::common::session_key;
use common::waits::tick_until_told;
use common::{ctrl, draw, key, repo, status_bar, typ};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, process};
use zendo::core::agent::TranscriptMsg;
use zendo::core::app::query;
use zendo::core::app::{Focus, Item, Mode, SESSIONS, overlays};
use zendo::core::{agent, app};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::procs;
use zendo::runtime::platform::Driver as App;
use zendo::text::terminal::shell;

/// An app with `/bin/sh` for the terminals and the chat open on agent session 1.
fn app_with_shell(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let mut a = App::new(app::Config {
        programs: app::Programs {
            shell: Some("/bin/sh".into()),
            ..Default::default()
        },
        ..common::config(&root)
    })
    .unwrap();
    a.open_panel();
    (root, a)
}

/// An answer of the agent with one ` ```sh ` block, and the cursor of the transcript in that block.
/// `End` takes the answer into a transcript that already has the keys (PANES-51, PANES-54).
fn answer(a: &mut App, command: &str) {
    a.transcript(TranscriptMsg::Item {
        key: session_key(0),
        item: Item::Agent(format!("Run this:\n\n```sh\n{command}\n```\n")),
    });
    a.focus_on(Focus::Claude);
    a.agent_msg(agent::Msg::view_focus(true));
    draw(a, 120, 40);
    key(a, KeyCode::End);
    draw(a, 120, 40);
    // The last row of the transcript that is in a shell block: the last block is under it.
    let rows = query::agent(a).transcript_rows();
    let row = (0..rows)
        .rev()
        .find(|&row| {
            a.agent_msg(agent::Msg::view_place(row, 0));
            query::agent(a).transcript_block().is_some()
        })
        .expect("a shell block");
    a.agent_msg(agent::Msg::view_place(row, 0));
}

fn f5(a: &mut App, alt: bool) {
    a.on_key(KeyEvent::new(
        KeyCode::F(5),
        if alt {
            KeyModifiers::ALT
        } else {
            KeyModifiers::NONE
        },
    ));
}

/// The key of the previous session: alt-[ on Linux, alt-} on the Mac (TERM-49).
const PREV: char = if cfg!(target_os = "macos") { '}' } else { '[' };

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn alt_q(a: &mut App) {
    alt(a, 'q');
}

/// The size of the screen of the shell of slot `n`, as `stty size` gives it: `rows cols`.
fn stty_size(a: &mut App, n: usize) -> String {
    a.term_write(n, b"echo size=$(stty size)=\r");
    let tag = |a: &App| {
        a.terminal_text(n)
            .rsplit("size=")
            .next()
            .and_then(|t| t.split_once('='))
            .map(|(v, _)| v.to_string())
    };
    wait(a, "the size of the shell", |a| {
        a.terminal_text(n).matches("size=").count() >= 2 && tag(a).is_some_and(|v| !v.contains('$'))
    });
    tag(a).unwrap()
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows the terminals.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| {
        (0..10).map(|n| a.terminal_text(n)).collect::<String>()
    });
}

fn done(root: &Path, a: &mut App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
}

// TERM-1, TERM-2, TERM-5, TERM-12: F5 puts the block into the shell of the F5 terminal and does not
// run it; enter runs it. zendo itself runs the shell. The block is still on the line of the shell
// when the user types more on it: enter runs the block with what the user typed.
#[tokio::test(flavor = "multi_thread")]
async fn f5_puts_the_block_into_the_shell_and_does_not_run_it() {
    let (root, mut a) = app_with_shell("term-f5");
    answer(&mut a, "echo ran >> ran");
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "the F5 terminal shows in the chat pane"
    );
    wait(&mut a, "the block shows in the shell", |a| {
        a.terminal_text(shell(0)).contains("echo ran >> ran")
    });
    let pid = query::agent(&a).slot_pid(shell(0)).unwrap();
    let ppid = procs::list()
        .into_iter()
        .find(|p| p.pid == pid)
        .map(|p| p.ppid);
    assert_eq!(
        ppid,
        Some(process::id()),
        "zendo itself runs the shell, no multiplexer"
    );
    a.term_write(shell(0), b" typed");
    key(&mut a, KeyCode::Enter);
    let ran = || fs::read_to_string(root.join("ran")).unwrap_or_default();
    wait(&mut a, "enter runs the line of the shell", |_| {
        ran().ends_with('\n')
    });
    assert_eq!(
        ran(),
        "ran typed\n",
        "F5 does not run the command: the block was on the line when the user typed"
    );
    done(&root, &mut a);
}

// TERM-21: alt-F5 puts the block in and runs it.
#[tokio::test(flavor = "multi_thread")]
async fn alt_f5_runs_the_block() {
    let (root, mut a) = app_with_shell("term-alt-f5");
    answer(&mut a, "echo zendo-$((40+2))");
    f5(&mut a, true);
    wait(&mut a, "the block runs", |a| {
        a.terminal_text(shell(0)).contains("zendo-42")
    });
    done(&root, &mut a);
}

// TERM-2: a shell block does not run by itself: ten timer messages, each 20 ms after the one
// before on the clock of the model, start no terminal, and nothing can run the block.
#[tokio::test(flavor = "multi_thread")]
async fn a_shell_block_does_not_run_by_itself() {
    let (root, mut a) = app_with_shell("term-no-run");
    answer(&mut a, "touch ran");
    key(&mut a, KeyCode::Tab);
    (0..10).for_each(|_| a.pass(Duration::from_millis(20)));
    assert!(!query::agent(&a).slot_runs(shell(0)), "no terminal started");
    assert!(!root.join("ran").exists());
    done(&root, &mut a);
}

// TERM-1, TERM-3, TERM-6, TERM-22: while the F5 terminal runs a command, a block goes to a new [>]
// terminal; alt-q leaves a terminal and its command runs on.
#[tokio::test(flavor = "multi_thread")]
async fn a_busy_f5_terminal_opens_a_new_one() {
    let (root, mut a) = app_with_shell("term-busy");
    // A command that runs until its input ends: the stop at the end of the test.
    answer(&mut a, "cat >/dev/null");
    f5(&mut a, true);
    wait(&mut a, "the command runs in the F5 terminal", |a| {
        query::agent(a).terminal_busy(0)
    });
    alt_q(&mut a);
    assert_eq!(
        (query::agent(&a).full_screen(), query::agent(&a).pane_slot()),
        (None, None),
        "alt-q goes back to zendo"
    );
    answer(&mut a, "echo two-$((1+1))");
    f5(&mut a, true);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "a [>] terminal"
    );
    wait(&mut a, "the block runs in the [>] terminal", |a| {
        a.terminal_text(shell(1)).contains("two-2")
    });
    assert!(query::agent(&a).terminal_busy(0), "the command still runs");
    done(&root, &mut a);
}

// TERM-4, TERM-18: with five terminals that run a command, a block goes nowhere; quit asks first.
#[tokio::test(flavor = "multi_thread")]
async fn five_busy_terminals_take_nothing() {
    let (root, mut a) = app_with_shell("term-five");
    // A command that runs until its input ends: the stop at the end of the test.
    answer(&mut a, "cat >/dev/null");
    for i in 0..5 {
        f5(&mut a, true);
        assert_eq!(query::agent(&a).pane_slot(), Some(shell(i)));
        wait(&mut a, &format!("the command runs in terminal {i}"), |a| {
            query::agent(a).terminal_busy(i)
        });
        alt_q(&mut a);
    }
    answer(&mut a, "touch ran");
    f5(&mut a, true);
    assert_eq!(query::agent(&a).pane_slot(), None, "no new terminal");
    assert!(
        query::status(&a)
            .view()
            .said
            .is_some_and(|s| s.contains("terminals run")),
        "{:?}",
        query::status(&a).view().said
    );
    // Each busy terminal shows what it got before a mark that the test types after the F5: the
    // block is in none of them.
    (0..5).for_each(|i| a.term_write(shell(i), b"mark"));
    wait(&mut a, "each terminal shows the mark", |a| {
        (0..5).all(|i| a.terminal_text(shell(i)).contains("mark"))
    });
    assert!(
        (0..5).all(|i| !a.terminal_text(shell(i)).contains("touch ran")),
        "a terminal got the block"
    );
    assert!(!root.join("ran").exists());
    ctrl(&mut a, 'q');
    assert!(!a.settle_quit(), "quit asks while terminals run commands");
    done(&root, &mut a);
}

// TERM-8, TERM-11, TERM-14: the play button on the block; F5 outside a block shows the F5
// terminal; while the agent buttons are in the row above the chat, the terminal buttons start at
// the top of the right edge, with no line.
#[tokio::test(flavor = "multi_thread")]
async fn play_button_and_terminal_buttons() {
    let (root, mut a) = app_with_shell("term-buttons");
    answer(&mut a, "ls");
    let screen = draw(&mut a, 120, 40);
    assert!(
        screen.iter().any(|l| l.contains("▶")),
        "the play button:\n{}",
        screen.join("\n")
    );
    let col = |s: &str| screen.iter().position(|l| l.contains(s));
    let (f10, f5_row) = (col("F10").unwrap(), col(" F5 ").unwrap());
    assert!(
        screen[f10].contains("F6"),
        "the agent buttons in a row:\n{}",
        screen.join("\n")
    );
    assert!(
        f5_row == f10 + 2 && screen[f5_row].trim_end().ends_with("F5"),
        "F5 at the top of the right edge:\n{}",
        screen.join("\n")
    );
    assert!(
        !screen[..f5_row]
            .iter()
            .any(|l| l.trim_end().ends_with("────")),
        "no line above it:\n{}",
        screen.join("\n")
    );
    a.focus_on(Focus::Note);
    a.agent_msg(agent::Msg::view_focus(false));
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(SESSIONS),
        "F5 elsewhere shows the F5 terminal"
    );
    // A command that runs until its input ends: the stop at the end of the test.
    a.term_put(0, "cat >/dev/null", true);
    wait(&mut a, "the command runs in the F5 terminal", |a| {
        query::agent(a).terminal_busy(0)
    });
    alt_q(&mut a);
    let screen = draw(&mut a, 120, 40).join("\n");
    assert!(
        screen.contains("F5") && !screen.contains("F5•"),
        "the button has no dot:\n{screen}"
    );
    done(&root, &mut a);
}

// TERM-37, TERM-40, PANES-33: a terminal shows in the chat pane, the note stays on the screen, the
// shell gets the size of the chat pane, and the badge of the pane is `SHELL`.
#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_shows_in_the_chat_pane() {
    let (root, mut a) = app_with_shell("term-pane");
    answer(&mut a, "true");
    f5(&mut a, true);
    assert_eq!(
        (query::agent(&a).pane_slot(), query::agent(&a).full_screen()),
        (Some(shell(0)), None),
        "the chat pane, not the full screen"
    );
    let rows = draw(&mut a, 120, 40);
    let screen = rows.join("\n");
    assert!(
        screen.contains("# A") || screen.contains(" A"),
        "the note is on the screen:\n{screen}"
    );
    let bar = status_bar(&rows);
    assert!(
        bar.contains(" SHELL ") && !bar.contains(" CHAT "),
        "the badge of a shell: {bar}"
    );
    let size = stty_size(&mut a, shell(0));
    let cols: u16 = size.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert!(
        cols < 100,
        "the shell has the width of the chat pane, not of the screen: {size}"
    );
    done(&root, &mut a);
}

// TERM-38, TERM-39, TERM-40, TERM-42: ctrl-o makes the terminal full screen; there ctrl-o goes to
// the shell; after the user leaves, the terminal shows in the chat pane again.
#[tokio::test(flavor = "multi_thread")]
async fn ctrl_o_makes_the_terminal_full_screen() {
    let (root, mut a) = app_with_shell("term-full");
    f5(&mut a, false);
    assert_eq!(query::agent(&a).pane_slot(), Some(shell(0)));
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(0)),
        "ctrl-o: the full screen"
    );
    draw(&mut a, 120, 40);
    assert_eq!(
        stty_size(&mut a, shell(0)),
        "39 120",
        "the shell has the size of the screen"
    );
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(0)),
        "ctrl-o on the full screen goes to the shell"
    );
    alt_q(&mut a);
    assert_eq!(
        (query::agent(&a).full_screen(), query::agent(&a).pane_slot()),
        (None, None),
        "alt-q leaves the terminal"
    );
    f5(&mut a, false);
    assert_eq!(
        (query::agent(&a).pane_slot(), query::agent(&a).full_screen()),
        (Some(shell(0)), None),
        "the next time: the chat pane"
    );
    let screen = draw(&mut a, 120, 40).join("\n");
    assert!(
        screen.contains(" A"),
        "the note is on the screen:\n{screen}"
    );
    done(&root, &mut a);
}

// TERM-41, TERM-49: alt-] goes from the last agent session to F5, to each [>] terminal, then to
// agent session 1; alt-[ (alt-} on the Mac) goes the same way back.
#[tokio::test(flavor = "multi_thread")]
async fn alt_bracket_goes_through_the_terminals() {
    let (root, mut a) = app_with_shell("term-alt-bracket");
    // A command that runs until its input ends: the stop at the end of the test.
    answer(&mut a, "cat >/dev/null");
    f5(&mut a, true);
    wait(&mut a, "the command runs in the F5 terminal", |a| {
        query::agent(a).terminal_busy(0)
    });
    alt_q(&mut a);
    answer(&mut a, "true");
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "a [>] terminal runs"
    );
    a.switch_session(SESSIONS - 1);
    assert_eq!(
        query::agent(&a).pane_slot(),
        None,
        "the chat shows agent session 5"
    );
    alt(&mut a, ']');
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "after the last agent session: F5"
    );
    alt(&mut a, ']');
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "then the [>] terminal"
    );
    alt(&mut a, ']');
    assert_eq!(
        (query::agent(&a).pane_slot(), query::state(&a).session),
        (None, 0),
        "then agent session 1"
    );
    alt(&mut a, PREV);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "back: the [>] terminal"
    );
    alt(&mut a, PREV);
    assert_eq!(query::agent(&a).pane_slot(), Some(shell(0)), "then F5");
    alt(&mut a, PREV);
    assert_eq!(
        (query::agent(&a).pane_slot(), query::state(&a).session),
        (None, SESSIONS - 1),
        "then agent session 5"
    );
    done(&root, &mut a);
}

// FLOAT-14, TERM-13: alt-n on the full screen of a terminal opens the float over it, and the shell
// does not get the key; esc gives back the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn alt_n_opens_the_float_over_a_full_screen_session() {
    let (root, mut a) = app_with_shell("term-float");
    f5(&mut a, false);
    ctrl(&mut a, 'o');
    assert_eq!(query::agent(&a).full_screen(), Some(shell(0)));
    alt(&mut a, 'n');
    assert!(
        query::docs(&a).writer().float().is_some(),
        "the float is open"
    );
    let screen = draw(&mut a, 120, 40).join("\n");
    assert!(
        screen.contains("new note"),
        "the float is on the screen:\n{screen}"
    );
    typ(&mut a, "x");
    assert_eq!(
        query::docs(&a).writer().editor().text(),
        "# \n\nx",
        "the keys go to the float"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (
            query::docs(&a).writer().float().is_none(),
            query::agent(&a).full_screen()
        ),
        (true, Some(shell(0))),
        "back on the full screen"
    );
    done(&root, &mut a);
}

// FIND-15, TERM-13: alt-/ on the full screen of a terminal opens the find panel over it; esc gives
// back the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn alt_slash_opens_find_over_a_full_screen_session() {
    let (root, mut a) = app_with_shell("term-find");
    f5(&mut a, false);
    ctrl(&mut a, 'o');
    assert_eq!(query::agent(&a).full_screen(), Some(shell(0)));
    alt(&mut a, '/');
    assert!(
        query::overlays(&a).has(overlays::Overlay::Find),
        "the find panel is open"
    );
    let screen = draw(&mut a, 120, 40).join("\n");
    assert!(
        screen.contains(" FIND "),
        "the panel is on the screen:\n{screen}"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (
            query::docs(&a).writer().mode(),
            query::agent(&a).full_screen()
        ),
        (Mode::Read, Some(shell(0))),
        "back on the full screen"
    );
    done(&root, &mut a);
}

// FIND-23: on the full screen of a session, `/` goes to the program and does not open the find
// panel.
#[tokio::test(flavor = "multi_thread")]
async fn slash_goes_to_a_full_screen_session() {
    let (root, mut a) = app_with_shell("term-slash");
    f5(&mut a, false);
    ctrl(&mut a, 'o');
    assert_eq!(query::agent(&a).full_screen(), Some(shell(0)));
    // Keys typed before the prompt echo in front of it ("e$ cho a/b"): wait for the prompt first.
    wait(&mut a, "the prompt of the shell", |a| {
        a.terminal_text(shell(0)).contains('$')
    });
    typ(&mut a, "echo a/b");
    key(&mut a, KeyCode::Enter);
    assert!(
        !query::overlays(&a).has(overlays::Overlay::Find),
        "the panel does not open"
    );
    wait(&mut a, "the shell prints a/b", |a| {
        a.terminal_text(shell(0))
            .lines()
            .any(|l| l.trim_end() == "a/b")
    });
    done(&root, &mut a);
}

// TERM-51: on the full screen, alt-] and alt-[ (alt-} on the Mac) show the next or the previous terminal that
// runs on the full screen, and no agent session is left out: one without Claude Code shows its chat.
#[tokio::test(flavor = "multi_thread")]
async fn alt_bracket_keeps_the_full_screen() {
    let (root, mut a) = app_with_shell("term-full-ring");
    // A command that runs until its input ends: the stop at the end of the test.
    answer(&mut a, "cat >/dev/null");
    f5(&mut a, true);
    wait(&mut a, "the command runs in the F5 terminal", |a| {
        query::agent(a).terminal_busy(0)
    });
    alt_q(&mut a);
    answer(&mut a, "true");
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "a [>] terminal runs"
    );
    alt(&mut a, PREV);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "F5 in the chat pane"
    );
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(0)),
        "F5 on the full screen"
    );
    alt(&mut a, ']');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(1)),
        "the [>] terminal on the full screen"
    );
    alt(&mut a, PREV);
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(0)),
        "back: F5 on the full screen"
    );
    alt(&mut a, PREV);
    assert_eq!(
        (
            query::agent(&a).full_screen(),
            query::agent(&a).pane_slot(),
            query::state(&a).session
        ),
        (None, None, SESSIONS - 1),
        "agent session 5 runs no Claude Code: its chat"
    );
    alt(&mut a, PREV);
    assert_eq!(
        (
            query::agent(&a).full_screen(),
            query::agent(&a).pane_slot(),
            query::state(&a).session
        ),
        (None, None, SESSIONS - 2),
        "from the chat: the ring of the chat"
    );
    done(&root, &mut a);
}

/// A left click at column `x`, row `y`.
fn click(a: &mut App, x: u16, y: u16) {
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
}

/// Draw, and click the `[+]` button; false when the screen has no `[+]`.
fn click_plus(a: &mut App) -> bool {
    let screen = draw(a, 120, 40);
    let Some((y, line)) = screen.iter().enumerate().find(|(_, l)| l.contains("[+]")) else {
        return false;
    };
    let x = line[..line.find("[+]").unwrap()].chars().count() + 1;
    click(a, x as u16, y as u16);
    true
}

// TERM-53, TERM-54: the [+] button under the terminal buttons starts a new [>] terminal and shows
// it in the chat pane; with four [>] terminals open, the button goes away.
#[tokio::test(flavor = "multi_thread")]
async fn the_plus_button_opens_a_new_terminal() {
    let (root, mut a) = app_with_shell("term-plus");
    for i in 1..5 {
        assert!(
            click_plus(&mut a),
            "the [+] button with {} [>] terminals",
            i - 1
        );
        assert_eq!(
            (
                query::agent(&a).pane_slot(),
                query::agent(&a).slot_runs(shell(i))
            ),
            (Some(shell(i)), true),
            "[+] opens [>] {i}"
        );
    }
    let screen = draw(&mut a, 120, 40).join("\n");
    assert_eq!(
        screen
            .lines()
            .filter(|l| l.trim_end().ends_with("[>]"))
            .count(),
        4,
        "four [>] buttons:\n{screen}"
    );
    assert!(
        !screen.contains("[+]"),
        "no [+] with four [>] terminals:\n{screen}"
    );
    done(&root, &mut a);
}

// TERM-11, TERM-52: F5 outside a terminal shows the F5 terminal; F5 in a terminal shows the next
// one: F5, the [>] terminals from the top, then F5 again; on the full screen too, in the chat pane.
#[tokio::test(flavor = "multi_thread")]
async fn f5_goes_through_the_terminals() {
    let (root, mut a) = app_with_shell("term-f5-ring");
    assert!(
        click_plus(&mut a) && click_plus(&mut a),
        "two [>] terminals"
    );
    alt_q(&mut a);
    a.focus_on(Focus::Note);
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "F5 outside a terminal: the F5 terminal"
    );
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(1)),
        "then the first [>] terminal"
    );
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(2)),
        "then the second [>] terminal"
    );
    f5(&mut a, false);
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "then F5 again"
    );
    ctrl(&mut a, 'o');
    assert_eq!(
        query::agent(&a).full_screen(),
        Some(shell(0)),
        "the full screen"
    );
    f5(&mut a, false);
    assert_eq!(
        (query::agent(&a).pane_slot(), query::agent(&a).full_screen()),
        (Some(shell(1)), None),
        "F5 on the full screen: the next one in the chat pane"
    );
    done(&root, &mut a);
}

// FLOAT-10, FLOAT-14, OVERLAY-2: a paste in the float over a full-screen terminal goes into the
// float, not into the terminal behind it.
#[tokio::test(flavor = "multi_thread")]
async fn a_paste_in_the_float_over_a_full_screen_terminal_goes_into_the_float() {
    let (root, mut a) = app_with_shell("term-float-paste");
    f5(&mut a, false);
    ctrl(&mut a, 'o');
    assert_eq!(query::agent(&a).full_screen(), Some(shell(0)));
    alt(&mut a, 'n');
    a.on_paste("PASTED".to_string());
    let text = query::docs(&a).writer().editor().text();
    done(&root, &mut a);
    assert!(
        text.contains("PASTED"),
        "the paste went to the terminal, not the float: {text:?}"
    );
}
