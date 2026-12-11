//! The question of the limit of the watches of the tree (docs/zendo/files/files-watch.md): it
//! shows when the limit stops the watch, and an answer types its command in the F5 terminal.

mod common;
use common::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use zendo::core::app::Msg;
use zendo::runtime::Driver as App;
use zendo::session::shell;

/// An app with `/bin/sh` for the terminals, a home folder of its own, and the limit of the watches
/// told: 10,474 folders over a limit of 8,192.
fn asked(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let home = root.join(".home");
    std::fs::create_dir_all(&home).unwrap();
    let programs = zendo::core::app::Programs { shell: Some("/bin/sh".into()), home: Some(home), ..Default::default() };
    let mut a = App::new(zendo::core::app::Config { programs, ..common::config(&root) }).unwrap();
    a.send(Msg::TreeWatchLimit { folders: 10_474, limit: Some(8_192) });
    // The keys of the first second answer nothing (FILES-105).
    std::thread::sleep(zendo::core::watch_limit::GRACE + Duration::from_millis(100));
    (root, a)
}

fn screen(a: &mut App) -> String {
    let mut term = Terminal::new(TestBackend::new(160, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>() + "\n").collect()
}

/// Tick until `done` holds, at most `secs` seconds.
fn wait(a: &mut App, secs: u64, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done(a) {
        assert!(Instant::now() < end, "timeout:\n{}", a.terminal_text(shell(0)));
        a.tick();
        std::thread::sleep(Duration::from_millis(20));
    }
}

// FILES-104, FILES-105: the question names the folders, the limit and the new limit, with its three
// answers.
#[test]
fn the_question_shows_its_numbers_and_answers() {
    let (root, mut a) = asked("watch-limit-shows");
    let text = screen(&mut a);
    assert!(text.contains("10,474 folders") && text.contains("8,192") && text.contains("32,768?"), "{text}");
    for answer in ["[ until restart · y ]", "[ permanent · p ]", "[ not now · n ]"] {
        assert!(text.contains(answer), "{answer}:\n{text}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-107: `permanent` types the command that writes the limit to /etc/sysctl.d into the F5
// terminal, and does not run it.
#[tokio::test(flavor = "multi_thread")]
async fn permanent_types_the_command_in_f5() {
    let (root, mut a) = asked("watch-limit-permanent");
    a.on_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE));
    assert!(zendo::core::app::watch_limit::limit_question(&a).is_none(), "the question closes");
    assert_eq!(a.agent.cli().pane(), Some(shell(0)), "the F5 terminal shows");
    wait(&mut a, 10, |a| a.terminal_text(shell(0)).contains("90-zendo-inotify.conf"));
    let text = a.terminal_text(shell(0));
    assert!(text.contains("echo fs.inotify.max_user_watches=32768 | sudo tee /etc/sysctl.d/90-zendo-inotify.conf"), "{text}");
    std::thread::sleep(Duration::from_millis(300));
    a.tick();
    assert!(!a.terminal_text(shell(0)).contains("[sudo]") && !a.agent.cli().busy(0), "typed, not run:\n{}", a.terminal_text(shell(0)));
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-106: a click on `until restart` types `sysctl -w` into the F5 terminal.
#[tokio::test(flavor = "multi_thread")]
async fn a_click_on_until_restart_types_sysctl() {
    let (root, mut a) = asked("watch-limit-click");
    let text = screen(&mut a);
    let (row, line) = text.lines().enumerate().find(|(_, l)| l.contains("[ until restart")).unwrap();
    let column = line[..line.find("[ until restart").unwrap()].chars().count() as u16 + 2;
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column, row: row as u16, modifiers: KeyModifiers::NONE });
    }
    wait(&mut a, 10, |a| a.terminal_text(shell(0)).contains("sudo sysctl -w fs.inotify.max_user_watches=32768"));
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-108: not now closes the question, types nothing, and a second stop asks no more.
#[test]
fn not_now_closes_and_asks_no_more() {
    let (root, mut a) = asked("watch-limit-not-now");
    a.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(zendo::core::app::watch_limit::limit_question(&a).is_none() && a.agent.cli().pane().is_none());
    a.send(Msg::TreeWatchLimit { folders: 10_474, limit: Some(8_192) });
    assert!(!screen(&mut a).contains("Raise it to"), "no second question");
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-105: a key right after the question opens answers nothing: it was typed for the text
// under it.
#[test]
fn a_key_typed_as_the_question_opens_answers_nothing() {
    let root = repo("watch-limit-early", &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let mut a = App::new(common::config(&root)).unwrap();
    a.send(Msg::TreeWatchLimit { folders: 10_474, limit: Some(8_192) });
    a.on_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    assert!(zendo::core::app::watch_limit::limit_question(&a).is_some() && a.agent.cli().pane().is_none());
    let _ = std::fs::remove_dir_all(&root);
}

// FILES-106: with every terminal busy, the command shows in the status bar, to run by hand.
#[tokio::test(flavor = "multi_thread")]
async fn busy_terminals_show_the_command() {
    let (root, mut a) = asked("watch-limit-busy");
    for i in 0..5 {
        a.agent_msg(zendo::core::agent::Msg::Terms(zendo::core::terms_io::choice::Msg::Put { command: "sleep 30".into(), run: true }));
        wait(&mut a, 10, |a| a.agent.cli().busy(i));
    }
    a.on_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    let flash = a.status.flash().as_ref().map(|(text, _)| text.to_string()).unwrap_or_default();
    assert!(flash.contains("run: sudo sysctl -w fs.inotify.max_user_watches=32768"), "{flash}");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}
