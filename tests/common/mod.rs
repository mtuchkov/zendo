//! A zendo app in a test: a repository in a temp folder, the mock agent, a test terminal, keys.
#![allow(dead_code)]

pub mod claude;
pub mod drags;
pub mod input;
pub mod lsp;
pub mod rekey;
pub mod waits;

use waits::WITHIN;
use zendo::core::docs;
use zendo::core::shared::disk::Seen;
use zendo::core::shared::library_io;
use zendo::core::shared::read_place;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use std::{env, fs};
use zendo::core::app::query;
use zendo::core::app::{Config, Focus, sub, wake};
use zendo::core::shared::state;
use zendo::core::shared::tree::View as TreeView;
use zendo::core::{agent as core_agent, app as core_app, ui};
use zendo::keys::Pane;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime;
use zendo::runtime::Driver as App;
use zendo::runtime::docs::disk_look;
use zendo::runtime::platform::clock;
use zendo::setup::state::load as load_state;
use zendo::text::session_ids as ids;
use zendo::text::zendo_dir;
use zendo_test_support::test_folder;

/// The mode of the editor in front, as the fact `writing` of the docs group tells it: write mode
/// in the float or in the note pane, else read mode (ACTIVE-2).
pub fn docs_mode(docs: &docs::Docs) -> core_app::Mode {
    if docs.writing() {
        core_app::Mode::Write
    } else {
        core_app::Mode::Read
    }
}

/// The key of the chat thread of agent session `n`, from 0, as the agent, the board and the saved
/// state name it: `(chat)`, then `(chat 2)` and on.
pub fn session_key(n: usize) -> String {
    if n == 0 {
        core_app::CHAT_KEY.into()
    } else {
        format!("(chat {})", n + 1)
    }
}

/// The key of the thread of the fork with the zendo session id `id` (FORK-1), as the agent names
/// it: `(fork 0-1)`.
pub fn fork_key(id: usize) -> String {
    format!("(fork {})", ids::show(id))
}

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8).
pub fn make_repo(dir: &Path) {
    fs::create_dir_all(dir.join(".git/objects")).unwrap();
    fs::create_dir_all(dir.join(".git/refs")).unwrap();
    fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
}

/// A repository with the given files.
pub fn repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-ui-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    make_repo(&d);
    for (path, text) in files {
        let p = d.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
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
pub fn saved(root: &Path, change: impl FnOnce(&mut state::State)) {
    let mut state = load_state(root);
    change(&mut state);
    let dir = zendo_dir::dir(root);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("db.json"), state.text()).unwrap();
}

/// The app of `root` whose config names the keymap file with `keys`, as a start reads it.
pub fn app_with_keys(root: &Path, keys: &str) -> App {
    app_with_keys_of(config(root), keys)
}

/// The app of `cfg` whose config names the keymap file with `keys`, as a start reads it.
#[allow(dead_code)]
pub fn app_with_keys_of(cfg: Config, keys: &str) -> App {
    let (keymap, config_file) = (
        cfg.root.join("keymap.toml"),
        cfg.root.join("zendo-config.toml"),
    );
    fs::write(&keymap, keys).unwrap();
    fs::write(&config_file, format!("keymap = \"{}\"\n", keymap.display())).unwrap();
    App::new(cfg).unwrap()
}

/// `app` on a machine whose start measures the actions (`stats` of the user, RESP-1).
pub fn measured_app(root: &Path) -> App {
    App::on_machine(
        config(root),
        core_app::Machine {
            measured: true,
            ..runtime::terminal::machine()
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
    let look = sub::subscriptions(app)
        .into_iter()
        .find_map(|sub| {
            if let core_app::Sub::Disk(look) = sub {
                Some(look)
            } else {
                None
            }
        })
        .expect("the look of the disk");
    let branches = vec![(query::cfg(app).root.clone(), Some(branch.to_string()))];
    app.send(core_app::Msg::docs(library_io::News::Seen(Box::new(
        Seen {
            branches,
            ..disk_look::look(&look)
        },
    ))));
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
pub fn draw_at(app: &mut App, w: u16, h: u16, at: core_app::At) -> Vec<String> {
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
    use zendo::keys::{MouseButton, MouseEvent, MouseEventKind};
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

/// The first key of the keymap of the test for `action` in `pane`, with its modifiers.
pub fn key_of(app: &App, pane: Pane, action: &str) -> KeyEvent {
    let key = query::key_seqs(app, pane, action)
        .first()
        .copied()
        .unwrap_or_else(|| panic!("a key for `{action}`"))
        .first;
    let modifiers = [
        (key.ctrl, KeyModifiers::CONTROL),
        (key.alt, KeyModifiers::ALT),
        (key.shift, KeyModifiers::SHIFT),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .fold(KeyModifiers::NONE, |all, (_, m)| all | m);
    KeyEvent::new(key.code, modifiers)
}

/// The file action `what` (`d` delete, `r` rename, `m` move) on the file `rel` of the tree, as the
/// user does it: the tree shows and has the focus, it selects `rel`, and the key of the action in
/// the keymap of the test goes (FILES-13). Where the view of the tree does not hold
/// `rel`, the tree shows the view that does: a worktree view for a file of `.worktrees`, else the
/// text view, after a scan for a file that is new. A test gives the file action no path of its own
/// (CORE-3).
pub fn file_act(app: &mut App, rel: impl Into<PathBuf>, what: char) {
    let rel = rel.into();
    let action = match what {
        'd' => "delete",
        'r' => "rename",
        _ => "move",
    };
    if !query::state(app).tree {
        app.toggle_tree();
        // The text views walk the files on a thread (FILES-79).
        app.settle();
    }
    if !selects(app, &rel) {
        let view = if rel.starts_with(".worktrees") {
            TreeView::Worktree
        } else {
            TreeView::Text
        };
        app.tree(docs::Msg::tree_show_view(view));
        app.tree(docs::Msg::tree_scan_again());
        app.settle();
        assert!(selects(app, &rel), "the tree selects {}", rel.display());
    }
    let key = key_of(app, Pane::Tree, action);
    app.on_key(key);
}

/// Whether the tree, with the focus, selects the file `rel` that it reveals.
fn selects(app: &mut App, rel: &Path) -> bool {
    app.focus_on(Focus::Tree);
    app.tree(docs::Msg::tree_reveal(rel.to_path_buf()));
    query::docs(app).tree_view().file.as_deref() == Some(rel)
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
    let focus = query::focus(app);
    app.focus_on(Focus::Claude);
    typ(app, "a slow question");
    // The send key of the keymap of the test.
    let send = key_of(app, Pane::Chat, "send");
    let asked = asked.unwrap_or_else(|| app.now().instant);
    app.input_at(asked);
    app.on_key(send);
    let key = session_key(query::state(app).session);
    assert!(
        query::agent(app)
            .threads()
            .get(&key)
            .is_some_and(|t| t.busy() == Some(asked)),
        "the turn runs"
    );
    app.focus_on(focus);
}

/// `ask_slow` from the chat of agent session `n`, and back to the session that showed.
pub fn ask_slow_in(app: &mut App, n: usize) {
    let shown = query::state(app).session;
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

/// The read view of the note pane draws the rows `model` of the whole view: the editor has as many
/// rows of the key of the note pane as `model`, and the screen, drawn again, shows the rows of
/// `model` from the scroll in the text column, below the head, and no row past the end of the
/// text.
pub fn read_view_is(app: &mut App, model: &[String], when: &str) {
    let area = ui::layout(app, read_place::Pass::Front)
        .note_area()
        .expect("the note pane shows");
    let key = ui::read_key_in(app, area);
    assert!(key.is_some(), "{when}: the read view shows the note");
    let rows = query::docs(app).read_rows(key);
    assert_eq!(
        rows.text.len(),
        model.len(),
        "{when}: as many rows as the model"
    );
    let col = ui::read_area(app, area).1;
    let scroll = query::docs(app).read_scroll();
    let size = query::screen(app);
    let drawn = drawn_rows(app, (size.width, size.height), col);
    for (k, row) in drawn.iter().enumerate() {
        let i = scroll + k;
        if i >= model.len() {
            assert!(
                row.is_empty(),
                "{when}: no row on the screen past the text, {i}: {row:?}"
            );
            continue;
        }
        if i < rows.head {
            continue;
        }
        assert_eq!(
            row.as_str(),
            model[i].trim_end(),
            "{when}: the row {i} on the screen is the row of the model"
        );
    }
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
    let place = place.into();
    a.agent_msg(core_agent::Msg::open_step_file(place, line));
}

/// The agent process starts, as the chat starts it when the user opens it: the open of the chat
/// starts it through `chat::ensure_agent`, with its checks, and the focus goes back to the pane
/// that had it (CLAUDE-1).
#[allow(dead_code)]
pub fn start_agent(a: &mut App) {
    let focus = query::focus(a);
    a.open_panel();
    a.focus_on(focus);
}

/// The model runs by its timers, as the program does with no input, until the chat transcript ends
/// its scroll to the end (PANES-60, PANES-65). The timers come at least 20 ms apart, as in the
/// program.
pub fn follow_out(a: &mut App) {
    for _ in 0..2000 {
        let at = wake::timers(a)
            .into_iter()
            .find(|(name, _)| *name == "follow")
            .and_then(|(_, at)| at);
        let Some(at) = at else { return };
        let now = query::now(a).instant;
        a.send_at(
            core_app::Msg::Tick,
            clock::at(at.max(now + Duration::from_millis(20))),
        );
    }
    panic!("the scroll of the transcript to the end does not end");
}

/// The rows of the read view of the open document as the screen has it now: the rows of the key
/// that the root makes for the note pane, or for the main area while the note pane does not show;
/// before the model has them, none. The tests read the rows whole.
pub fn shown(a: &core_app::App, pass: read_place::Pass) -> Rc<docs::Geometry> {
    query::docs(a).read_rows(core_app::fit::shown_key(a, pass))
}

/// The rows of the text in the rect `at` of the screen of `app` drawn at `w` by `h`, each with its
/// trailing spaces cut: a wide char takes its cells once.
pub fn drawn_rows(app: &mut App, (w, h): (u16, u16), at: Rect) -> Vec<String> {
    use unicode_width::UnicodeWidthStr;
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| app.draw(f)).unwrap();
    let buf = term.backend().buffer();
    let at = at.intersection(*buf.area());
    (at.y..at.bottom())
        .map(|y| {
            let mut row = String::new();
            let mut x = at.x;
            while x < at.right() {
                let symbol = buf[(x, y)].symbol();
                row.push_str(symbol);
                x += symbol.width().max(1) as u16;
            }
            row.trim_end().to_string()
        })
        .collect()
}

/// The text column of write mode and the margin on its right that the row of the cursor can take.
pub fn write_columns(app: &App) -> Rect {
    let area = ui::layout(app, read_place::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let col = ui::write_plan(app, read_place::Pass::Front, area).col;
    Rect {
        width: area.right().saturating_sub(col.x).min(col.width + 12),
        ..col
    }
}
