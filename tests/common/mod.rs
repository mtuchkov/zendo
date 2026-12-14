//! A zendo app in a test: a repository in a temp folder, the mock agent, a test terminal, keys.
#![allow(dead_code)]

pub mod claude;
pub mod lsp;
pub mod rekey;
pub mod waits;

use waits::WITHIN;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zendo::core::app::Config;
use zendo::runtime::Driver as App;

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8).
pub fn make_repo(dir: &Path) {
    std::fs::create_dir_all(dir.join(".git/objects")).unwrap();
    std::fs::create_dir_all(dir.join(".git/refs")).unwrap();
    std::fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
}

/// A repository with the given files.
pub fn repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-ui-{name}-{}",
        zendo::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&d);
    make_repo(&d);
    for (path, text) in files {
        let p = d.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    d
}

/// The config of a test app in `root`, with the mock agent.
pub fn config(root: &Path) -> Config {
    Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: None,
        notes_off: None,
        user_config: root.join("zendo-config.toml"),
        programs: Default::default(),
    }
}

/// The state that an earlier run of zendo left in `root`, changed by `change`: the next start
/// reads it.
pub fn saved(root: &Path, change: impl FnOnce(&mut zendo::setup::state::State)) {
    let mut state = zendo::setup::state::State::load(root);
    change(&mut state);
    let dir = zendo::setup::state::dir(root);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("db.json"), state.text()).unwrap();
}

/// The app of `root` whose config names the keymap file with `keys`, as a start reads it.
pub fn app_with_keys(root: &Path, keys: &str) -> App {
    app_with_keys_of(config(root), keys)
}

/// The app of `cfg` whose config names the keymap file with `keys`, as a start reads it.
#[allow(dead_code)]
pub fn app_with_keys_of(cfg: zendo::core::app::Config, keys: &str) -> App {
    let (keymap, config_file) = (
        cfg.root.join("keymap.toml"),
        cfg.root.join("zendo-config.toml"),
    );
    std::fs::write(&keymap, keys).unwrap();
    std::fs::write(&config_file, format!("keymap = \"{}\"\n", keymap.display())).unwrap();
    App::new(cfg).unwrap()
}

/// `app` on a machine whose start measures the actions (`stats` of the user, RESP-1).
pub fn measured_app(root: &Path) -> App {
    App::on_machine(
        config(root),
        zendo::core::app::Machine {
            measured: true,
            ..zendo::runtime::machine()
        },
    )
    .unwrap()
}

pub fn app(root: &Path) -> App {
    App::new(config(root)).unwrap()
}

/// Draw one frame on a test terminal; the screen as text, one line for each row.
/// A look at the disk that tells the branch `branch` of the main checkout: the repository of a
/// test has no branch that git tells.
pub fn on_branch(app: &mut App, branch: &str) {
    let look = zendo::core::app::sub::subscriptions(app)
        .into_iter()
        .find_map(|sub| {
            if let zendo::core::app::Sub::Disk(look) = sub {
                Some(look)
            } else {
                None
            }
        })
        .expect("the look of the disk");
    let branches = vec![(app.cfg.root.clone(), Some(branch.to_string()))];
    app.send(zendo::core::app::Msg::Docs(
        zendo::core::docs::News::Library(zendo::core::library::News::Seen(Box::new(
            zendo::docs::disk::Seen {
                branches,
                ..zendo::runtime::disk_look::look(&look)
            },
        ))),
    ));
}

pub fn draw(app: &mut App, w: u16, h: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// The rows of one frame drawn at `at`, in place of the time of now.
pub fn draw_at(app: &mut App, w: u16, h: u16, at: zendo::core::app::At) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| app.draw_at(f, at)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// The status bar of a screen: the row under the rule, the last row (PANES-49).
pub fn status_bar(rows: &[String]) -> String {
    let rule = rows
        .iter()
        .rposition(|r| r.starts_with("────"))
        .expect("the rule over the status bar");
    rows[rule + 1].clone()
}

/// The user selects the chat tool `open document` of the chat on the screen with a click: a
/// question goes without the open document until then (TOOLS-3, TOOLS-4).
pub fn select_open_document(app: &mut App) {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    draw(app, 160, 40);
    let r = app
        .screen()
        .doc_line()
        .expect("the tool `open document` under the chat input");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        app.on_mouse(MouseEvent {
            kind,
            column: r.x,
            row: r.y,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert!(
        draw(app, 160, 40)
            .iter()
            .any(|r| r.contains("[x] open document")),
        "the tool is selected"
    );
}

pub fn key(app: &mut App, code: KeyCode) {
    app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
}

pub fn ctrl(app: &mut App, c: char) {
    app.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

/// Type text, one key for each char.
pub fn typ(app: &mut App, text: &str) {
    for c in text.chars() {
        key(app, KeyCode::Char(c));
    }
}

/// A question that the mock agent answers slowly goes at `asked` from the chat of the session that
/// shows, and the focus goes back: its turn runs, since the events of the agent reach the app only
/// when the test takes them (`until`, `tick`).
pub fn ask_slow_at(app: &mut App, asked: Instant) {
    ask_slow_when(app, Some(asked));
}

/// `ask_slow_at` at the time `asked`; with none, at the time of the clock of the driver when the
/// question goes (S81-84).
fn ask_slow_when(app: &mut App, asked: Option<Instant>) {
    let focus = app.focus;
    app.focus_on(zendo::core::app::Focus::Claude);
    typ(app, "a slow question");
    // The send key of the keymap of the test.
    let send = app
        .keys
        .keys_of(zendo::keys::Pane::Chat, "send")
        .first()
        .copied()
        .expect("a send key")
        .first;
    let modifiers = [
        (send.ctrl, KeyModifiers::CONTROL),
        (send.alt, KeyModifiers::ALT),
        (send.shift, KeyModifiers::SHIFT),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .fold(KeyModifiers::NONE, |all, (_, m)| all | m);
    let asked = asked.unwrap_or_else(|| app.now().instant);
    app.input(
        ratatui::crossterm::event::Event::Key(KeyEvent::new(send.code, modifiers)),
        asked,
    );
    let key = zendo::core::app::session_key(app.state.session);
    assert!(
        app.agent
            .threads()
            .get(&key)
            .is_some_and(|t| t.busy == Some(asked)),
        "the turn runs"
    );
    app.focus_on(focus);
}

/// `ask_slow` from the chat of agent session `n`, and back to the session that showed.
pub fn ask_slow_in(app: &mut App, n: usize) {
    let shown = app.state.session;
    app.switch_session(n);
    ask_slow(app);
    app.switch_session(shown);
}

/// `ask_slow_at` now, when the question goes.
pub fn ask_slow(app: &mut App) {
    ask_slow_when(app, None);
}

/// Feed agent events and ticks until `done` holds, at most `WITHIN`; the failure names `what`.
pub async fn until(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let end = Instant::now() + WITHIN;
    while !done(app) {
        assert!(Instant::now() < end, "not within {WITHIN:?}: {what}");
        app.tick();
        app.next_message(Duration::from_millis(50)).await;
    }
}

/// Feed the events until `done` holds, at most `WITHIN`; `done` may act on the app first, as a look
/// at the disk, a tick or a draw. The failure names `what`.
pub async fn until_mut(app: &mut App, what: &str, mut done: impl FnMut(&mut App) -> bool) {
    let end = Instant::now() + WITHIN;
    while !done(app) {
        assert!(Instant::now() < end, "not within {WITHIN:?}: {what}");
        app.next_message(Duration::from_millis(50)).await;
    }
}

/// The read view of the note pane draws the rows `model` of the whole view: its window, the screen
/// and a screen above and below it, has the rows of `model` there, and the view has their number.
pub fn read_view_is(app: &App, model: &[String], when: &str) {
    let area = zendo::core::ui::layout(app, zendo::core::editor::Pass::Front)
        .note_area()
        .expect("the note pane shows");
    let shown = zendo::core::ui::read_plan(app, zendo::core::editor::Pass::Front, area)
        .shown
        .expect("the read view shows the note");
    assert_eq!(
        shown.total,
        model.len(),
        "{when}: as many rows as the model"
    );
    assert_eq!(
        shown.text[..],
        model[shown.rows()],
        "{when}: the rows of the window are the rows of the model"
    );
}

/// A time ahead of the clock of the driver, for a test that marks its own times of the input and
/// of the draw: the steps between the marks take the time of the last message, so no message of
/// the test goes before an earlier one, however long the steps take under load (B4D-1).
pub fn ahead(a: &App) -> Instant {
    a.now().instant + Duration::from_secs(60)
}

/// The next input event of the user comes `pause` after the last message, on the clock of the
/// driver: a test of what a pause changes does not wait for the time of the machine.
pub fn after_a_pause(a: &mut App, pause: Duration) {
    let at = a.now().instant + pause;
    a.input_at(at);
}

/// A click on the file `place` of a step, at its `line` (INTER-9): the read of the file and its
/// answer, with the ticket of the click (S81-74).
#[allow(dead_code)]
pub fn open_step(a: &mut App, place: &str, line: Option<u32>) {
    a.alone(|app, cmds| {
        zendo::core::app::steps::open_step_file(app, cmds, place.into(), line, None)
    });
    a.settle();
}

/// The model runs by its timers, as the program does with no input, until the chat transcript ends
/// its scroll to the end (PANES-60, PANES-65). The timers come at least 20 ms apart, as in the
/// program.
pub fn follow_out(a: &mut App) {
    for _ in 0..2000 {
        let at = zendo::core::app::wake::timers(a)
            .into_iter()
            .find(|(name, _)| *name == "follow")
            .and_then(|(_, at)| at);
        let Some(at) = at else { return };
        let now = a.now.instant;
        a.send_at(
            zendo::core::app::Msg::Tick,
            zendo::runtime::clock::at(at.max(now + Duration::from_millis(20))),
        );
    }
    panic!("the scroll of the transcript to the end does not end");
}
