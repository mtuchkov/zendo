//! The screen scenarios with snapshots (EVID-27, EVID-28, EVID-30 of
//! docs/zendo/visual-evidence.md): one for each panel and one for each main edge case.
//! `ZENDO_UPDATE_SNAPSHOTS=1 cargo nextest run --test evidence snapshots::` writes their snapshots.

use crate::common;
use crate::common::fork_key;
use crate::evidence;

use common::waits::WITHIN;
use common::{config, key, repo, saved};
use evidence::snapshot::Frame;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use std::{env, fs, process};
use zendo::core::app::{Cmd, Focus, Msg, info, lsp};
use zendo::core::codenav::{LspCmd, News, Run};
use zendo::core::docs;
use zendo::core::shared::agent as zendo_agent;
use zendo::core::shared::lsp::client::{self, Answer, Event, Place, Progress, Symbol};
use zendo::core::shared::lsp::position::Encoding;
use zendo::core::shared::state;
use zendo::core::shared::tree::View as TreeView;
use zendo::core::{agent as core_agent, app, codenav};
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;
use zendo::text::editor::DateFormat;
use zendo::text::fnv;
use zendo::text::session_ids as ids;
use zendo_test_support::test_folder;

const NOTE: &str = "docs/notes/2026-11-20-a.md";
const TEXT: &str = "# A note\n\nThe first paragraph of the note, with a [link](b.md) and some **bold** text.\n\nПо-русски: съешь же ещё этих мягких французских булок, да выпей *чаю*.\n\n- one item\n- another item\n\n```rust\nfn main() {}\n```\n";

/// The local time of each file of a scenario: the header of a file shows it to the minute, in the
/// time zone of the machine, so the scenario fixes the time that it shows, not the instant.
fn pinned_time() -> SystemTime {
    let local =
        chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 30, 0).unwrap();
    SystemTime::from(local)
}

/// A repository of a scenario: its files have the time of `pinned_time`.
fn scene_repo(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = repo(&format!("snap-{name}"), files);
    for (path, _) in files {
        fs::File::options()
            .write(true)
            .open(root.join(path))
            .unwrap()
            .set_modified(pinned_time())
            .unwrap();
    }
    root
}

/// The app of `root` on a fixed machine: the help names no version, commit or folder of the build,
/// and dates take the format of the locale C, whatever the machine has (EVID-6).
fn scene_app(root: &Path) -> App {
    let machine = app::Machine {
        version: "zendo (test)".to_string(),
        dates: DateFormat::from_locale("C"),
        ..Default::default()
    };
    App::on_machine(config(root), machine).unwrap()
}

/// The app of a scenario on a terminal of `w` × `h` cells, with `files`.
fn scene(name: &str, files: &[(&str, &str)], w: u16, h: u16) -> (PathBuf, App) {
    let root = scene_repo(name, files);
    let mut a = scene_app(&root);
    a.send(Msg::Resize {
        width: w,
        height: h,
    });
    (root, a)
}

/// The frame of `app` on a test terminal of `w` × `h` cells.
fn frame(app: &mut App, w: u16, h: u16) -> Frame {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    Frame::of(&mut terminal)
}

/// Check the frame of `app` against the snapshot of `scenario`, and remove the repository.
fn snap(scenario: &str, root: PathBuf, app: &mut App, w: u16, h: u16) {
    let f = frame(app, w, h);
    let _ = fs::remove_dir_all(&root);
    evidence::check(scenario, &[f]);
}

/// The scenarios of EVID-30, by the name of their snapshot.
const SCENARIOS: [&str; 24] = [
    "note",
    "tree",
    "chat",
    "delta",
    "bars",
    "find",
    "help",
    "themes",
    "empty",
    "long-line",
    "small",
    "code-hover",
    "code-symbols",
    "server-tab-row",
    "doc-comment",
    "pandoc-table",
    "tab-colors",
    "code-occurrences",
    "fork-blink",
    "fork-question-blink",
    "delete-folder-question",
    "undo-question",
    "delete-not-kept-question",
    "delete-folder-question-narrow",
];

// EVID-27, EVID-28, EVID-30: the note.
#[test]
fn note() {
    let (root, mut a) = scene("note", &[(NOTE, TEXT)], 100, 30);
    a.open_file(root.join(NOTE));
    snap("note", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the file tree.
#[test]
fn tree() {
    let files = [
        (NOTE, TEXT),
        ("docs/b.md", "# B\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("README.md", "# R\n"),
    ];
    let (root, mut a) = scene("tree", &files, 100, 30);
    a.open_file(root.join(NOTE));
    a.toggle_tree();
    snap("tree", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30, FILES-127, FILES-133: the second question of the delete of a folder
// with files, which shows the count: at the question the keys show only `n`; 2 s later `y` shows
// too, from when it counts.
#[test]
fn delete_folder_question() {
    let files = [
        (NOTE, TEXT),
        ("docs/old/a.md", "# A\n"),
        ("docs/old/deep/b.md", "# B\n"),
    ];
    let (root, mut a) = scene("delete-folder-question", &files, 120, 30);
    a.toggle_tree();
    a.settle();
    a.tree(docs::Msg::tree_show_view(TreeView::Text));
    a.tree(docs::Msg::tree_scan_again());
    a.settle();
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal("docs/old".into()));
    key(&mut a, KeyCode::Delete);
    let at = a.now();
    let yes = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
    a.send_at(Msg::Key(yes), at);
    let shown = frame_at(&mut a, at);
    let ready = app::At {
        instant: at.instant + Duration::from_secs(2),
        local: at.local,
    };
    let counts = frame_at(&mut a, ready);
    let _ = fs::remove_dir_all(&root);
    evidence::check("delete-folder-question", &[shown, counts]);
}

// EVID-27, EVID-28, EVID-30, FILES-127, FILES-133: on a screen of 80 columns the second question
// of the delete of a folder with nested folders and a hidden file keeps its keys in sight: they
// come before the count when the line is too short for both.
#[test]
fn delete_folder_question_narrow() {
    let files = [
        (NOTE, TEXT),
        ("docs/zendo/a.md", "# A\n"),
        ("docs/zendo/c.md", "# C\n"),
        ("docs/zendo/.hidden.md", "# H\n"),
        ("docs/zendo/deep/er/b.md", "# B\n"),
    ];
    let (root, mut a) = scene("delete-folder-question-narrow", &files, 80, 30);
    a.toggle_tree();
    a.settle();
    a.tree(docs::Msg::tree_show_view(TreeView::Text));
    a.tree(docs::Msg::tree_scan_again());
    a.settle();
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal("docs/zendo".into()));
    key(&mut a, KeyCode::Delete);
    let at = a.now();
    let yes = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
    a.send_at(Msg::Key(yes), at);
    let narrow = |a: &mut App, at: app::At| {
        let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
        terminal.draw(|f| a.draw_at(f, at)).unwrap();
        Frame::of(&mut terminal)
    };
    let shown = narrow(&mut a, at);
    let ready = app::At {
        instant: at.instant + Duration::from_secs(2),
        local: at.local,
    };
    let counts = narrow(&mut a, ready);
    let _ = fs::remove_dir_all(&root);
    evidence::check("delete-folder-question-narrow", &[shown, counts]);
}

/// The scene `name` with the tree in focus in its text view, and the row of `rel` selected.
fn tree_scene(name: &str, files: &[(&str, &str)], rel: &str) -> (PathBuf, App) {
    let (root, mut a) = scene(name, files, 120, 30);
    a.toggle_tree();
    a.settle();
    a.tree(docs::Msg::tree_show_view(TreeView::Text));
    a.tree(docs::Msg::tree_scan_again());
    a.settle();
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_reveal(rel.into()));
    (root, a)
}

// EVID-27, EVID-28, EVID-30, FILES-135: after the delete of a file into the trash, `tree.undo`
// asks whether to restore it.
#[test]
fn undo_question() {
    let files = [(NOTE, TEXT), ("docs/old.md", "# Old\n")];
    let (root, mut a) = tree_scene("undo-question", &files, "docs/old.md");
    key(&mut a, KeyCode::Delete);
    key(&mut a, KeyCode::Char('y'));
    a.on_key(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    let at = a.now();
    let undo = frame_at(&mut a, at);
    let _ = fs::remove_dir_all(&root);
    evidence::check("undo-question", &[undo]);
}

// EVID-27, EVID-28, EVID-30, FILES-139, FILES-142: the question of the delete of a file that the
// trash cannot keep says why, before the answer.
#[test]
fn delete_not_kept_question() {
    let files = [(NOTE, TEXT), ("docs/big.md", "# Big\n")];
    let (root, mut a) = tree_scene("delete-not-kept-question", &files, "docs/big.md");
    let big = fs::OpenOptions::new()
        .write(true)
        .open(root.join("docs/big.md"));
    big.unwrap().set_len(300 << 20).unwrap();
    key(&mut a, KeyCode::Delete);
    let at = a.now();
    let asked = frame_at(&mut a, at);
    let _ = fs::remove_dir_all(&root);
    evidence::check("delete-not-kept-question", &[asked]);
}

// EVID-27, EVID-28, EVID-30: the chat.
#[tokio::test]
async fn chat() {
    let (root, mut a) = scene("chat", &[(NOTE, TEXT)], 120, 30);
    a.open_file(root.join(NOTE));
    a.open_panel();
    a.focus_on(Focus::Claude);
    agent_started(&mut a).await;
    let (thread, at) = (info::key(&a), a.now());
    let replay = |user: bool, text: &str| {
        Msg::agent(zendo_agent::Event::Replay {
            key: thread.clone(),
            user,
            text: text.to_string(),
        })
    };
    a.send_at(replay(true, "What does the note say?"), at);
    a.send_at(
        replay(
            false,
            "The note has **one paragraph**, a list of two items and a block of Rust code.",
        ),
        at,
    );
    a.send_at(Msg::Tick, at);
    snap("chat", root, &mut a, 120, 30);
}

/// The mock agent starts in its own process: the scenario waits for the end of its start, so that
/// the frame does not depend on how fast the machine is.
async fn agent_started(a: &mut App) {
    let end = Instant::now() + WITHIN;
    while frame(a, 120, 30)
        .rows()
        .iter()
        .any(|r| r.contains("starting zendo-mock-agent"))
    {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: the start of the mock agent, while the chat shows \"starting zendo-mock-agent\""
        );
        a.tick();
        a.next_message(Duration::from_millis(50)).await;
    }
}

// EVID-27, EVID-28, EVID-30, ATTN-13: the end of the answer of a fork that the user does not see:
// the button `F6` of its parent blinks while the chat shows agent session 2, and the tab of the
// fork blinks while the chat of the parent is on the screen. Each frame is 0.5 s after the end,
// half way to the accent, so that it does not depend on the clock and the blink differs from the
// accent of the active button and tab.
#[tokio::test]
async fn fork_blink() {
    let ended = |key| zendo_agent::Event::TurnEnd {
        key,
        stop: "end_turn".into(),
    };
    let frames = fork_scene("fork-blink", ended).await;
    evidence::check("fork-blink", &frames);
}

// EVID-27, EVID-28, EVID-30, ACT-11, ATTN-13, ASIDE-20: a question of a fork that the user does
// not see blinks as the end of its turn does: the button `F6` of its parent, then the tab of the
// fork, which shows `!`. The steps are those of `fork_blink`; the frames add `!` on `F6` and on
// the tab (ASIDE-20).
#[tokio::test]
async fn fork_question_blink() {
    let asked = |key| zendo_agent::Event::Question {
        key,
        request: 7,
        questions: vec![zendo_agent::Question {
            field: "pick".into(),
            text: "Which one?".into(),
            choices: vec![("a".into(), "A".into())],
            many: false,
            other: None,
        }],
    };
    let frames = fork_scene("fork-question-blink", asked).await;
    evidence::check("fork-question-blink", &frames);
}

/// The scenario `name`: fork `0-0` of agent session 1, unseen while the chat shows agent session
/// 2, gets the event that `event` makes for its thread; the frames 0.5 s later on agent session 2
/// and then on agent session 1 (ATTN-13).
async fn fork_scene(name: &str, event: impl FnOnce(String) -> zendo_agent::Event) -> [Frame; 2] {
    let (root, mut a) = scene(name, &[(NOTE, TEXT)], 120, 30);
    a.open_file(root.join(NOTE));
    a.open_panel();
    a.focus_on(Focus::Claude);
    agent_started(&mut a).await;
    let fork = ids::fork(0, 0);
    a.agent_msg(core_agent::Msg::side_open_fork(0, fork, false));
    a.switch_session(1);
    let at = a.now();
    a.send_at(Msg::agent(event(fork_key(fork))), at);
    let half = app::At {
        instant: at.instant + Duration::from_millis(500),
        local: at.local,
    };
    let hidden = frame_at(&mut a, half);
    a.switch_session(0);
    let shown = frame_at(&mut a, half);
    let _ = fs::remove_dir_all(&root);
    [hidden, shown]
}

/// The frame of `app` on a test terminal of 120 × 30 cells at the time `at`.
fn frame_at(app: &mut App, at: app::At) -> Frame {
    let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
    terminal.draw(|f| app.draw_at(f, at)).unwrap();
    Frame::of(&mut terminal)
}

// EVID-27, EVID-28, EVID-30: the delta.
#[test]
fn delta() {
    let before = "# A note\n\nThe first paragraph.\n\nA line that goes.\n";
    let now = "# A note\n\nThe first paragraph, longer now.\n\nA line that comes.\n";
    let root = scene_repo("delta", &[(NOTE, now)]);
    saved(&root, |s| {
        let at =
            chrono::TimeZone::with_ymd_and_hms(&chrono::Local, 2026, 11, 20, 10, 0, 0).unwrap();
        s.file(NOTE).seen = Some(state::Snapshot {
            hash: fnv::hash(before),
            text: before.to_string(),
            at,
        });
    });
    let mut a = scene_app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('d'));
    // The delta starts on the base of the worktree; `b` takes the last visit, which this scenario
    // keeps (WORK-6, WORK-14 of docs/zendo/work.md).
    key(&mut a, KeyCode::Char('b'));
    snap("delta", root, &mut a, 120, 30);
}

// EVID-27, EVID-28, EVID-30: the top bar and the status bar in write mode.
#[test]
fn bars() {
    let (root, mut a) = scene("bars", &[(NOTE, TEXT)], 100, 12);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    snap("bars", root, &mut a, 100, 12);
}

// EVID-27, EVID-28, EVID-30: the find panel.
#[test]
fn find() {
    let (root, mut a) = scene(
        "find",
        &[(NOTE, TEXT), ("docs/b.md", "# B\n\nthe other file\n")],
        100,
        30,
    );
    a.open_file(root.join(NOTE));
    a.open_find();
    snap("find", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the help.
#[test]
fn help() {
    let root = scene_repo("help", &[(NOTE, TEXT)]);
    // One snapshot for each scenario, so the keys of Linux on each system: the default keymaps
    // differ only in the previous session, alt-} on the Mac (TERM-49,
    // `the_mac_and_linux_keymaps_differ_only_in_the_previous_session`).
    fs::write(
        config(&root).user_config,
        "[keys.global]\nprev_session = \"alt-[\"\n",
    )
    .unwrap();
    let mut a = scene_app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(1));
    snap("help", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the theme picker.
#[test]
fn themes() {
    let (root, mut a) = scene("themes", &[(NOTE, TEXT)], 120, 30);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('t'));
    snap("themes", root, &mut a, 120, 30);
}

// EVID-27, EVID-28, EVID-30: the edge case of an empty repository.
#[test]
fn empty() {
    let (root, mut a) = scene("empty", &[], 100, 30);
    snap("empty", root, &mut a, 100, 30);
}

// EVID-27, EVID-28, EVID-30: the edge case of a line longer than its pane.
#[test]
fn long_line() {
    let long = format!(
        "# Long\n\n{}\n\n```\n{}\n```\n",
        "word ".repeat(80),
        "x".repeat(200)
    );
    let (root, mut a) = scene("long-line", &[(NOTE, &long)], 80, 24);
    a.open_file(root.join(NOTE));
    snap("long-line", root, &mut a, 80, 24);
}

// EVID-27, EVID-28, EVID-30: the edge case of a terminal of 40 × 12 cells.
#[test]
fn small() {
    let (root, mut a) = scene("small", &[(NOTE, TEXT)], 40, 12);
    a.open_file(root.join(NOTE));
    snap("small", root, &mut a, 40, 12);
}

/// The source of `src/main.rs` and of `src/store.rs` of the scenarios of code.
const MAIN: &str = "mod store;\nuse store::Store;\n\nfn main() {\n    let _ = Store::new();\n}\n";
const STORE: &str = "/// The store of the notes.\n///\n/// Each note is a **file**; see `docs/notes.md`:\n///\n/// - one note, one file;\n/// - the name starts with the date.\npub struct Store {\n    // a * b * c\n    /// The notes.\n    notes: Vec<String>,\n}\n\nimpl Store {\n    pub fn new() -> Store {\n        Store { notes: Vec::new() }\n    }\n}\n";

/// The scenario of code `name`: a crate with `files`, `[lsp.rust]` on for it, and the note pane on
/// `doc` in read mode on a frozen clock. The core starts the server of the crate; no program runs,
/// as the test has no runtime of tokio: the scenario gives the events of the server as messages.
fn code_scene(name: &str, files: &[(&str, &str)], doc: &str, w: u16, h: u16) -> (PathBuf, App) {
    let files: Vec<(&str, &str)> = [("Cargo.toml", "[package]\nname = \"a\"\n")]
        .into_iter()
        .chain(files.iter().copied())
        .collect();
    let root = scene_repo(name, &files);
    let cfg = config(&root);
    let lsp = format!(
        "[lsp.rust]\ncommand = [\"rust-analyzer\"]\non = [{}]\n",
        toml::Value::String(root.display().to_string())
    );
    fs::write(&cfg.user_config, lsp).unwrap();
    let machine = app::Machine {
        version: "zendo (test)".to_string(),
        dates: DateFormat::from_locale("C"),
        ..Default::default()
    };
    let mut a = App::on_machine(cfg, machine).unwrap();
    a.freeze();
    a.send(Msg::Resize {
        width: w,
        height: h,
    });
    a.open_file(root.join(doc));
    a.focus_on(Focus::Note);
    a.tick();
    (root, a)
}

/// The start of the server of the crate that the core runs now.
fn run_of(a: &App) -> Run {
    let wanted = lsp::subs(a).find_map(|sub| {
        if let app::Sub::Code(codenav::Sub::Server(w)) = sub {
            Some(w.run)
        } else {
            None
        }
    });
    wanted.expect("the core runs the server of the crate")
}

/// `msg` at the time of now, with its commands: the commands that it sends to a server, which go to
/// no program.
fn sends(a: &mut App, msg: Msg) -> Vec<client::Cmd> {
    let at = a.now();
    let cmds = a.commands_of(msg, at);
    let sent = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(_, s))) = c {
                Some(s.clone())
            } else {
                None
            }
        })
        .collect();
    a.perform_now(cmds);
    sent
}

/// The server of the crate answers `initialize`: the commands that it gets then.
fn ready(a: &mut App) -> Vec<client::Cmd> {
    let run = run_of(a);
    sends(
        a,
        Msg::code(News::Event(
            run,
            Event::Ready {
                encoding: Encoding::Utf16,
            },
        )),
    )
}

/// The server of the crate gives `answer` to the request `ticket`.
fn answer(a: &mut App, ticket: u64, answer: Answer) {
    let run = run_of(a);
    a.send(Msg::code(News::Event(
        run,
        Event::Answer { ticket, answer },
    )));
}

/// The ticket of the last request of `sent` that `of` takes.
fn ticket(sent: &[client::Cmd], of: impl Fn(&client::Cmd) -> Option<u64>) -> u64 {
    sent.iter()
        .rev()
        .find_map(of)
        .unwrap_or_else(|| panic!("no such request: {sent:?}"))
}

/// The cell of the char `at` of the first `text` on the frame.
fn cell_of(app: &mut App, w: u16, h: u16, text: &str, at: usize) -> (u16, u16) {
    let rows = frame(app, w, h).rows();
    let y = rows
        .iter()
        .position(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        (rows[y][..rows[y].find(text).unwrap()].chars().count() + at) as u16,
        y as u16,
    )
}

// EVID-27, EVID-28, EVID-30, NAV-11: the hover over a name in a code file: the pointer rests on
// `Store` for half a second, and the signature and the documentation show under the name.
#[test]
fn code_hover() {
    let (root, mut a) = code_scene(
        "code-hover",
        &[("src/main.rs", MAIN), ("src/store.rs", STORE)],
        "src/main.rs",
        100,
        20,
    );
    ready(&mut a);
    let (x, y) = cell_of(&mut a, 100, 20, "Store::new", 2);
    a.on_mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column: x,
        row: y,
        modifiers: KeyModifiers::NONE,
    });
    let sent = sends_after(&mut a, Duration::from_millis(500));
    let asked = ticket(&sent, |c| {
        if let client::Cmd::Ask {
            ticket,
            kind: client::Kind::Hover,
            ..
        } = c
        {
            Some(*ticket)
        } else {
            None
        }
    });
    answer(
        &mut a,
        asked,
        Answer::Hover(Some(
            "```rust\npub struct Store\n```\n\nThe store of the notes: each note is a **file**."
                .into(),
        )),
    );
    snap("code-hover", root, &mut a, 100, 20);
}

/// The commands that the timer message `after` from now sends to a server, which the scenario
/// takes from the core before the runtime does them.
fn sends_after(a: &mut App, after: Duration) -> Vec<client::Cmd> {
    let now = a.now();
    let cmds = a.commands_of(
        Msg::Tick,
        app::At {
            instant: now.instant + after,
            local: now.local,
        },
    );
    let sent = cmds
        .iter()
        .filter_map(|c| {
            if let Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(_, s))) = c {
                Some(s.clone())
            } else {
                None
            }
        })
        .collect();
    a.perform_now(cmds);
    sent
}

// EVID-27, EVID-28, EVID-30, NAV-28: the occurrences of a name in code: the read cursor rests on
// the first `x` for 300 ms, and the server gives two writes and a read: the second `x`, a write,
// has the selection color, and the third, a read, the dim selection color.
#[test]
fn code_occurrences() {
    let main = "fn main() {\n    let x = 1; x += 2; f(x);\n}\n";
    let (root, mut a) = code_scene(
        "code-occurrences",
        &[("src/main.rs", main)],
        "src/main.rs",
        100,
        10,
    );
    ready(&mut a);
    let (x, y) = cell_of(&mut a, 100, 10, "let x", 4);
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    }
    a.tick();
    let sent = sends_after(&mut a, Duration::from_millis(300));
    let asked = ticket(&sent, |c| {
        if let client::Cmd::Ask {
            ticket,
            kind: client::Kind::Highlights,
            ..
        } = c
        {
            Some(*ticket)
        } else {
            None
        }
    });
    let at = |from: usize, access| client::Occurrence {
        line: 1,
        from,
        to: from + 1,
        access,
    };
    answer(
        &mut a,
        asked,
        Answer::Occurrences(vec![
            at(8, client::Access::Write),
            at(15, client::Access::Write),
            at(25, client::Access::Read),
        ]),
    );
    snap("code-occurrences", root, &mut a, 100, 10);
}

/// The keys of `text`, typed one after the other: the commands that they send to a server.
fn typed(a: &mut App, text: &str) -> Vec<client::Cmd> {
    text.chars()
        .flat_map(|c| {
            sends(
                a,
                Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)),
            )
        })
        .collect()
}

/// A symbol of the project: a struct at the line `line`, from 0, of `file` in `root`.
fn symbol(root: &Path, name: &str, container: &str, file: &str, line: usize, text: &str) -> Symbol {
    Symbol {
        kind: 'S',
        name: name.into(),
        container: container.into(),
        place: Place {
            path: root.join(file),
            line,
            column: 11,
            text: text.into(),
        },
        item: None,
    }
}

// EVID-27, EVID-28, EVID-30, NAV-29, NAV-37: the Symbols tab of the find panel: `g s` and `sto`
// find `Store` of the project, and `[deps]` (`alt-d`) adds `String` of the dependencies.
#[test]
fn code_symbols() {
    let string = "pub struct String {\n    vec: Vec<u8>,\n}\n";
    let (root, mut a) = code_scene(
        "code-symbols",
        &[
            ("src/main.rs", MAIN),
            ("src/store.rs", STORE),
            ("vendor/std/string.rs", string),
        ],
        "src/main.rs",
        120,
        24,
    );
    ready(&mut a);
    let symbols = |c: &client::Cmd| {
        if let client::Cmd::Symbols { ticket, .. } = c {
            Some(*ticket)
        } else {
            None
        }
    };
    let sent = typed(&mut a, "gssto");
    let store = symbol(
        &root,
        "Store",
        "a::store",
        "src/store.rs",
        6,
        "pub struct Store {",
    );
    answer(
        &mut a,
        ticket(&sent, symbols),
        Answer::Symbols(vec![store.clone()]),
    );
    let sent = sends(
        &mut a,
        Msg::Key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::ALT)),
    );
    let string = symbol(
        &root,
        "String",
        "std::string",
        "vendor/std/string.rs",
        0,
        "pub struct String {",
    );
    answer(
        &mut a,
        ticket(&sent, symbols),
        Answer::Symbols(vec![store, string]),
    );
    snap("code-symbols", root, &mut a, 120, 24);
}

// EVID-27, EVID-28, EVID-30, NAV-4, LSP-16: the tab row with the server: its progress while it
// reads the code, and the time to its next start after it failed twice.
#[test]
fn server_tab_row() {
    let (root, mut a) = code_scene(
        "server-tab-row",
        &[("src/main.rs", MAIN)],
        "src/main.rs",
        100,
        8,
    );
    ready(&mut a);
    let run = run_of(&a);
    a.send(Msg::code(News::Event(
        run.clone(),
        Event::Progress(Progress {
            open: 1,
            title: Some("indexing".into()),
            percent: Some(42),
        }),
    )));
    let reading = frame(&mut a, 100, 8);
    a.send(Msg::code(News::Event(
        run,
        Event::Ended {
            reason: client::End::Failed("the server ended".into()),
        },
    )));
    let again = run_of(&a);
    a.send(Msg::code(News::Event(
        again,
        Event::Ended {
            reason: client::End::Failed("the server ended".into()),
        },
    )));
    let waits = frame(&mut a, 100, 8);
    let _ = fs::remove_dir_all(&root);
    evidence::check("server-tab-row", &[reading, waits]);
}

// EVID-27, EVID-28, EVID-30, FILES-119: a comment of documentation in a code file renders as
// markdown in read mode, once the server marks its lines; a plain comment stays as it is.
#[test]
fn doc_comment() {
    let (root, mut a) = code_scene(
        "doc-comment",
        &[("src/store.rs", STORE)],
        "src/store.rs",
        100,
        24,
    );
    let sent = ready(&mut a);
    let tokens = ticket(&sent, |c| {
        if let client::Cmd::Tokens { ticket, .. } = c {
            Some(*ticket)
        } else {
            None
        }
    });
    answer(&mut a, tokens, Answer::Comments(vec![0..6, 8..9]));
    snap("doc-comment", root, &mut a, 100, 24);
}

// EVID-27, EVID-28, EVID-30, NOTE-47: a grid table of pandoc, with a list in a cell and a cell that
// spans two columns.
#[test]
fn pandoc_table() {
    let grid = "# Keys\n\n+--------+--------+-------------------+\n| Key    | Pane   | What it does      |\n+========+========+===================+\n| `g d`  | code   | - the definition  |\n|        |        | - also `F12`      |\n+--------+--------+-------------------+\n| `g r`  | code   | the uses          |\n+--------+--------+-------------------+\n| in every pane   | the same keys     |\n+--------+--------+-------------------+\n";
    let (root, mut a) = scene("pandoc-table", &[(NOTE, grid)], 80, 24);
    a.open_file(root.join(NOTE));
    snap("pandoc-table", root, &mut a, 80, 24);
}

// EVID-27, EVID-28, EVID-30, TABS-6, TABS-21, TABS-22: the colors of the tabs: a file of the
// checkout, a file that git ignores (foreign), and a file of a clone in the checkout (danger),
// each active once.
#[test]
fn tab_colors() {
    let a_md = "# A\n\nsee target/gen.md and other/c.md\n";
    let files = [
        (".gitignore", "/target\n"),
        ("docs/a.md", a_md),
        ("target/gen.md", "# Generated\n"),
        ("other/.git/HEAD", "ref: refs/heads/main\n"),
        ("other/c.md", "# C\n"),
    ];
    let (root, mut a) = scene("tab-colors", &files, 100, 10);
    a.open_file(root.join("docs/a.md"));
    a.focus_on(Focus::Note);
    a.tick();
    for (text, at) in [("target/gen.md", 2), ("other/c.md", 2)] {
        let (x, y) = cell_of(&mut a, 100, 10, text, at);
        for kind in [
            MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),
        ] {
            a.on_mouse(MouseEvent {
                kind,
                column: x,
                row: y,
                modifiers: KeyModifiers::CONTROL,
            });
        }
        a.tick();
        a.on_key(KeyEvent::new(KeyCode::Char(','), KeyModifiers::ALT));
        a.tick();
    }
    // A link opens its tab after the active one: the tabs are `a.md`, `c.md` and `gen.md`.
    let ours = frame(&mut a, 100, 10);
    a.on_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::ALT));
    a.tick();
    let danger = frame(&mut a, 100, 10);
    a.on_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::ALT));
    a.tick();
    let foreign = frame(&mut a, 100, 10);
    let _ = fs::remove_dir_all(&root);
    evidence::check("tab-colors", &[ours, danger, foreign]);
}

// EVID-30: each panel and each main edge case of the milestone has a scenario and a snapshot.
#[test]
fn each_panel_has_a_scenario() {
    let source = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/evidence/snapshots.rs"),
    )
    .unwrap();
    for name in SCENARIOS {
        assert!(
            source.contains(&format!("snap(\"{name}\""))
                || source.contains(&format!("check(\"{name}\"")),
            "the scenario {name} has a test"
        );
        // A run that writes the snapshots runs this test beside the scenarios that write them.
        let writing = env::var("ZENDO_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1");
        assert!(
            writing || evidence::folder().join(format!("{name}.frames")).exists(),
            "the scenario {name} has a snapshot"
        );
    }
    let files = fs::read_dir(evidence::folder())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|x| x == "frames")
        })
        .count();
    if !env::var("ZENDO_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1") {
        assert_eq!(
            files,
            SCENARIOS.len(),
            "each snapshot has its scenario in SCENARIOS"
        );
    }
}

/// Run git in `dir`, with a user, and give its success.
fn git(dir: &Path, args: &[&str]) -> bool {
    let out = process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    out.status.success()
}

// EVID-40: two branches that change different lines of one snapshot do not merge: git stops at a
// conflict in the snapshot, by the attributes of the snapshot folder.
#[test]
fn two_branches_do_not_merge_a_snapshot() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-snap-merge-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    let snaps = dir.join("tests/snapshots");
    fs::create_dir_all(&snaps).unwrap();
    fs::copy(
        evidence::folder().join(".gitattributes"),
        snaps.join(".gitattributes"),
    )
    .unwrap();
    let file = snaps.join("menu.frames");
    // The rows that change lie far apart, so that git merges them by lines without the attributes.
    let lines = |a: &str, b: &str| {
        format!(
            "zendo snapshot 1\nframe 3 6 cursor -\n|{a}|\n|ccc|\n|ddd|\n|eee|\n|fff|\n|{b}|\nend\n"
        )
    };
    fs::write(&file, lines("aaa", "bbb")).unwrap();
    assert!(
        git(&dir, &["init", "-q"])
            && git(&dir, &["add", "."])
            && git(&dir, &["commit", "-qm", "base"])
    );
    assert!(git(&dir, &["checkout", "-qb", "one"]));
    fs::write(&file, lines("AAA", "bbb")).unwrap();
    assert!(git(&dir, &["commit", "-qam", "one"]) && git(&dir, &["checkout", "-q", "main"]));
    fs::write(&file, lines("aaa", "BBB")).unwrap();
    assert!(git(&dir, &["commit", "-qam", "two"]));
    assert!(!git(&dir, &["merge", "-q", "one"]), "the merge stops");
    let out = process::Command::new("git")
        .args(["diff", "--name-only", "--diff-filter=U"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "tests/snapshots/menu.frames"
    );
    let _ = fs::remove_dir_all(&dir);
}

// EVID-6: a scenario on a root folder in a temp folder of the test writes a snapshot with no path
// of the temp folder, the home folder or the checkout, and no user name.
#[test]
fn a_snapshot_holds_no_machine_path() {
    let (root, mut a) = scene("machine", &[(NOTE, TEXT)], 100, 30);
    a.open_file(root.join(NOTE));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(1));
    let text = evidence::snapshot::text(&[frame(&mut a, 100, 30)]);
    let _ = fs::remove_dir_all(&root);
    evidence::machine_free(&text).unwrap();
    assert!(
        !text.contains(&root.to_string_lossy().into_owned()),
        "{text}"
    );
    let home = env::var("HOME").unwrap();
    let marked = format!("{text}|{home}/x|");
    assert!(
        evidence::machine_free(&marked).is_err(),
        "the check finds a path of the home folder"
    );
}
