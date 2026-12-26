//! The mouse in a terminal (docs/zendo/terminal/terminal-mouse.md): the wheel and the selection, in the chat
//! pane and on the full screen, with `/bin/sh` as the shell.
use crate::common;
use common::waits::{tick_until_told, wait_for};
use common::{ctrl, draw, repo};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::app;
use zendo::core::app::Focus;
use zendo::core::app::query;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::platform::Driver as App;
use zendo::text::terminal::shell;

const W: u16 = 160;
const H: u16 = 40;

fn mouse(a: &mut App, kind: MouseEventKind, column: u16, row: u16) {
    a.on_mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows the F5 terminal.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| a.terminal_text(shell(0)));
}

/// The F5 terminal, in the chat pane or on the full screen (`full`).
fn open(name: &str, full: bool) -> (PathBuf, App) {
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
    a.on_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE));
    draw(&mut a, W, H);
    if full {
        ctrl(&mut a, 'o');
        draw(&mut a, W, H);
    }
    (root, a)
}

/// The F5 terminal with 200 numbered lines printed, and the prompt of the shell after them: the
/// screen does not move any more.
fn terminal(name: &str, full: bool) -> (PathBuf, App) {
    let (root, mut a) = open(name, full);
    a.term_write(shell(0), b"seq -f 'line-%g' 1 200\r");
    wait(&mut a, "the prompt after the 200 lines", |a| {
        a.terminal_text(shell(0))
            .rsplit_once("line-200")
            .is_some_and(|(_, after)| after.contains('$'))
    });
    (root, a)
}

/// The F5 terminal with a program that sends `modes` to the terminal, takes each byte as it comes
/// with no echo, prints `MARK` in its top left corner, and then prints each byte that it gets
/// (`cat -v`); a byte that comes before `cat` reads waits for it. The cell of `MARK` on the
/// screen.
fn program(name: &str, full: bool, modes: &str) -> (PathBuf, App, (u16, u16)) {
    let (root, mut a) = open(name, full);
    let command =
        format!("printf '{modes}\\033[2J\\033[H'; stty -icanon -echo; printf MARK; cat -v\r");
    a.term_write(shell(0), command.as_bytes());
    wait(&mut a, "the program prints MARK", |a| {
        a.terminal_text(shell(0)).starts_with("MARK")
    });
    let at = find(&draw(&mut a, W, H), "MARK");
    (root, a, at)
}

/// What the program got: the text on its screen after `MARK`, once it has `want` in it, at most
/// `WITHIN`.
fn got(a: &mut App, want: &str) -> String {
    wait_for(&format!("the program gets {want}"), || {
        // The screen of the terminal comes to the model as a message of the runtime.
        a.poll_terminals();
        let text = a.terminal_text(shell(0)).replace('\n', "");
        if text.contains(want) {
            Ok(text)
        } else {
            Err(text)
        }
    })
}

fn done(root: PathBuf, mut a: App) {
    a.stop_all();
    let _ = fs::remove_dir_all(root);
}

/// The cell of the first char of `text` on the screen.
fn find(screen: &[String], text: &str) -> (u16, u16) {
    let (y, row) = screen
        .iter()
        .enumerate()
        .find(|(_, r)| r.contains(text))
        .unwrap_or_else(|| panic!("no {text}:\n{}", screen.join("\n")));
    let x = row
        .chars()
        .collect::<Vec<_>>()
        .windows(text.chars().count())
        .position(|w| w.iter().collect::<String>() == text)
        .unwrap();
    (x as u16, y as u16)
}

fn wheel_shows_earlier_lines(name: &str, full: bool) {
    let (root, mut a) = terminal(name, full);
    let screen = draw(&mut a, W, H);
    let (x, y) = find(&screen, "line-200");
    assert!(!screen.iter().any(|r| r.contains("line-130")));
    // Twenty notches of the wheel, each 50 ms after the one before on the clock of the model.
    for _ in 0..20 {
        mouse(&mut a, MouseEventKind::ScrollUp, x, y);
        a.pass(Duration::from_millis(50));
    }
    let screen = draw(&mut a, W, H);
    assert!(
        screen.iter().any(|r| r.contains("line-130")),
        "the wheel shows earlier lines:\n{}",
        screen.join("\n")
    );
    done(root, a);
}

fn drag_copies(name: &str, full: bool) {
    let (root, mut a) = terminal(name, full);
    let screen = draw(&mut a, W, H);
    let (x, y) = find(&screen, "line-199");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 7, y);
    let screen = draw(&mut a, W, H);
    assert!(
        screen.iter().any(|r| r.contains("line-199")),
        "the terminal stays on the screen"
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 7, y);
    draw(&mut a, W, H);
    assert_eq!(
        a.clip(),
        Some("line-199"),
        "the release copies the selection"
    );
    done(root, a);
}

// D-R1-2, PANES-44, TERM-46: alt at the release of a drag over the terminal in the chat pane puts
// the text into the chat as a chip from the terminal, as the pane slot of the copy names it.
#[tokio::test(flavor = "multi_thread")]
async fn alt_and_a_drag_over_a_terminal_put_its_text_into_the_chat() {
    let (root, mut a) = terminal("term-drag-chat", false);
    let screen = draw(&mut a, W, H);
    let (x, y) = find(&screen, "line-199");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), x + 7, y);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x + 7,
        row: y,
        modifiers: KeyModifiers::ALT,
    });
    draw(&mut a, W, H);
    let texts = common::input::chip_texts(&a);
    let from = |t: &String| t.starts_with("Text from the terminal:") && t.contains("line-199");
    assert!(texts.iter().any(from), "{texts:?}");
    done(root, a);
}

/// SGR mouse reports: press and release (1000), drag (1002), in the SGR encoding (1006).
const REPORTS: &str = "\\033[?1000h\\033[?1002h\\033[?1006h";

fn the_program_gets_the_mouse(name: &str, full: bool) {
    let (root, mut a, (x, y)) = program(name, full, REPORTS);
    a.focus_on(Focus::Note);
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    assert!(
        full || query::focus(&a) == Focus::Claude,
        "TERM-47: the press gives the keys to the terminal in the chat pane"
    );
    mouse(
        &mut a,
        MouseEventKind::Drag(MouseButton::Left),
        x + 2,
        y + 1,
    );
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), x + 2, y + 1);
    mouse(&mut a, MouseEventKind::ScrollUp, x + 1, y);
    mouse(&mut a, MouseEventKind::ScrollDown, x + 1, y);
    let want = "^[[<0;1;1M^[[<32;3;2M^[[<0;3;2m^[[<64;2;1M^[[<65;2;1M";
    assert!(
        got(&mut a, want).contains(want),
        "the program gets the press, the drag, the release and the wheel:\n{}",
        got(&mut a, want)
    );
    draw(&mut a, W, H);
    assert!(
        query::pointer(&a).view(Default::default()).sel.is_none() && a.clip().is_none(),
        "zendo does not select text itself"
    );
    done(root, a);
}

fn the_wheel_sends_arrows(name: &str, full: bool) {
    let (root, mut a, (x, y)) = program(name, full, "\\033[?1049h");
    mouse(&mut a, MouseEventKind::ScrollUp, x, y);
    assert!(
        got(&mut a, "^[[A^[[A^[[A").contains("^[[A^[[A^[[A"),
        "the wheel up is arrow up, three lines:\n{}",
        got(&mut a, "^[[A")
    );
    // The next notch is not in a fast run of a trackpad: 60 ms later on the clock of the model.
    a.pass(Duration::from_millis(60));
    mouse(&mut a, MouseEventKind::ScrollDown, x, y);
    assert!(
        got(&mut a, "^[[B^[[B^[[B").contains("^[[B^[[B^[[B"),
        "the wheel down is arrow down, three lines:\n{}",
        got(&mut a, "^[[B")
    );
    done(root, a);
}

// TERM-43, TERM-47: a program that reports the mouse gets the mouse events, in the chat pane.
#[tokio::test(flavor = "multi_thread")]
async fn a_program_in_the_chat_pane_gets_the_mouse() {
    the_program_gets_the_mouse("term-mouse-pane", false);
}

// TERM-43: and on the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn a_program_on_the_full_screen_gets_the_mouse() {
    the_program_gets_the_mouse("term-mouse-full", true);
}

// TERM-44: the wheel over a program on the alternate screen sends arrow keys, in the chat pane.
#[tokio::test(flavor = "multi_thread")]
async fn the_wheel_scrolls_a_program_in_the_chat_pane() {
    the_wheel_sends_arrows("term-arrows-pane", false);
}

// TERM-44: and on the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn the_wheel_scrolls_a_program_on_the_full_screen() {
    the_wheel_sends_arrows("term-arrows-full", true);
}

// TERM-45: the wheel over a shell shows the lines that left the screen.
#[tokio::test(flavor = "multi_thread")]
async fn the_wheel_scrolls_a_terminal_in_the_chat_pane() {
    wheel_shows_earlier_lines("term-wheel-pane", false);
}

// TERM-45: on the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn the_wheel_scrolls_a_terminal_on_the_full_screen() {
    wheel_shows_earlier_lines("term-wheel-full", true);
}

// TERM-46: a drag over a shell selects text, and the release copies it.
#[tokio::test(flavor = "multi_thread")]
async fn a_drag_copies_from_a_terminal_in_the_chat_pane() {
    drag_copies("term-drag-pane", false);
}

// TERM-46: on the full screen.
#[tokio::test(flavor = "multi_thread")]
async fn a_drag_copies_from_a_terminal_on_the_full_screen() {
    drag_copies("term-drag-full", true);
}

// TERM-47, PANES-15: the press in a program of the chat pane gives the terminal the keys, but not
// while the theme picker is open beside the note: a second press, while the program still has the
// first one, leaves the focus in the note.
#[tokio::test(flavor = "multi_thread")]
async fn a_press_in_the_chat_pane_leaves_the_focus_while_the_picker_is_open() {
    let (root, mut a, (x, y)) = program("term-mouse-picker", false, REPORTS);
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(
        query::focus(&a),
        Focus::Claude,
        "the press gives the terminal the keys"
    );
    a.focus_on(Focus::Note);
    a.on_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
    assert!(query::look(&a).open(), "the picker is open");
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), x, y);
    assert_eq!(
        query::focus(&a),
        Focus::Note,
        "the open picker keeps the focus"
    );
    done(root, a);
}
