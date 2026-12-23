//! The question of the limit of the watches of the tree (docs/zendo/files/files-watch.md): it
//! shows when the limit stops the watch, and an answer types its command in the F5 terminal.
use crate::common;
use common::repo;
use common::waits::tick_until_told;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use zendo::core::agent::terms_io;
use zendo::core::app::query;
use zendo::core::app::{Msg, watch_limit as app_watch_limit};
use zendo::core::machine::watch_limit as core_watch_limit;
use zendo::core::machine::watch_limit::GRACE;
use zendo::core::{agent, app};
use zendo::runtime::Driver as App;
use zendo::text::terminal::shell;

/// An app with `/bin/sh` for the terminals, a home folder of its own, and the limit of the watches
/// told: 10,474 folders over a limit of 8,192.
fn asked(name: &str) -> (PathBuf, App) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let home = root.join(".home");
    fs::create_dir_all(&home).unwrap();
    let programs = app::Programs {
        shell: Some("/bin/sh".into()),
        home: Some(home),
        ..Default::default()
    };
    let mut a = App::new(app::Config {
        programs,
        ..common::config(&root)
    })
    .unwrap();
    a.send(Msg::WatchLimit(core_watch_limit::Msg::Heard {
        folders: 10_474,
        limit: Some(8_192),
    }));
    // The keys of the first second answer nothing (FILES-105): the second passes on the clock of
    // the driver.
    a.pass(GRACE + Duration::from_millis(100));
    (root, a)
}

fn screen(a: &mut App) -> String {
    let mut term = Terminal::new(TestBackend::new(160, 40)).unwrap();
    term.draw(|f| a.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
                + "\n"
        })
        .collect()
}

/// Tick until `done` holds, at most `WITHIN`; the failure names `what` and shows the F5 terminal.
fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| a.terminal_text(shell(0)));
}

// FILES-104, FILES-105: the question names the folders, the limit and the new limit, with its three
// answers.
#[test]
fn the_question_shows_its_numbers_and_answers() {
    let (root, mut a) = asked("watch-limit-shows");
    let text = screen(&mut a);
    assert!(
        text.contains("10,474 folders") && text.contains("8,192") && text.contains("32,768?"),
        "{text}"
    );
    for answer in [
        "[ until restart · y ]",
        "[ permanent · p ]",
        "[ not now · n ]",
    ] {
        assert!(text.contains(answer), "{answer}:\n{text}");
    }
    let _ = fs::remove_dir_all(&root);
}

// FILES-107: `permanent` types the command that writes the limit to /etc/sysctl.d into the F5
// terminal, and does not run it.
#[tokio::test(flavor = "multi_thread")]
async fn permanent_types_the_command_in_f5() {
    let (root, mut a) = asked("watch-limit-permanent");
    a.on_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE));
    assert!(
        app_watch_limit::limit_question(&a).is_none(),
        "the question closes"
    );
    assert_eq!(
        query::agent(&a).pane_slot(),
        Some(shell(0)),
        "the F5 terminal shows"
    );
    wait(&mut a, "the command in the F5 terminal", |a| {
        a.terminal_text(shell(0)).contains("90-zendo-inotify.conf")
    });
    let text = a.terminal_text(shell(0));
    assert!(
        text.contains(
            "echo fs.inotify.max_user_watches=32768 | sudo tee /etc/sysctl.d/90-zendo-inotify.conf"
        ),
        "{text}"
    );
    // A mark typed after the command comes on its line only while the command waits there: a
    // command that ran would have ended the line, or would read the mark as a password unseen.
    a.term_write(shell(0), b" #typed-after");
    wait(&mut a, "the mark after the command", |a| {
        a.terminal_text(shell(0)).contains("#typed-after")
    });
    let text = a.terminal_text(shell(0));
    let one_line = text
        .lines()
        .any(|l| l.contains("90-zendo-inotify.conf #typed-after"));
    assert!(
        one_line && !text.contains("[sudo]") && !query::agent(&a).terminal_busy(0),
        "typed, not run:\n{text}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-106: a click on `until restart` types `sysctl -w` into the F5 terminal.
#[tokio::test(flavor = "multi_thread")]
async fn a_click_on_until_restart_types_sysctl() {
    let (root, mut a) = asked("watch-limit-click");
    let text = screen(&mut a);
    let (row, line) = text
        .lines()
        .enumerate()
        .find(|(_, l)| l.contains("[ until restart"))
        .unwrap();
    let column = line[..line.find("[ until restart").unwrap()]
        .chars()
        .count() as u16
        + 2;
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        });
    }
    wait(&mut a, "sysctl -w in the F5 terminal", |a| {
        a.terminal_text(shell(0))
            .contains("sudo sysctl -w fs.inotify.max_user_watches=32768")
    });
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-108: not now closes the question, types nothing, and a second stop asks no more.
#[test]
fn not_now_closes_and_asks_no_more() {
    let (root, mut a) = asked("watch-limit-not-now");
    a.on_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(
        app_watch_limit::limit_question(&a).is_none() && query::agent(&a).pane_slot().is_none()
    );
    a.send(Msg::WatchLimit(core_watch_limit::Msg::Heard {
        folders: 10_474,
        limit: Some(8_192),
    }));
    assert!(
        !screen(&mut a).contains("Raise it to"),
        "no second question"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-105: a key right after the question opens answers nothing: it was typed for the text
// under it.
#[test]
fn a_key_typed_as_the_question_opens_answers_nothing() {
    let root = repo(
        "watch-limit-early",
        &[("docs/notes/2026-11-12-a.md", "# A\n")],
    );
    let mut a = App::new(common::config(&root)).unwrap();
    a.send(Msg::WatchLimit(core_watch_limit::Msg::Heard {
        folders: 10_474,
        limit: Some(8_192),
    }));
    a.on_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    assert!(
        app_watch_limit::limit_question(&a).is_some() && query::agent(&a).pane_slot().is_none()
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-106: with every terminal busy, the command shows in the status bar, to run by hand.
#[tokio::test(flavor = "multi_thread")]
async fn busy_terminals_show_the_command() {
    let (root, mut a) = asked("watch-limit-busy");
    for i in 0..5 {
        // A command that runs until its input ends: the stop at the end of the test.
        a.agent_msg(agent::Msg::Terms(terms_io::Msg::Put {
            command: "cat >/dev/null".into(),
            run: true,
        }));
        wait(&mut a, "the terminal runs its command", |a| {
            query::agent(a).terminal_busy(i)
        });
    }
    a.on_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    let flash = query::status(&a).view().said.unwrap_or_default();
    assert!(
        flash.contains("run: sudo sysctl -w fs.inotify.max_user_watches=32768"),
        "{flash}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
