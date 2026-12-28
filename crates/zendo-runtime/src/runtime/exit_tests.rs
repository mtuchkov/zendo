//! The exit with a fake disk: the writes of documents that it holds, lets go, never ends or fails.
use crate::core::app::leaving_group;
use crate::core::app::leaving_group::NO_ANSWER;
use crate::core::app::testing;
use crate::core::app::{App, Cmd, Config, Msg, overlays, query, step};
use crate::core::docs::{EditorPlain, FindPlain, LibraryPlain, PlainMsg};
use crate::core::screen::rekey::{KeysNow, Msg as RekeyMsg};
use crate::core::screen::status;
use crate::core::shared::backup;
use crate::core::shared::backup_io;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::writes_io;
use crate::core::ui;
use crate::core::{app, docs};
use crate::keys::KeyConfig;
use crate::runtime::Engine;
use crate::runtime::perform;
use crate::runtime::perform::Context;
use crate::runtime::platform::clock;
use crate::runtime::platform::executor::Perform;
use crate::runtime::platform::exit::{Exit, end, exit, last_words, leaving, way_out};
use crate::runtime::platform::program::{Program, Told};
use crate::runtime::test_app;
use crate::runtime::{Executor, Router};
use crate::{keys, runtime};
use ratatui::backend::TestBackend;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;
use std::time::Instant;
use std::{env, fs, thread};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::{WITHIN, never_answers, wait_until};
use zendo_test_support::testing::{over, within_three_runs, within_three_runs_now};

/// A step of a test: a message, the move that the title of a closed float asks for (FLOAT-20),
/// which no message asks for (`app::testing::move_as_title`), or the write of a text to a document
/// as a save asks for it (WRITE-13), which only the core decides (`app::testing::write`).
enum Step {
    Msg(Msg),
    Move(PathBuf, PathBuf),
    Write(PathBuf, String),
}

impl From<Msg> for Step {
    fn from(msg: Msg) -> Self {
        Step::Msg(msg)
    }
}

/// The commands of `steps`, each a step of a test at the time of now, one after the other: the
/// tests drive the core with messages (CORE-3). The steps go to the model before it goes into the
/// engine for the exit: only `update` changes the model in the engine (MODEL-3).
fn sent<S: Into<Step>>(app: &mut App, steps: impl IntoIterator<Item = S>) -> Vec<Cmd> {
    steps
        .into_iter()
        .flat_map(|s| match s.into() {
            Step::Msg(msg) => step::update(app, msg, clock::now()),
            Step::Move(old, target) => testing::move_as_title(app, &old, &target, clock::now()),
            Step::Write(path, body) => testing::write(app, path, &body, false, clock::now()),
        })
        .collect()
}

/// A model that takes a message of a test now: the model before the exit, with the step of the
/// core, or the engine of the exit, with its `update`, as the loop gives it a message.
trait Takes {
    fn take(&mut self, msg: Msg) -> Vec<Cmd>;
}

impl Takes for App {
    fn take(&mut self, msg: Msg) -> Vec<Cmd> {
        step::update(self, msg, clock::now())
    }
}

impl Takes for Engine {
    fn take(&mut self, msg: Msg) -> Vec<Cmd> {
        self.update(msg, clock::now())
    }
}

/// The commands of `msgs`, each a message to `app` now, one after the other.
fn told(app: &mut impl Takes, msgs: impl IntoIterator<Item = Msg>) -> Vec<Cmd> {
    msgs.into_iter().flat_map(|msg| app.take(msg)).collect()
}

/// `msg` to `app` now; its commands go to `executor`.
fn run(app: &mut impl Takes, executor: &Executor, msg: Msg) {
    app.take(msg).into_iter().for_each(|c| executor.run(c));
}

/// The write of `body` to the document `path`, as a save asks for it (WRITE-13).
fn write_msg(path: impl Into<PathBuf>, body: &str) -> Step {
    Step::Write(path.into(), body.into())
}

/// The move of `old` to `target`, as the title of a closed float asks for it (FLOAT-20).
fn move_msg(old: &Path, target: &Path) -> Step {
    Step::Move(old.to_path_buf(), target.to_path_buf())
}

/// The quit, as the quit key asks for it.
fn quit_msg() -> Msg {
    Msg::leaving(leaving_group::Msg::quit())
}

/// The documents are read again.
fn reload_msg() -> Msg {
    Msg::docs(PlainMsg::Library(LibraryPlain::Reload))
}

/// The float opens for a new note, as `alt-n` opens it (FLOAT-1).
fn float_msg() -> Msg {
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    Msg::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT))
}

/// Write mode starts on a new note (FILES-19).
fn write_new_msg() -> Msg {
    Msg::docs(PlainMsg::Editor(EditorPlain::WriteNew))
}

/// The library loads the documents, and the load answers with `notes`; the commands are dropped.
fn load_notes(app: &mut App, notes: Vec<Note>) {
    let cmds = sent(app, [reload_msg()]);
    let ticket = cmds
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { ticket, .. })) = cmd {
                Some(*ticket)
            } else {
                None
            }
        })
        .expect("a load");
    drop(sent(
        app,
        [Msg::docs(library_io::News::Loaded {
            ticket,
            notes,
            gone: Vec::new(),
            busy: Vec::new(),
        })],
    ));
}

/// The message that gives the model the keymap of the key config `text`, as the end of a write of
/// the keys gives it (REKEY-2, MODEL-3).
fn keymap_msg(text: &str) -> Msg {
    let cfg: KeyConfig = toml::from_str(text).expect("toml");
    let now = KeysNow {
        path: PathBuf::from("keys.toml"),
        keys: keys::Keymap::new(None, &cfg).0,
        problems: Vec::new(),
        file: None,
    };
    Msg::Rekey(RekeyMsg::Written {
        word: "keys".into(),
        result: Ok(Box::new(now)),
    })
}

/// The gates that the tests opened and the gates whose writes started: a held write
/// `held:<gate>` goes once its gate is open. Each test has a gate of its own, so no test opens the
/// gate of another (B4D-6).
#[derive(Default)]
struct Gates {
    open: Vec<String>,
    started: Vec<String>,
}

static GATES: Mutex<Gates> = Mutex::new(Gates {
    open: Vec::new(),
    started: Vec::new(),
});
static GATES_CHANGED: Condvar = Condvar::new();

fn gates() -> MutexGuard<'static, Gates> {
    GATES.lock().unwrap()
}

/// Let the held writes of `gate` go.
fn open_gate(gate: &str) {
    gates().open.push(gate.to_string());
    GATES_CHANGED.notify_all();
}

/// A held write of `gate` starts, and waits until its gate is open, at most twice `WITHIN`.
fn held_at(gate: &str) {
    gates().started.push(gate.to_string());
    GATES_CHANGED.notify_all();
    drop(
        GATES_CHANGED.wait_timeout_while(gates(), WITHIN * 2, |gates| {
            !gates.open.iter().any(|open| open == gate)
        }),
    );
}

/// Waits until a held write of `gate` started, at most `WITHIN`.
fn gate_started(gate: &str) {
    let (held, waited) = GATES_CHANGED
        .wait_timeout_while(gates(), WITHIN, |gates| {
            !gates.started.iter().any(|started| started == gate)
        })
        .unwrap();
    drop(held);
    assert!(
        !waited.timed_out(),
        "not within {WITHIN:?}: the held write of {gate} starts"
    );
}

/// The paths of the writes of documents that the fake disk got; each test counts the writes of a
/// name of its own (S76-13).
static WRITES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The paths of the writes that a backup that waits stopped: a look of the backups finds the two
/// files there, and no backup at another path. Each test stops the writes of a name of its own
/// (S76-13).
static STOPPED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The answer of the fake disk to a look of the backups at `path` (WRITE-23, WRITE-26).
fn looked(path: PathBuf) -> Vec<Msg> {
    use crate::core::shared::backup::{Found, Version, Versions};
    let stopped = STOPPED.lock().unwrap().contains(&path);
    let versions = Versions {
        file: Version::Text("outside\n".into()),
        backup: Version::Text("earlier\n".into()),
    };
    let found = if stopped {
        Found::Both(versions)
    } else {
        Found::None
    };
    vec![Msg::docs(backup_io::News::Found { path, found })]
}

/// The writes of documents whose path has `name` that the fake disk got.
fn writes_of(name: &str) -> usize {
    WRITES
        .lock()
        .unwrap()
        .iter()
        .filter(|path| path.to_string_lossy().contains(name))
        .count()
}

/// A write of a document: "held:<gate>" waits for its gate, "never" does not end in the time of a
/// test, "fails" fails; a move to a name with "never" does not end either; the other commands
/// give nothing, but a look of the backups (`looked`).
fn disk(command: Cmd, _: &Context) -> Vec<Msg> {
    if let Cmd::File(app::FileOp::Move { target, .. }) = &command {
        if target.to_string_lossy().contains("never") {
            never_answers();
        }
        // A move to a name with "done" ends and answers.
        if target.to_string_lossy().contains("done") {
            let Cmd::File(op) = command else {
                unreachable!()
            };
            return vec![Msg::FileDone {
                op,
                result: Ok(None),
            }];
        }
        return Vec::new();
    }
    if let Cmd::Docs(docs::Cmd::Conflicts(backup_io::Cmd::Look { path })) = command {
        return looked(path);
    }
    let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) = command else {
        return Vec::new();
    };
    WRITES.lock().unwrap().push(path.clone());
    match body.as_str() {
        "never\n" => never_answers(),
        // A new note whose name a file holds goes to the next free name, as `write_note` does.
        placed if placed.contains("placed") => {
            let at = path.with_file_name(format!(
                "{}-2.md",
                path.file_stem().unwrap_or_default().to_string_lossy()
            ));
            return vec![
                Msg::docs(writes_io::News::Placed {
                    asked: path,
                    at: at.clone(),
                }),
                Msg::docs(writes_io::News::Written {
                    path: at,
                    result: Ok(body),
                }),
            ];
        }
        // A backup that waits for the choice of the user stops the write (WRITE-26).
        stopped if stopped.contains("backup") => {
            STOPPED.lock().unwrap().push(path.clone());
            return vec![Msg::docs(writes_io::News::Waits { path })];
        }
        held if held.starts_with("held:") => held_at(held.trim_start_matches("held:").trim_end()),
        _ => {}
    }
    let result = if body.contains("fails") {
        Err("a.md: no room".to_string())
    } else {
        Ok(body)
    };
    vec![Msg::docs(writes_io::News::Written { path, result })]
}

/// The app with a write of `body` that the executor runs, and the quit asked.
fn quitting(body: &str) -> (Engine, Executor, UnboundedReceiver<Msg>) {
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    let path = PathBuf::from("/exit/a.md");
    let cmds = sent(&mut app, [write_msg(path, body)]);
    cmds.into_iter().for_each(|c| executor.run(c));
    quit(&mut app, &executor);
    (Engine::new(app), executor, answers)
}

/// The screen of `app` as text.
fn screen(app: &App) -> String {
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 20)).unwrap();
    let context = Context::default();
    let decor = context.decor.lock().unwrap();
    term.draw(|f| drop(ui::draw_screen(f, app, clock::now(), &decor)))
        .unwrap();
    let buffer = term.backend().buffer().clone();
    (0..20)
        .map(|y| {
            (0..100)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// What the wait of a test for the writes of the exit did.
#[derive(Debug, PartialEq, Eq)]
enum Left {
    /// No write waits, or the user forced the close: the exit goes on.
    Ends,
    /// A write failed during the wait: zendo stays open with the window of the quit, or the quit
    /// ended.
    Stays,
}

/// The wait for the writes of the exit, as the loop waits while the quit waits (WRITE-7): `step`
/// gives each answer to the model, and `draw` draws a frame at the start and after each answer. A
/// write that fails opens the window of the quit, and the wait stops there (WRITE-43). At `limit`
/// the user gives up: the force close of the window ends the wait (`give_up`, WRITE-44).
async fn leave(
    app: &mut Engine,
    answers: &mut UnboundedReceiver<Msg>,
    limit: Duration,
    mut step: impl FnMut(&mut Engine, Msg),
    mut draw: impl FnMut(&mut Engine),
) -> Left {
    let end = time::Instant::now() + limit;
    draw(app);
    while app.exit_waits() {
        match time::timeout_at(end, answers.recv()).await {
            Ok(Some(msg)) => step(app, msg),
            _ => {
                give_up(app);
                break;
            }
        }
        if !query::quit(app) || query::quit_window(app).is_some_and(|w| w.failed > 0) {
            draw(app);
            return Left::Stays;
        }
        draw(app);
    }
    Left::Ends
}

/// The force close of the window of the quit, which shows once the writes gave no answer for
/// `NO_ANSWER` or one failed: the wait ends without them (WRITE-42, WRITE-44).
fn give_up(app: &mut Engine) {
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let force = Msg::Key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
    drop(app.update(force, clock::at(Instant::now() + NO_ANSWER)));
}

/// Leave with the limit `limit`, drawing each frame; the result, the frames and the time.
async fn leave_now(
    app: &mut Engine,
    executor: &Executor,
    answers: &mut UnboundedReceiver<Msg>,
    limit: Duration,
) -> (Left, Vec<String>, Duration) {
    leave_drawn(app, executor, answers, limit, |_| {}).await
}

/// `leave_now`; `drawn` hears the number of each frame after it is drawn.
async fn leave_drawn(
    app: &mut Engine,
    executor: &Executor,
    answers: &mut UnboundedReceiver<Msg>,
    limit: Duration,
    mut drawn: impl FnMut(usize),
) -> (Left, Vec<String>, Duration) {
    let (start, mut frames) = (Instant::now(), Vec::new());
    let step = |app: &mut Engine, msg: Msg| run(app, executor, msg);
    let draw = |app: &mut Engine| {
        drop(app.take(Msg::Resize {
            width: 100,
            height: 20,
        }));
        frames.push(screen(app));
        drawn(frames.len());
    };
    let left = leave(app, answers, limit, step, draw).await;
    (left, frames, start.elapsed())
}

/// The screen of `app` on a terminal of 100 × 20 cells, as the loop draws it.
fn shown(app: &mut Engine) -> String {
    drop(app.take(Msg::Resize {
        width: 100,
        height: 20,
    }));
    screen(app)
}

/// A message of the exit to `app`, in a step whose commands go to `executor`, as the loop gives it.
fn told_to(app: &mut Engine, executor: &Executor, told: Told) {
    let msg = app.message(told);
    run(app, executor, msg);
}

/// The exit as the loop calls it after a step, with the steps of the quit of the program; `last`
/// gets the screen of each draw.
fn leaving_now(app: &mut Engine, executor: &mut Executor, last: &mut String) -> Option<Exit> {
    let draw = |app: &mut Engine, _: &Executor| *last = shown(app);
    leaving(
        app,
        executor,
        (told_to, |_: &mut Engine, _: &Executor| {}),
        draw,
    )
}

/// The exit as the loop calls it, until it waits no more: after a call that waits, the loop wakes
/// at the end of a change in order or at an answer, which goes to the model. `tell` gives the
/// messages of the exit to the model; `last` gets the screen of each draw.
async fn exit_until(
    app: &mut Engine,
    executor: &mut Executor,
    answers: &mut UnboundedReceiver<Msg>,
    mut tell: impl FnMut(&mut Engine, &Executor, Told),
    last: &mut String,
) -> Exit {
    let ended = executor.change_ended();
    loop {
        let draw = |app: &mut Engine, _: &Executor| *last = shown(app);
        let finish = |_: &mut Engine, _: &Executor| {};
        match exit(app, executor, (&mut tell, finish), draw) {
            Exit::Waits => {}
            done => return done,
        }
        tokio::select! {
            () = ended.notified() => {}
            Some(msg) = answers.recv() => run(app, executor, msg),
            () = time::sleep(WITHIN) => panic!("not within {WITHIN:?}: the end of the wait of the quit"),
        }
    }
}

/// A message to `app` at `secs` seconds after the time of its last message.
fn later(app: &mut Engine, executor: &Executor, msg: Msg, secs: u64) {
    let at = clock::at(query::now(app).instant + Duration::from_secs(secs));
    app.update(msg, at)
        .into_iter()
        .for_each(|c| executor.run(c));
}

#[tokio::test]
async fn the_exit_waits_for_the_writes() {
    // WRITE-7, WRITE-41, WRITE-42, WRITE-44, WRITE-54, FAIL-6, FAIL-7: the exit waits for the write with no
    // time limit, while the loop goes on and the screen names the file; it ends after the write. A
    // write that never answers holds the exit past the old limit; after 10 s with no answer the
    // window of the quit names it, and its force close ends zendo and names the file with its
    // backup.
    let (mut app, mut executor, mut answers) = quitting("held:exit-waits\n");
    let mut last = String::new();
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits)
    );
    let screen = shown(&mut app);
    assert!(
        screen.contains("saving a.md… zendo closes when it is done"),
        "{screen}"
    );
    open_gate("exit-waits");
    let answer = time::timeout(WITHIN, answers.recv())
        .await
        .expect("not within WITHIN: the answer of the held write")
        .expect("the answers of the executor");
    run(&mut app, &executor, answer);
    assert_eq!(
        exit_until(&mut app, &mut executor, &mut answers, told_to, &mut last).await,
        Exit::Ends(None)
    );

    let (mut app, mut executor, _answers) = quitting("never\n");
    later(&mut app, &executor, Msg::Tick, 3);
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits),
        "past the old limit of 2 s"
    );
    // The last answer was the start of the changes in order of the steps of the quit, at 3 s.
    later(&mut app, &executor, Msg::Tick, 14);
    let screen = shown(&mut app);
    assert!(
        screen.contains("Cannot save 1 file") && screen.contains("a.md   no answer for 1"),
        "{screen}"
    );
    give_up(&mut app);
    let Some(Exit::Ends(Some(why))) = leaving_now(&mut app, &mut executor, &mut last) else {
        panic!("the force close ends zendo")
    };
    assert!(
        why.contains("a.md") && why.contains("backup name~~"),
        "{why}"
    );
    assert!(last.contains("zendo ended before"), "{last}");
}

#[test]
fn a_drop_with_no_exit_waits_only_to_the_limit() {
    // WRITE-53 (S76-2): a way out of the loop with no exit, as an error of the draw, waits for a
    // write that never ends only to the time limit.
    // The limit is a time: a run over it runs again, with a document of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let name = format!("drop-never-{run}.md");
        let (results, _answers) = unbounded_channel();
        let executor = Executor::start_with(disk, Context::default(), results);
        let cmds = sent(
            &mut test_app::app(),
            [write_msg(PathBuf::from(format!("/exit/{name}")), "never\n")],
        );
        cmds.into_iter().for_each(|c| executor.run(c));
        wait_until("the write that never ends starts", || writes_of(&name) == 1);
        let start = Instant::now();
        drop(executor);
        over(
            "the drop",
            start.elapsed(),
            runtime::platform::EXIT_LIMIT + Duration::from_secs(1),
        )
    });
}

#[tokio::test]
async fn a_write_that_fails_at_the_exit_keeps_zendo_open() {
    // WRITE-43, WRITE-45, WRITE-3, FAIL-1: the write fails during the exit: zendo stays open with
    // the window of the quit, which names the file and its error, and keeps the text not saved;
    // try again writes the text again, and its failure shows the window again.
    let (mut app, executor, mut answers) = quitting("fails\n");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, WITHIN).await;
    assert_eq!(left, Left::Stays);
    let rows = query::quit_window(&app).map(|w| w.rows).unwrap_or_default();
    assert_eq!(rows, [("a.md".to_string(), "no room".to_string())]);
    assert!(query::quit(&app), "zendo stays open");
    // The runtime ends the requests of the path: its text is failed (S76-21).
    while query::docs(&app).writes_failed().is_empty() {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("not within {WITHIN:?}: the end of the requests of a.md")
        };
        run(&mut app, &executor, msg);
    }
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let again = Msg::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE));
    run(&mut app, &executor, again);
    assert!(query::quit_window(&app).is_none(), "the write goes again");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, WITHIN).await;
    assert_eq!(left, Left::Stays, "its failure shows the window again");
}

// WRITE-46, WRITE-49: a write that fails at the exit opens the window before the notice of the
// quit, so back returns to a zendo whose services still run: an ask of the board after it gets its
// answer.
#[tokio::test]
async fn back_in_the_window_of_the_quit_keeps_the_services() {
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    use zendo_core::core::shared::board::{BoardAsk, Cmd as BoardCmd};
    let board = test_folder::own(
        env::temp_dir().join(format!("zendo-exit-back-board-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&board);
    fs::create_dir_all(&board).unwrap();
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "a.md", "fails\n");
    quit(&mut app, &executor);
    answers_until(&mut app, &executor, &mut answers, |app| {
        query::quit_window(app).is_some_and(|w| w.failed > 0)
    })
    .await;
    let mut app = Engine::new(app);
    let mut last = String::new();
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits)
    );
    let esc = Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    run(&mut app, &executor, esc);
    assert!(!query::quit(&app), "back ends the quit");
    executor.run(Cmd::agent(BoardCmd {
        dir: board.join("board"),
        ticket: 7,
        ask: BoardAsk::Poll,
    }));
    let end = Instant::now() + WITHIN;
    let mut answered = false;
    while !answered && Instant::now() < end {
        if let Ok(Some(msg)) = time::timeout(Duration::from_millis(50), answers.recv()).await {
            let msg = format!("{msg:?}");
            answered = msg.contains("ticket: 7") || msg.contains("n: 7");
        }
    }
    let _ = fs::remove_dir_all(&board);
    assert!(
        answered,
        "not within {WITHIN:?}: the answer of the ask of the board after back"
    );
}

/// A write of the state of zendo fails; the other commands as `disk` does them.
fn state_fails(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Write {
            file: app::Own::State,
            ..
        } => vec![Msg::Wrote {
            file: app::Own::State,
            failure: Some("db.json: read-only file system".into()),
        }],
        command => disk(command, context),
    }
}

// WRITE-46, WRITE-45, WRITE-49, CORE-3: the steps of the quit write the state of zendo, a change
// in order, and the write fails: through the order of the exit the core gives no notice before the
// fact of the changes in order that came after the steps, so the window of the quit offers try
// again and back, and no service has the notice.
#[tokio::test]
async fn a_change_in_order_of_the_steps_of_the_quit_comes_before_the_notice() {
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(state_fails, Context::default(), results);
    let mut app = Engine::new(test_app::app());
    quit(&mut app, &executor);
    let mut last = String::new();
    let end = Instant::now() + WITHIN;
    while query::quit_window(&app).is_none_or(|w| w.failed == 0) {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: the window of the failed write"
        );
        if leaving_now(&mut app, &mut executor, &mut last) != Some(Exit::Waits) {
            break;
        }
        if let Ok(Some(msg)) = time::timeout(Duration::from_millis(50), answers.recv()).await {
            run(&mut app, &executor, msg);
        }
    }
    let window = query::quit_window(&app).expect("the window of the failed write of the state");
    assert_eq!(
        window.answers(),
        [
            leaving_group::Answer::Again,
            leaving_group::Answer::Force,
            leaving_group::Answer::Back
        ]
    );
    assert_eq!(executor.stopping(), None, "no service has the notice");
}

/// The answers of the executor go to the model until the window of the quit shows a failed write
/// (WRITE-43), and then back ends the quit, as `esc` does in the window (WRITE-49): the stop of a
/// quit, before the model goes into the engine, for the steps after it that no message asks for.
async fn stopped(app: &mut App, executor: &Executor, answers: &mut UnboundedReceiver<Msg>) {
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    answers_until(app, executor, answers, |app| {
        query::quit_window(app).is_some_and(|w| w.failed > 0)
    })
    .await;
    run(
        app,
        executor,
        Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    assert!(!query::quit(app), "back ends the quit");
}

#[tokio::test]
async fn a_later_exit_stops_again_for_a_new_failure() {
    // WRITE-7, WRITE-3 (S76-3): after a stop, the user goes on and writes a new text; the next exit
    // whose write fails stops again. The first stop is the answer of the failed write, as the exit
    // gives it (`a_write_that_fails_at_the_exit_keeps_zendo_open` checks the exit that stops); the
    // writes after it go before the model goes into the engine.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "a.md", "fails\n");
    quit(&mut app, &executor);
    stopped(&mut app, &executor, &mut answers).await;
    let path = PathBuf::from("/exit/a.md");
    let cmds = sent(&mut app, [write_msg(path.clone(), "fails, with more\n")]);
    cmds.into_iter().for_each(|c| executor.run(c));
    let answer = time::timeout(WITHIN, answers.recv())
        .await
        .expect("not within WITHIN: the answer of the write")
        .expect("the answers of the executor");
    run(&mut app, &executor, answer);
    quit(&mut app, &executor);
    let cmds = sent(&mut app, [write_msg(path.clone(), "fails, with more\n")]);
    cmds.into_iter().for_each(|c| executor.run(c));
    let mut app = Engine::new(app);
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, WITHIN).await;
    assert_eq!(
        left,
        Left::Stays,
        "the text changed since the stop: its failure stops the exit again"
    );
}

#[tokio::test]
async fn a_failed_write_of_the_float_at_the_exit_keeps_its_text() {
    // WRITE-7, WRITE-3 (S76-1): the quit from the float saves its note; when the write fails at the
    // exit, the float still holds the text, not saved.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = Engine::new(test_app::app_of(Config {
        notes_dir: PathBuf::from("/exit/notes-float"),
        ..Config::default()
    }));
    run(&mut app, &executor, float_msg());
    let key = |app: &mut Engine, k: KeyEvent| run(app, &executor, Msg::Key(k));
    for c in "fails".chars() {
        key(
            &mut app,
            KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE),
        );
    }
    key(
        &mut app,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    );
    assert!(query::quit(&app), "the quit key of the float quits");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, WITHIN).await;
    assert_eq!(left, Left::Stays);
    assert!(query::docs(&app).float_open(), "the float stays open");
    assert!(
        query::docs(&app).edit_text().contains("fails") && query::docs(&app).edit_dirty(),
        "{:?}",
        query::docs(&app).edit_text()
    );
}

#[tokio::test]
async fn saving_shows_over_a_message() {
    // WRITE-7 (S76-4): "saving…" shows while the exit waits, also over a message of the status
    // bar.
    let (mut app, _executor, _answers) = quitting("held:saving-shows\n");
    drop(told(
        &mut app,
        [
            Msg::Status(status::Msg::Say("a message of the last seconds".into())),
            Msg::Resize {
                width: 100,
                height: 20,
            },
        ],
    ));
    let shown = screen(&app);
    assert!(shown.contains("saving a.md…"), "{shown}");
    open_gate("saving-shows");
}

/// The wait of the exit with the limit `limit`, at which the user gives up, then the exit, counting
/// the calls of the quit steps; the result and the time.
async fn exit_now(
    app: &mut Engine,
    executor: &mut Executor,
    answers: &mut UnboundedReceiver<Msg>,
    limit: Duration,
) -> (Exit, usize, Duration) {
    let (start, mut settled) = (Instant::now(), 0);
    let step = |app: &mut Engine, msg: Msg| run(app, executor, msg);
    if leave(app, answers, limit, step, |_| {}).await == Left::Stays {
        return (Exit::Stays, settled, start.elapsed());
    }
    let tell = |app: &mut Engine, executor: &Executor, told: Told| {
        settled += usize::from(matches!(told, Told::Settle));
        told_to(app, executor, told);
    };
    let exit = exit_until(app, executor, answers, tell, &mut String::new()).await;
    (exit, settled, start.elapsed())
}

#[tokio::test]
async fn a_failed_write_holds_the_exit_after_the_steps_of_the_quit() {
    // WRITE-7, WRITE-43, SESSIONS-6: the steps of the quit run first, before the wait; then a
    // write that fails holds the exit with the window of the quit.
    let (mut app, mut executor, mut answers) = quitting("fails\n");
    let mut last = String::new();
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits)
    );
    assert!(query::quits(&app), "the steps of the quit ran first");
    let answer = time::timeout(WITHIN, answers.recv())
        .await
        .expect("not within WITHIN: the answer of the write")
        .expect("the answers of the executor");
    run(&mut app, &executor, answer);
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits),
        "the window holds the exit"
    );
    assert!(query::quit_window(&app).is_some_and(|w| w.failed == 1));
}

#[tokio::test]
async fn the_exit_names_what_it_gave_up() {
    // WRITE-54, FAIL-6, FAIL-7: the user gives up a write that never ends; the steps of the quit
    // run once, and the exit names the file whose write did not end, with its backup.
    let (mut app, mut executor, mut answers) = quitting("never\n");
    let (exit, settled, _) = exit_now(&mut app, &mut executor, &mut answers, Duration::ZERO).await;
    assert_eq!(settled, 1);
    let Exit::Ends(Some(why)) = exit else {
        panic!("the exit gave up: {exit:?}")
    };
    assert!(
        why.contains("a.md") && why.contains("backup name~~"),
        "{why}"
    );
}

/// A write of `body` to `/exit/<name>` that the executor runs.
fn write_of(app: &mut App, executor: &Executor, name: &str, body: &str) {
    let path = PathBuf::from(format!("/exit/{name}"));
    let cmds = sent(app, [write_msg(path, body)]);
    cmds.into_iter().for_each(|c| executor.run(c));
}

/// The quit, as the quit key asks for it; its commands go to `executor`.
fn quit(app: &mut impl Takes, executor: &Executor) {
    run(app, executor, quit_msg());
}

#[tokio::test]
async fn each_failed_document_shows_in_the_window() {
    // WRITE-43, WRITE-7: after the window for a.md and back, a failed write of b.md at a later
    // exit shows in the window of the quit too, with its own row.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = Engine::new(stopped_for_a_and_b(&executor, &mut answers).await);
    assert_eq!(
        leave_now(&mut app, &executor, &mut answers, WITHIN).await.0,
        Left::Stays,
        "b.md stops the exit too"
    );
    let has_b = |app: &Engine| {
        query::quit_window(app).is_some_and(|w| w.rows.iter().any(|(name, _)| name == "b.md"))
    };
    while !has_b(&app) {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("not within {WITHIN:?}: the row of b.md in the window")
        };
        run(&mut app, &executor, msg);
    }
}

/// The model after the stop of a quit for the failed write of a.md, with the quit asked again and
/// a write of b.md that fails, whose answer has not come (S76-3).
async fn stopped_for_a_and_b(executor: &Executor, answers: &mut UnboundedReceiver<Msg>) -> App {
    let mut app = test_app::app();
    write_of(&mut app, executor, "a.md", "fails\n");
    quit(&mut app, executor);
    stopped(&mut app, executor, answers).await;
    quit(&mut app, executor);
    write_of(&mut app, executor, "b.md", "fails too\n");
    app
}

/// The exit with the steps of the quit of the program, as the loop runs them: the message of the
/// exit, and the query of the end (CORE-3), after the wait for the writes.
async fn exit_settled(
    app: &mut Engine,
    executor: &mut Executor,
    answers: &mut UnboundedReceiver<Msg>,
) -> Exit {
    let step = |app: &mut Engine, msg: Msg| run(app, executor, msg);
    if leave(app, answers, WITHIN, step, |_| {}).await == Left::Stays {
        return Exit::Stays;
    }
    exit_until(app, executor, answers, told_to, &mut String::new()).await
}

#[tokio::test]
async fn the_exit_with_no_write_ends_through_the_message_of_the_exit() {
    // WRITE-7, CORE-3: with no write and no terminal, the steps of the quit, which the loop asks
    // for with the message of the exit, end zendo, and the exit gives up nothing.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = Engine::new(test_app::app());
    let quit = Msg::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
    run(&mut app, &executor, quit);
    assert!(!query::quits(&app), "the quit key decides no end");
    assert_eq!(
        exit_settled(&mut app, &mut executor, &mut answers).await,
        Exit::Ends(None)
    );
    assert!(query::quits(&app), "the steps of the quit end zendo");
}

#[tokio::test]
async fn what_the_exit_gave_up_shows_on_its_last_screen() {
    // WRITE-7, FAIL-6: the words of what the exit gave up go to the status bar with a message of
    // the core, and the last draw shows them.
    let (mut app, mut executor, mut answers) = quitting("never\n");
    let step = |app: &mut Engine, msg: Msg| run(app, &executor, msg);
    assert_eq!(
        leave(&mut app, &mut answers, Duration::ZERO, step, |_| {}).await,
        Left::Ends
    );
    let mut last = String::new();
    let exit = exit_until(&mut app, &mut executor, &mut answers, told_to, &mut last).await;
    assert!(matches!(exit, Exit::Ends(Some(_))), "{exit:?}");
    assert!(last.contains("zendo ended before"), "{last}");
}

#[tokio::test]
async fn the_quit_saves_once_before_the_wait() {
    // WRITE-7 (S76-9): the quit saves the text before the exit waits for the writes; the steps of
    // the quit save nothing again.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = Engine::new(test_app::app_of(Config {
        notes_dir: PathBuf::from("/exit/notes-once"),
        ..Config::default()
    }));
    let key = |app: &mut Engine, executor: &Executor, k: KeyEvent| run(app, executor, Msg::Key(k));
    run(&mut app, &executor, float_msg());
    "once saved".chars().for_each(|c| {
        key(
            &mut app,
            &executor,
            KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE),
        )
    });
    key(
        &mut app,
        &executor,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    );
    let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
    assert_eq!(exit, Exit::Ends(None));
    assert_eq!(writes_of("once-saved"), 1, "one write of the note");
}

#[tokio::test]
async fn the_quit_from_the_find_panel_saves_first() {
    // WRITE-7, FAIL-1 (S76-9): a quit key with no modifier, which the find panel hears, quits as
    // the other quit keys do; the save of the note of write mode (at the open of the panel, and at
    // the quit) fails, and zendo stays open.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app_of(Config {
        notes_dir: PathBuf::from("/exit/notes-find"),
        ..Config::default()
    });
    run(&mut app, &executor, write_new_msg());
    let key = |app: &mut App, executor: &Executor, k: KeyEvent| run(app, executor, Msg::Key(k));
    "fails".chars().for_each(|c| {
        key(
            &mut app,
            &executor,
            KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE),
        )
    });
    // A quit key with ctrl goes as a global key over the panel; one with no modifier is the
    // panel's own.
    run(
        &mut app,
        &executor,
        keymap_msg("[global]\nquit = [\"f10\"]\n"),
    );
    run(
        &mut app,
        &executor,
        Msg::docs(PlainMsg::Find(FindPlain::Show)),
    );
    assert_eq!(
        query::overlays(&app).top(),
        Some(overlays::Overlay::Find),
        "the find panel is open"
    );
    key(
        &mut app,
        &executor,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    );
    assert!(query::quit(&app), "the quit key of the find panel quits");
    let mut app = Engine::new(app);
    assert_eq!(
        exit_settled(&mut app, &mut executor, &mut answers).await,
        Exit::Stays
    );
}

#[test]
fn a_way_out_with_no_exit_names_what_it_gave_up() {
    // WRITE-7 (S76-10): an error of the draw ends the loop with no exit; a write that does not
    // end in the limit fills `given_up`, so that the last sync of the notes waits for the next
    // start.
    // The limit is a time: a run over it runs again, with a document of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let name = format!("drawn-{run}.md");
        let (results, _answers) = unbounded_channel();
        let mut executor = Executor::start_with(disk, Context::default(), results);
        let mut app = test_app::app();
        write_of(&mut app, &executor, &name, "never\n");
        let mut app = Engine::new(app);
        wait_until("the write that never ends starts", || writes_of(&name) == 1);
        let mut given_up = None;
        let broken: Result<(), &str> = Err("no terminal");
        assert_eq!(
            way_out(
                broken,
                &mut app,
                &mut executor,
                &mut unbounded_channel().1,
                &mut given_up
            ),
            Err("no terminal")
        );
        assert!(
            given_up.as_deref().is_some_and(|why| why.contains(&name)),
            "{given_up:?}"
        );
        let start = Instant::now();
        drop(executor);
        over(
            "the drop waits no more",
            start.elapsed(),
            Duration::from_millis(300),
        )
    });
}

#[test]
fn a_way_out_with_no_error_changes_nothing() {
    // WRITE-7 (S76-10): a draw that works leaves the executor alone.
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut given_up = None;
    let drawn: Result<u8, &str> = Ok(1);
    assert_eq!(
        way_out(
            drawn,
            &mut Engine::new(test_app::app()),
            &mut executor,
            &mut unbounded_channel().1,
            &mut given_up
        ),
        Ok(1)
    );
    assert_eq!(given_up, None);
}

#[test]
fn the_last_words_name_the_sync_only_with_a_notes_repo() {
    // WRITE-7, FAIL-6 (S76-5): the terminal tells of the notes sync only when a notes repo is set.
    let why = "zendo ended before the write of a.md ended";
    assert_eq!(
        last_words(why, true),
        format!("zendo: {why}; the notes sync at the next start")
    );
    assert_eq!(last_words(why, false), format!("zendo: {why}"));
}

#[tokio::test]
async fn the_quit_key_with_no_modifier_in_the_theme_picker_saves_first() {
    // WRITE-7, FAIL-1 (S76-9): a quit key with no modifier, which the theme picker hears, saves
    // the note that is not saved; a write that fails keeps zendo open. The user writes the note,
    // leaves write mode while its write fails, and opens the picker with `t` in read mode.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app_of(Config {
        notes_dir: PathBuf::from("/exit/notes-picker"),
        ..Config::default()
    });
    run(
        &mut app,
        &executor,
        keymap_msg("[global]\nquit = [\"f10\"]\n"),
    );
    let key = |app: &mut App, executor: &Executor, code: KeyCode| {
        run(
            app,
            executor,
            Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        )
    };
    run(&mut app, &executor, write_new_msg());
    "fails in picker"
        .chars()
        .for_each(|c| key(&mut app, &executor, KeyCode::Char(c)));
    key(&mut app, &executor, KeyCode::Esc);
    while query::docs(&app).writes_failed().is_empty() {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("the answers of the write")
        };
        run(&mut app, &executor, msg);
    }
    assert!(!query::docs(&app).writing(), "read mode");
    assert_eq!(writes_of("fails-in-picker"), 1, "the write of `esc` failed");
    key(&mut app, &executor, KeyCode::Char('t'));
    assert!(query::look(&app).open(), "the theme picker is open");
    key(&mut app, &executor, KeyCode::F(10));
    assert!(query::quit(&app), "the quit key of the theme picker quits");
    let mut app = Engine::new(app);
    assert_eq!(
        exit_settled(&mut app, &mut executor, &mut answers).await,
        Exit::Stays
    );
    assert_eq!(
        writes_of("fails-in-picker"),
        2,
        "the quit wrote the note again"
    );
}

#[tokio::test]
async fn a_write_that_failed_in_read_mode_is_written_again_at_the_quit() {
    // WRITE-7, WRITE-3 (S76-12): the user writes a note and leaves write mode; its write fails.
    // The quit writes the text again; when that write fails too, zendo stays open, and the second
    // quit leaves.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app_of(Config {
        notes_dir: PathBuf::from("/exit/notes-read"),
        ..Config::default()
    });
    run(&mut app, &executor, write_new_msg());
    "fails in read".chars().for_each(|c| {
        run(
            &mut app,
            &executor,
            Msg::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)),
        )
    });
    // `esc` ends write mode: the note is saved (WRITE-1).
    run(
        &mut app,
        &executor,
        Msg::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
    );
    // The failure, and the end of the requests of the path, which makes the path failed.
    while query::docs(&app).writes_failed().is_empty() {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("the answers of the write")
        };
        run(&mut app, &executor, msg);
    }
    assert_eq!(writes_of("fails-in-read"), 1);
    assert!(!query::docs(&app).writing(), "read mode");
    run(
        &mut app,
        &executor,
        Msg::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
    );
    let mut app = Engine::new(app);
    assert_eq!(
        exit_settled(&mut app, &mut executor, &mut answers).await,
        Exit::Stays,
        "the write at the quit fails: zendo stays"
    );
    assert_eq!(
        writes_of("fails-in-read"),
        2,
        "the quit wrote the text again"
    );
    // The force close of the window ends zendo without the text (WRITE-44).
    run(
        &mut app,
        &executor,
        Msg::Key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE)),
    );
    assert!(
        matches!(
            exit_settled(&mut app, &mut executor, &mut answers).await,
            Exit::Ends(_)
        ),
        "the force close leaves"
    );
}

#[tokio::test]
async fn the_loop_goes_on_while_the_quit_waits() {
    // WRITE-7, CORE-3: the loop calls the exit after each step: with no quit there is none; while
    // a write runs, the exit tells the loop that the quit waits, at once, with no wait of its own.
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "loop.md", "never\n");
    let mut app = Engine::new(app);
    let mut last = String::new();
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        None,
        "no quit"
    );
    quit(&mut app, &executor);
    let start = Instant::now();
    assert_eq!(
        leaving_now(&mut app, &mut executor, &mut last),
        Some(Exit::Waits)
    );
    assert!(start.elapsed() < WITHIN, "the exit does not block the loop");
}

#[tokio::test]
async fn a_failed_write_is_no_write_that_runs() {
    // WRITE-7 (S76-20, M7, M8): a failed write is not saved by the exit: "saving…" shows only
    // while a write runs, and the message at the limit names only the writes that run.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    // The failure of the write opens the window of the quit; a second quit tries the text again,
    // and its failure shows the window again (WRITE-43, S76-12).
    write_of(&mut app, &executor, "failed.md", "fails\n");
    quit(&mut app, &executor);
    let mut app = Engine::new(app);
    assert_eq!(
        leave_now(&mut app, &executor, &mut answers, WITHIN).await.0,
        Left::Stays,
        "the failure stops the first quit"
    );
    quit(&mut app, &executor);
    assert_eq!(
        leave_now(&mut app, &executor, &mut answers, WITHIN).await.0,
        Left::Stays,
        "the second failure shows the window again"
    );
    assert!(
        query::quit(&app) && !query::docs(&app).writes_failed().is_empty(),
        "the quit is asked, with a failed write"
    );
    drop(app.take(Msg::Resize {
        width: 100,
        height: 20,
    }));
    assert!(
        !screen(&app).contains("saving"),
        "a failed write runs no more"
    );
    // The same quits with a write that runs after them: the model takes the answers of the
    // failed writes as the two exits above give them, and the write goes before the model goes
    // into the engine.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "failed.md", "fails\n");
    quit(&mut app, &executor);
    stopped(&mut app, &executor, &mut answers).await;
    quit(&mut app, &executor);
    answers_until(&mut app, &executor, &mut answers, |app| {
        query::writes_done(app)
    })
    .await;
    assert!(
        query::quit(&app) && !query::docs(&app).writes_failed().is_empty(),
        "the quit is asked, with a failed write"
    );
    drop(app.take(Msg::Resize {
        width: 100,
        height: 20,
    }));
    write_of(&mut app, &executor, "runs.md", "never\n");
    let shown = screen(&app);
    assert!(
        shown.contains("Cannot save 1 file") && shown.contains("failed.md"),
        "the window names the failed text: {shown}"
    );
    let mut app = Engine::new(app);
    let why = end(
        &mut app,
        &mut executor,
        Duration::from_millis(200),
        |_, _| {},
    )
    .expect("the exit gives up");
    assert!(
        why.contains("runs.md") && !why.contains("failed.md"),
        "{why}"
    );
}

/// A disk whose writes fail; a body "held:<gate>" waits for its gate first.
fn failing_disk(command: Cmd, _: &Context) -> Vec<Msg> {
    if let Cmd::File(app::FileOp::Move { target, .. }) = &command {
        if target.to_string_lossy().contains("never") {
            never_answers();
        }
        return Vec::new();
    }
    let Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) = command else {
        return Vec::new();
    };
    if let Some(gate) = body.strip_prefix("held:") {
        held_at(gate.trim_end());
    }
    vec![Msg::docs(writes_io::News::Written {
        path,
        result: Err("no room".into()),
    })]
}

#[tokio::test]
async fn writes_that_replace_each_other_and_fail_wait_for_the_quit() {
    // WRITE-2, WRITE-7 (S76-21): three saves while the first write runs: the writer does the last
    // of the two that wait in their place, so two answers come for three requests. When they
    // fail, no write runs, and the text waits for the quit.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(failing_disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "replaced.md", "held:replaced\n");
    gate_started("replaced");
    write_of(&mut app, &executor, "replaced.md", "two\n");
    write_of(&mut app, &executor, "replaced.md", "three\n");
    open_gate("replaced");
    while !query::docs(&app).writes_none_run() {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("not within {WITHIN:?}: no write runs after the answers")
        };
        step::update(&mut app, msg, clock::now())
            .into_iter()
            .for_each(|c| executor.run(c));
    }
    let again: Vec<String> = step::update(&mut app, quit_msg(), clock::now())
        .into_iter()
        .filter_map(|command| match command {
            Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { body, .. })) => {
                Some(body.to_string())
            }
            _ => None,
        })
        .collect();
    assert_eq!(again, ["three\n"], "the last text waits for one more try");
}

#[tokio::test]
async fn the_exit_waits_for_a_held_move() {
    // FILES-13, WRITE-7 (S76-36): the core asks two moves of a note, the second held behind the
    // first, and quits before the answers, on real files: the exit waits for the moves too, so the
    // note is in its last file, as its keys name it.
    let root = test_folder::temp("zendo-exit-moves");
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let (a, b, c) = (notes.join("a.md"), notes.join("b.md"), notes.join("c.md"));
    fs::write(&a, "# A\n").unwrap();
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::new(root.clone()), results);
    let mut app = test_app::app();
    let note = Note::of(&a, "# A\n".to_string(), chrono::Local::now());
    load_notes(&mut app, vec![note]);
    let cmds = sent(
        &mut app,
        [move_msg(&a, &b), move_msg(&b, &c), quit_msg().into()],
    );
    // The load that the moves ask for reads no notes folder of the app: it does not run here.
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    let mut app = Engine::new(app);
    assert!(
        matches!(
            exit_settled(&mut app, &mut executor, &mut answers).await,
            Exit::Ends(None)
        ),
        "the quit ends"
    );
    drop(executor);
    assert_eq!(
        (
            a.exists(),
            b.exists(),
            fs::read_to_string(&c).ok().as_deref()
        ),
        (false, false, Some("# A\n")),
        "the note is in its last file"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The app with the moves of `/exit/<old>` to `/exit/<new>`, one after the other, that the fake
/// disk never answers, and the quit asked: a move to a name with "never" does not end in the time
/// of a test; a move from the name of the move before is held behind it.
fn quitting_with_moves(moves: &[(&str, &str)]) -> (Engine, Executor, UnboundedReceiver<Msg>) {
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    let at = |name: &str| PathBuf::from(format!("/exit/{name}"));
    let asked = moves.iter().map(|(old, new)| move_msg(&at(old), &at(new)));
    let cmds = sent(&mut app, asked.chain([quit_msg().into()]));
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    (Engine::new(app), executor, answers)
}

#[tokio::test]
async fn the_exit_that_waits_for_a_move_shows_it_and_names_it() {
    // WRITE-7, FAIL-6 (S76-38): while the exit waits only for moves, the screen shows "saving…";
    // at the limit the exit names the move that did not end with its two names, with no words of
    // a backup, which a move does not leave.
    let (mut app, mut executor, mut answers) = quitting_with_moves(&[("m.md", "never-n.md")]);
    let (left, frames, _) = leave_now(
        &mut app,
        &executor,
        &mut answers,
        Duration::from_millis(200),
    )
    .await;
    assert_eq!(left, Left::Ends);
    assert!(frames[0].contains("saving…"), "{}", frames[0]);
    let why = end(
        &mut app,
        &mut executor,
        Duration::from_millis(100),
        |_: &mut Engine, _: &Executor| {},
    )
    .expect("the exit names the move");
    assert!(
        why.contains("the move of /exit/m.md to /exit/never-n.md"),
        "{why}"
    );
    assert!(!why.contains("backup"), "{why}");
}

#[tokio::test]
async fn a_held_move_is_named_when_the_move_before_it_ended() {
    // WRITE-7, FAIL-6 (S76-38): the first move ended, but its answer came after the limit: the move
    // held behind it never went to the runtime, and the exit names only that one.
    let (mut app, mut executor, mut answers) =
        quitting_with_moves(&[("p.md", "q.md"), ("q.md", "r.md")]);
    assert_eq!(
        leave_now(
            &mut app,
            &executor,
            &mut answers,
            Duration::from_millis(100)
        )
        .await
        .0,
        Left::Ends
    );
    let why = end(
        &mut app,
        &mut executor,
        WITHIN,
        |_: &mut Engine, _: &Executor| {},
    )
    .expect("the exit names the held move");
    assert!(
        why.contains("the move of /exit/q.md to /exit/r.md") && !why.contains("p.md"),
        "{why}"
    );
    assert!(!why.contains("backup"), "{why}");
}

#[test]
fn a_way_out_with_no_exit_writes_the_text_that_waits() {
    // WRITE-7 (B4B-2, B4B-20): the text of the float waits for its autosave when an error of the
    // draw ends the loop with no exit: the way out writes it, as the quit does, and the model takes
    // the answer of the write: a write that ended is not given up.
    let (mut app, mut executor, mut answers) = typed("way out typed");
    let broken: Result<(), &str> = Err("no terminal");
    let mut given = None;
    assert_eq!(
        way_out(broken, &mut app, &mut executor, &mut answers, &mut given),
        Err("no terminal")
    );
    drop(executor);
    assert_eq!(
        writes_of("way-out-typed"),
        1,
        "the text that waited is written"
    );
    assert_eq!(given, None, "a write that ended is not given up");
}

/// The app with the float open and `text` typed into it, with the executor of the fake disk.
fn typed(text: &str) -> (Engine, Executor, UnboundedReceiver<Msg>) {
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = Engine::new(test_app::app());
    run(&mut app, &executor, float_msg());
    for c in text.chars() {
        let key = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        run(&mut app, &executor, Msg::Key(key));
    }
    (app, executor, answers)
}

#[test]
fn a_way_out_after_the_quit_saves_no_second_time() {
    // WRITE-7, S76-12 (B4B-21): the quit asked for its writes; a draw that fails after it ends the
    // loop with no second save.
    let (mut app, mut executor, mut answers) = typed("way out quit");
    quit(&mut app, &executor);
    assert!(query::quit(&app));
    let broken: Result<(), &str> = Err("no terminal");
    let mut given = None;
    let _ = way_out(broken, &mut app, &mut executor, &mut answers, &mut given);
    drop(executor);
    assert_eq!(writes_of("way-out-quit"), 1, "one write");
    assert_eq!(given, None, "{given:?}");
}

#[test]
fn a_way_out_names_a_write_that_failed() {
    // FAIL-2, WRITE-7 (B4B-40): the write of a way out fails: the way out names the text that is
    // not saved, for the terminal after it.
    let (mut app, mut executor, mut answers) = typed("way out fails");
    let broken: Result<(), &str> = Err("no terminal");
    let mut given = None;
    let _ = way_out(broken, &mut app, &mut executor, &mut answers, &mut given);
    drop(executor);
    assert_eq!(writes_of("way-out-fails"), 1);
    let why = given.expect("the way out names the failed write");
    assert!(
        why.contains("way-out-fails") && why.contains("not saved"),
        "{why}"
    );
}

#[test]
fn a_way_out_does_a_held_move_that_its_drain_releases() {
    // WRITE-7, FAIL-6 (S76-38, B4B-41, B4B-141): two moves of a note on real files, the second held
    // behind the first, then a way out: the answer of the first releases the second, which the way
    // out does within its limit; nothing is given up.
    let root = test_folder::temp("zendo-way-out-moves");
    let _ = fs::remove_dir_all(&root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let (a, b, c) = (notes.join("a.md"), notes.join("b.md"), notes.join("c.md"));
    fs::write(&a, "# A\n").unwrap();
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::new(root.clone()), results);
    let mut app = test_app::app();
    let note = Note::of(&a, "# A\n".to_string(), chrono::Local::now());
    load_notes(&mut app, vec![note]);
    let cmds = sent(&mut app, [move_msg(&a, &b), move_msg(&b, &c)]);
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    let mut app = Engine::new(app);
    let broken: Result<(), &str> = Err("no terminal");
    let mut given = None;
    let _ = way_out(broken, &mut app, &mut executor, &mut answers, &mut given);
    drop(executor);
    let moved = !b.exists() && c.exists();
    let _ = fs::remove_dir_all(&root);
    assert!(moved, "the note is in c.md");
    assert_eq!(given, None);
}

#[test]
fn a_way_out_follows_a_new_note_to_its_free_name() {
    // WRITE-7, NOTE-35 (B4B-60): the new note of a way out goes to the next free name: the write
    // ended, and nothing is given up.
    let (mut app, mut executor, mut answers) = typed("way out placed");
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    assert_eq!(writes_of("way-out-placed"), 1);
    assert_eq!(
        given, None,
        "a write that ended under its free name is not given up"
    );
}

#[test]
fn a_way_out_names_a_write_that_a_backup_stopped() {
    // FAIL-2, WRITE-26 (B4B-60): a backup that waits stops the write of a way out: the text is not
    // saved, and the way out names it so.
    let (mut app, mut executor, mut answers) = typed("way out backup");
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    let why = given.expect("the way out names the text");
    assert!(
        why.contains("way-out-backup")
            && why.contains("not saved")
            && !why.contains("ended before"),
        "{why}"
    );
}

/// The app with the note `a.md` on real files in `root`, loaded, and the moves of `a.md` to `b.md`
/// and of `b.md` to `c.md`, the second held behind the first, then a save of the note under its
/// last name, and the quit when `quit`; the executor has the commands. The paths of the three
/// files.
fn moved_and_saved(
    root: &Path,
    quit: bool,
) -> (Engine, Executor, UnboundedReceiver<Msg>, [PathBuf; 3]) {
    let _ = fs::remove_dir_all(root);
    let notes = root.join("docs/notes");
    fs::create_dir_all(&notes).unwrap();
    let (a, b, c) = (notes.join("a.md"), notes.join("b.md"), notes.join("c.md"));
    fs::write(&a, "# A\n").unwrap();
    let (results, answers) = unbounded_channel();
    let executor = Executor::start(Context::new(root.to_path_buf()), results);
    let mut app = test_app::app();
    let note = Note::of(&a, "# A\n".to_string(), chrono::Local::now());
    load_notes(&mut app, vec![note]);
    let asked = [
        move_msg(&a, &b),
        move_msg(&b, &c),
        write_msg(c.clone(), "# A\nmore\n"),
    ];
    let quit = quit.then(|| quit_msg().into());
    let cmds = sent(&mut app, asked.into_iter().chain(quit));
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    (Engine::new(app), executor, answers, [a, b, c])
}

/// The three files: whether `a.md` and `b.md` are there, and what `c.md` holds.
fn files_of([a, b, c]: &[PathBuf; 3]) -> (bool, bool, Option<String>) {
    (a.exists(), b.exists(), fs::read_to_string(c).ok())
}

#[tokio::test]
async fn a_save_under_the_name_of_a_held_move_waits_for_the_move() {
    // FILES-13, WRITE-7, NOTE-35 (B4B-82): a save of the note under the name that a held move goes
    // to makes no second file: the note is in its last file, with the saved text, after the exit.
    let root = test_folder::temp("zendo-exit-held-save");
    let (mut app, mut executor, mut answers, files) = moved_and_saved(&root, true);
    let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
    drop(executor);
    let found = files_of(&files);
    let _ = fs::remove_dir_all(&root);
    assert!(matches!(exit, Exit::Ends(None)), "{exit:?}");
    assert_eq!(
        found,
        (false, false, Some("# A\nmore\n".to_string())),
        "the note is in its last file"
    );
}

#[test]
fn a_way_out_with_a_save_under_the_name_of_a_held_move_makes_no_second_file() {
    // FILES-13, WRITE-7 (B4B-82): the same through a way out: no second file is made; the held
    // move that no executor takes any more is named.
    let root = test_folder::temp("zendo-way-out-held-save");
    let (mut app, mut executor, mut answers, files) = moved_and_saved(&root, false);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    let (a, b, c) = files_of(&files);
    let _ = fs::remove_dir_all(&root);
    assert!(
        !a && (c.is_none() || !b),
        "one file of the note: b.md {b}, c.md {c:?}"
    );
}

#[test]
fn a_way_out_names_no_move_that_ended() {
    // WRITE-7, S76-38 (B4B-80): a write never ends in the limit, and a move ends: its answer comes
    // with the drain, and the way out names only the write.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    let cmds = sent(
        &mut app,
        [move_msg(
            Path::new("/exit/pm.md"),
            Path::new("/exit/pn-done.md"),
        )],
    );
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    write_of(&mut app, &executor, "probe-pw.md", "never\n");
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    let why = given.expect("the write that did not end");
    assert!(
        why.contains("probe-pw.md") && !why.contains("pm.md"),
        "{why}"
    );
}

#[test]
fn a_way_out_names_each_text_that_a_backup_stopped() {
    // FAIL-2, WRITE-26 (B4B-81): two writes, each stopped by a backup that waits: the way out
    // names both texts, as texts that wait for the choice of a version, not as failed writes.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "probe-bk-1.md", "backup one\n");
    write_of(&mut app, &executor, "probe-bk-2.md", "backup two\n");
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    let why = given.expect("the texts that a backup stopped");
    assert!(
        why.contains("probe-bk-1.md") && why.contains("probe-bk-2.md"),
        "{why}"
    );
    assert!(
        why.contains("choice of a version") && !why.contains("failed"),
        "{why}"
    );
}

/// The note `note` on real files in `root`, with the other files `files`, loaded; the moves
/// `moves` one after the other, a save `save` of a path with its text, and the quit when `quit`;
/// the executor has the commands.
/// The note, the moves of its names, and a save of a name with its text.
type Steps<'a> = (
    &'a str,
    &'a [(&'a str, &'a str)],
    Option<(&'a str, &'a str)>,
);

fn on_disk(
    root: &Path,
    files: &[(&str, &str)],
    steps: Steps,
    quit: bool,
) -> (App, Executor, UnboundedReceiver<Msg>) {
    on_disk_with(perform::perform, root, files, steps, quit)
}

/// `on_disk` with the commands done by `perform`.
fn on_disk_with(
    perform: Perform<Router>,
    root: &Path,
    files: &[(&str, &str)],
    (note, moves, save): Steps,
    quit: bool,
) -> (App, Executor, UnboundedReceiver<Msg>) {
    let _ = fs::remove_dir_all(root);
    let at = |name: &str| root.join("docs/notes").join(name);
    for (name, text) in [(note, "# A\n")].iter().chain(files) {
        fs::create_dir_all(at(name).parent().unwrap()).unwrap();
        fs::write(at(name), text).unwrap();
    }
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(perform, Context::new(root.to_path_buf()), results);
    let mut app = test_app::app();
    let loaded = Note::of(&at(note), "# A\n".to_string(), chrono::Local::now());
    load_notes(&mut app, vec![loaded]);
    let asked = moves.iter().map(|(old, new)| move_msg(&at(old), &at(new)));
    let saved = save.map(|(path, text)| write_msg(at(path), text));
    let quit = quit.then(|| quit_msg().into());
    let cmds = sent(&mut app, asked.chain(saved).chain(quit));
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    (app, executor, answers)
}

/// What the files `names` of the notes folder of `root` hold.
fn texts(root: &Path, names: &[&str]) -> Vec<Option<String>> {
    names
        .iter()
        .map(|name| fs::read_to_string(root.join("docs/notes").join(name)).ok())
        .collect()
}

#[tokio::test]
async fn a_held_save_goes_to_the_note_when_its_move_is_refused() {
    // FAIL-2, FAIL-6, WRITE-7 (B4B-90): `b.md` is there: the first move is refused, and the held
    // move goes back with it; the save that waited for it goes to the file of the note, the exit
    // ends at once, and the words of the exit name the refusal. "At once" is a bound of a run: a
    // run over it runs again, in a folder of its own.
    let mut run = 0;
    within_three_runs(|| {
        run += 1;
        let root = test_folder::temp(&format!("zendo-exit-refused-held-save-{run}"));
        async move {
            let (app, mut executor, mut answers) = on_disk(
                &root,
                &[("b.md", "other\n")],
                (
                    "a.md",
                    &[("a.md", "b.md"), ("b.md", "c.md")],
                    Some(("c.md", "# A\nmore\n")),
                ),
                true,
            );
            let mut app = Engine::new(app);
            let start = Instant::now();
            let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
            let took = start.elapsed();
            drop(executor);
            let found = texts(&root, &["a.md", "b.md", "c.md"]);
            let _ = fs::remove_dir_all(&root);
            assert!(matches!(exit, Exit::Ends(None)), "{exit:?}");
            assert_eq!(
                found,
                [
                    Some("# A\nmore\n".to_string()),
                    Some("other\n".to_string()),
                    None
                ]
            );
            let words = query::exit_words(&app).unwrap_or_default();
            assert!(
                words.contains("a.md") && words.contains("exists"),
                "{words}"
            );
            over("the exit ends at once", took, Duration::from_secs(2))
        }
    })
    .await;
}

#[test]
fn a_way_out_names_a_save_that_waited_for_a_move() {
    // FAIL-2, WRITE-7 (B4B-91): a write that never ends spends the limit of a way out, which then
    // gives up the move that its drain releases and the save that waits for it: the text of the
    // save is named as not saved, with no words about a backup, which it never had.
    let root = test_folder::temp("zendo-way-out-held-save-named");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[],
        (
            "a.md",
            &[("a.md", "b.md"), ("b.md", "c.md")],
            Some(("c.md", "# A\nmore\n")),
        ),
        false,
    );
    let never = root.join("docs/notes/n-never.md");
    let cmds = sent(&mut app, [write_msg(never, "never\n")]);
    cmds.into_iter().for_each(|c| executor.run(c));
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let why = given.expect("the text that is not saved");
    let writes = format!(
        "before the write of {} and the move",
        root.join("docs/notes/n-never.md").display()
    );
    let _ = fs::remove_dir_all(&root);
    assert!(
        why.contains("c.md is not saved: it waited for the move of") && why.contains(&writes),
        "only the write that runs keeps a backup: {why}"
    );
}

#[tokio::test]
async fn a_save_in_the_folder_of_a_held_rename_waits_for_it() {
    // FILES-13, NOTE-35 (B4B-92): two renames of the folder of the note, the second held, and a save
    // in the last name: the note is one file, in the last folder.
    let root = test_folder::temp("zendo-exit-held-folder-save");
    let (app, mut executor, mut answers) = on_disk(
        &root,
        &[],
        (
            "f/a.md",
            &[("f", "g"), ("g", "h")],
            Some(("h/a.md", "# A\nmore\n")),
        ),
        true,
    );
    let mut app = Engine::new(app);
    let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
    drop(executor);
    let found = texts(&root, &["f/a.md", "g/a.md", "h/a.md"]);
    let _ = fs::remove_dir_all(&root);
    assert!(matches!(exit, Exit::Ends(None)), "{exit:?}");
    assert_eq!(found, [None, None, Some("# A\nmore\n".to_string())]);
}

#[tokio::test]
async fn a_held_save_does_not_go_against_a_file_of_another_program() {
    // FILES-13, WRITE-23, FAIL-6 (B4B-93): another program made `c.md`: the held move is refused,
    // the save that waited for it goes to the file of the note, `c.md` keeps its text, and the
    // words of the exit name the refusal.
    let root = test_folder::temp("zendo-exit-held-save-foreign");
    let (mut app, mut executor, mut answers) = on_disk(
        &root,
        &[],
        (
            "a.md",
            &[("a.md", "b.md"), ("b.md", "c.md")],
            Some(("c.md", "# A\nmore\n")),
        ),
        false,
    );
    fs::write(root.join("docs/notes/c.md"), "foreign\n").unwrap();
    let cmds = sent(&mut app, [quit_msg()]);
    cmds.into_iter().for_each(|cmd| executor.run(cmd));
    let mut app = Engine::new(app);
    let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
    drop(executor);
    let found = texts(&root, &["a.md", "b.md", "c.md", "c.md~~"]);
    let _ = fs::remove_dir_all(&root);
    assert!(matches!(exit, Exit::Ends(None)), "{exit:?}");
    assert_eq!(
        found,
        [
            None,
            Some("# A\nmore\n".to_string()),
            Some("foreign\n".to_string()),
            None
        ]
    );
    let words = query::exit_words(&app).unwrap_or_default();
    assert!(
        words.contains("c.md") && words.contains("exists"),
        "{words}"
    );
}

#[test]
fn a_way_out_names_a_refused_move_and_not_its_held_move() {
    // FAIL-6, WRITE-7, S76-38 (B4B-95): `b.md` is there: the first move is refused, and the held
    // move goes back with it; the way out names no move as not ended, and the words of the exit
    // name the refusal.
    let root = test_folder::temp("zendo-way-out-refused-move");
    let (app, mut executor, mut answers) = on_disk(
        &root,
        &[("b.md", "other\n")],
        ("a.md", &[("a.md", "b.md"), ("b.md", "c.md")], None),
        false,
    );
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    let _ = fs::remove_dir_all(&root);
    assert!(
        !given.as_deref().unwrap_or_default().contains("move of"),
        "{given:?}"
    );
    let words = query::exit_words(&app).unwrap_or_default();
    assert!(
        words.contains("a.md") && words.contains("exists"),
        "{words}"
    );
}

#[test]
fn a_way_out_names_a_sent_move_that_did_not_end() {
    // WRITE-7, S76-38 (B4B-96): a move that went to the runtime does not end in the limit: the way
    // out names it.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    let cmds = sent(
        &mut app,
        [move_msg(
            Path::new("/exit/q1.md"),
            Path::new("/exit/q-never.md"),
        )],
    );
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    assert!(
        given
            .as_deref()
            .unwrap_or_default()
            .contains("the move of /exit/q1.md to /exit/q-never.md"),
        "{given:?}"
    );
}

#[tokio::test]
async fn a_quit_names_each_text_that_a_backup_stopped() {
    // FAIL-2, WRITE-26 (B4B-94): two texts that waiting backups stopped: the quit stays open once
    // and names both.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "probe-q-bk-1.md", "backup one\n");
    write_of(&mut app, &executor, "probe-q-bk-2.md", "backup two\n");
    // The answers of the writes, and of what their steps asked for.
    executor
        .drain(&mut answers, |answer| {
            step::update(&mut app, answer, clock::now())
                .into_iter()
                .for_each(|c| executor.run(c))
        })
        .await;
    assert_eq!(
        query::docs(&app).texts_in_no_file().len(),
        2,
        "two texts in no file"
    );
    quit(&mut app, &executor);
    assert!(!query::quit(&app), "the quit stays open once");
    let said = query::status(&app).view().said.unwrap_or_default();
    assert!(
        said.contains("probe-q-bk-1.md") && said.contains("probe-q-bk-2.md"),
        "{said}"
    );
}

#[tokio::test]
async fn a_quit_while_a_text_waits_for_a_choice_stays_once() {
    // WRITE-34, WRITE-7 (S74-6, C72-1): a waiting backup stopped the write of a text of zendo, which
    // no file holds. The first quit stays and names the file and the question; the second quit
    // leaves, and its exit does not wait for the write that waits for the choice. The time of the
    // exit is a bound of a run: a run over it runs again, with a document of its own.
    let mut run = 0;
    within_three_runs(|| {
        run += 1;
        let name = format!("probe-q-choice-{run}.md");
        async move {
            let (results, mut answers) = unbounded_channel();
            let mut executor = Executor::start_with(disk, Context::default(), results);
            let mut app = test_app::app();
            write_of(&mut app, &executor, &name, "backup\n");
            executor
                .drain(&mut answers, |answer| {
                    step::update(&mut app, answer, clock::now())
                        .into_iter()
                        .for_each(|c| executor.run(c))
                })
                .await;
            quit(&mut app, &executor);
            assert!(!query::quit(&app), "the first quit stays");
            let said = query::status(&app).view().said.unwrap_or_default();
            assert!(
                said.contains(&name) && said.contains("waits for the choice of a version"),
                "{said}"
            );
            quit(&mut app, &executor);
            assert!(query::quit(&app), "the second quit leaves");
            let mut app = Engine::new(app);
            let start = Instant::now();
            let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
            assert!(matches!(exit, Exit::Ends(_)), "{exit:?}");
            over(
                "the exit waited for a write that waits for a choice",
                start.elapsed(),
                Duration::from_secs(2),
            )
        }
    })
    .await;
}

#[tokio::test]
async fn a_way_out_writes_a_save_that_a_move_done_in_its_drain_releases() {
    // FAIL-2, WRITE-7 (B4B-120, B4B-91): the first move ended, and the second ends during the way
    // out: the save that waited for it is written within the limit of the way out, and no words
    // claim a backup. The move and the save share the time limit of the way out: a run over it
    // runs again, in a folder of its own (AGENTS.md, Tests).
    let mut run = 0;
    within_three_runs(|| {
        run += 1;
        let root = test_folder::temp(&format!("zendo-way-out-late-save-{run}"));
        async move {
            let (mut app, mut executor, mut answers) = on_disk(
                &root,
                &[],
                (
                    "a.md",
                    &[("a.md", "b.md"), ("b.md", "c.md")],
                    Some(("c.md", "# A\nmore\n")),
                ),
                false,
            );
            // The answer of the first move: the held move goes to the runtime.
            held_moves_answered(&mut app, &executor, &mut answers, 0).await;
            let mut app = Engine::new(app);
            let mut given = None;
            let start = Instant::now();
            let _ = way_out(
                Err::<(), &str>("no terminal"),
                &mut app,
                &mut executor,
                &mut answers,
                &mut given,
            );
            let took = start.elapsed();
            drop(executor);
            let found = texts(&root, &["a.md", "b.md", "c.md"]);
            let _ = fs::remove_dir_all(&root);
            // Words come only from a run over the limit: it took the limit, and the words name the
            // save that did not end, whose backup stays, or claim no backup.
            if let Some(said) = given {
                assert!(
                    took >= runtime::platform::EXIT_LIMIT,
                    "words within the limit of the way out ({took:?}): {said}"
                );
                assert!(
                    said.contains("zendo ended before the write of") || !said.contains("backup"),
                    "{said}"
                );
                return Err(format!("the limit of the way out ran out: {said}"));
            }
            assert_eq!(found, [None, None, Some("# A\nmore\n".to_string())]);
            Ok(())
        }
    })
    .await;
}

#[test]
fn a_way_out_writes_a_save_that_a_refusal_in_its_drain_sends_back() {
    // FAIL-2, WRITE-7 (B4B-120, B4B-91): `b.md` is there; the first move is refused during the way
    // out: the save that waited goes to the file of the note within the limit, and no words claim
    // a backup.
    let root = test_folder::temp("zendo-way-out-refused-late-save");
    let (app, mut executor, mut answers) = on_disk(
        &root,
        &[("b.md", "other\n")],
        (
            "a.md",
            &[("a.md", "b.md"), ("b.md", "c.md")],
            Some(("c.md", "# A\nmore\n")),
        ),
        false,
    );
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    drop(executor);
    let found = texts(&root, &["a.md", "b.md", "c.md"]);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        found,
        [
            Some("# A\nmore\n".to_string()),
            Some("other\n".to_string()),
            None
        ]
    );
    assert!(
        !given.as_deref().unwrap_or_default().contains("backup"),
        "{given:?}"
    );
}

#[tokio::test]
async fn a_failed_keep_of_each_stopped_text_keeps_the_words_of_the_quit() {
    // WRITE-7, FAIL-6, S74-26 (B4B-121): two texts that waiting backups stopped keep zendo open
    // at the quit; a keep of the second that fails keeps the words of the quit too.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = test_app::app();
    write_of(&mut app, &executor, "p15-bk-1.md", "backup one\n");
    write_of(&mut app, &executor, "p15-bk-2.md", "backup two\n");
    executor
        .drain(&mut answers, |answer| {
            step::update(&mut app, answer, clock::now())
                .into_iter()
                .for_each(|c| executor.run(c))
        })
        .await;
    quit(&mut app, &executor);
    assert!(!query::quit(&app));
    let found = backup::Found::Failed("no room".into());
    drop(step::update(
        &mut app,
        Msg::docs(backup_io::News::Found {
            path: PathBuf::from("/exit/p15-bk-2.md"),
            found,
        }),
        clock::now(),
    ));
    let said = query::status(&app).view().said.unwrap_or_default();
    assert!(
        said.contains("p15-bk-2.md") && said.contains("zendo stays open"),
        "{said}"
    );
}

#[tokio::test]
async fn a_way_out_does_the_moves_that_its_drain_releases() {
    // WRITE-7, FAIL-2 (B4B-141, B4B-140): three chained moves and a save of the last name; the
    // first move ended before the way out. The way out has time left: it does the move that its
    // drain releases, then the save that the answer of that move releases, in a second round.
    // Both rounds share the time limit of the way out: a run over it runs again (AGENTS.md, Tests).
    // Each run has a folder of its own: a late move of a run over the limit lands in its folder.
    let mut run = 0;
    within_three_runs(|| {
        run += 1;
        let root = test_folder::temp(&format!("zendo-way-out-late-moves-{run}"));
        async move {
            let (mut app, mut executor, mut answers) = on_disk(
                &root,
                &[],
                (
                    "a.md",
                    &[("a.md", "b.md"), ("b.md", "c.md"), ("c.md", "d.md")],
                    Some(("d.md", "# A\nmore\n")),
                ),
                false,
            );
            held_moves_answered(&mut app, &executor, &mut answers, 1).await;
            let mut app = Engine::new(app);
            let mut given = None;
            let start = Instant::now();
            let _ = way_out(
                Err::<(), &str>("no terminal"),
                &mut app,
                &mut executor,
                &mut answers,
                &mut given,
            );
            let took = start.elapsed();
            drop(executor);
            let found = texts(&root, &["a.md", "b.md", "c.md", "d.md"]);
            let _ = fs::remove_dir_all(&root);
            if let Some(said) = given {
                assert!(
                    took >= runtime::platform::EXIT_LIMIT,
                    "words within the limit of the way out ({took:?}): {said}"
                );
                return Err(format!("the limit of the way out ran out: {said}"));
            }
            assert_eq!(found, [None, None, None, Some("# A\nmore\n".to_string())]);
            Ok(())
        }
    })
    .await;
}

/// The answers that come, until `left` moves are held: the moves that the answers release go to
/// the runtime.
async fn held_moves_answered(
    app: &mut App,
    executor: &Executor,
    answers: &mut UnboundedReceiver<Msg>,
    left: usize,
) {
    while query::docs(app).moves_waiting(false).len() > left {
        let Ok(Some(answer)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("the answer of a move")
        };
        step::update(app, answer, clock::now())
            .into_iter()
            .for_each(|c| executor.run(c));
    }
}

/// The real disk, but a write of a name with "never" or of a text with "slow", or a move to a
/// name with "never", does not end in the time of a test.
fn real_but_never(command: Cmd, context: &Context) -> Vec<Msg> {
    let never = |path: &Path| path.to_string_lossy().contains("never");
    let slow = matches!(&command, Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { body, .. })) if body.contains("slow"));
    if slow
        || matches!(&command, Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { path, .. })) | Cmd::File(app::FileOp::Move { target: path, .. }) if never(path))
    {
        never_answers();
        return Vec::new();
    }
    perform::perform(command, context)
}

#[tokio::test]
async fn a_way_out_names_a_save_that_its_limit_left_out() {
    // FAIL-2, WRITE-7 (B4B-140): a write that never ends spends the limit; the save that the drain
    // releases then does not go, and the words name it as not saved, with no backup.
    let root = test_folder::temp("zendo-way-out-late-save-no-time");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[],
        (
            "a.md",
            &[("a.md", "b.md"), ("b.md", "c.md")],
            Some(("c.md", "# A\nmore\n")),
        ),
        false,
    );
    held_moves_answered(&mut app, &executor, &mut answers, 0).await;
    let never = root.join("docs/notes/n-never.md");
    let cmds = sent(&mut app, [write_msg(never, "never\n")]);
    cmds.into_iter().for_each(|c| executor.run(c));
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let found = texts(&root, &["c.md"]);
    let _ = fs::remove_dir_all(&root);
    let why = given.unwrap_or_default();
    assert_eq!(found, [Some("# A\n".to_string())], "the save did not go");
    assert!(
        why.contains("c.md is not saved: zendo ended before its write"),
        "{why}"
    );
    assert!(
        why.contains("the write of")
            && why.contains("n-never.md")
            && !why.contains("c.md, ")
            && !why.contains(", c.md"),
        "only the write that runs keeps a backup: {why}"
    );
}

#[tokio::test]
async fn a_way_out_names_a_save_that_a_late_refusal_sends_back() {
    // FAIL-2, WRITE-7 (B4B-140): a move that never ends spends the limit in the lane; then the
    // refusal of the first move sends the save that waited back to the file of the note, with no
    // time left: the save does not go, and the words name it as not saved.
    let root = test_folder::temp("zendo-way-out-late-refusal-no-time");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[("b.md", "other\n")],
        (
            "a.md",
            &[("a.md", "b.md"), ("b.md", "c.md")],
            Some(("c.md", "# A\nmore\n")),
        ),
        false,
    );
    let (y, never) = (
        root.join("docs/notes/y.md"),
        root.join("docs/notes/never.md"),
    );
    let cmds = sent(&mut app, [move_msg(&y, &never)]);
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let _ = fs::remove_dir_all(&root);
    let why = given.unwrap_or_default();
    assert!(
        why.contains("a.md is not saved: zendo ended before its write"),
        "{why}"
    );
}

#[tokio::test]
async fn saves_of_both_names_of_a_moving_note_keep_the_newest_text() {
    // WRITE-1, WRITE-2, S76-27 (B4B-153): while the move of `a.md` to `c.md` runs, a save under the
    // old name and then a save under the new name: the note holds the newest text, and no text is
    // only in a backup. The race showed in 2 of 7 runs: the test repeats it.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-saves-of-both-names-{run}"));
        let (mut app, mut executor, mut answers) =
            on_disk(&root, &[], ("a.md", &[("a.md", "c.md")], None), false);
        let notes = root.join("docs/notes");
        let cmds = sent(
            &mut app,
            [
                write_msg(notes.join("a.md"), "# A\nold name\n"),
                write_msg(notes.join("c.md"), "# A\nnew name\n"),
                quit_msg().into(),
            ],
        );
        cmds.into_iter().for_each(|cmd| executor.run(cmd));
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["a.md", "c.md", "c.md~~", "a.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert_eq!(
            found,
            [None, Some("# A\nnew name\n".to_string()), None, None],
            "run {run}"
        );
    }
}

/// The moves `moves` of names of the notes folder of `root`, asked now and given to the executor.
fn moves_now(app: &mut App, executor: &Executor, root: &Path, moves: &[(&str, &str)]) {
    let at = |name: &str| root.join("docs/notes").join(name);
    let cmds = sent(
        app,
        moves.iter().map(|(old, new)| move_msg(&at(old), &at(new))),
    );
    cmds.into_iter()
        .filter(|cmd| {
            !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
            )
        })
        .for_each(|cmd| executor.run(cmd));
}

#[tokio::test]
async fn a_late_move_that_does_not_end_holds_the_way_out_only_to_its_limit() {
    // WRITE-7 (B4B-150): the drain of a way out releases a move that never ends: the way out waits
    // for it only to the end of its limit, and names it. The limit is a time: a run over it runs
    // again, in a folder of its own.
    let mut run = 0;
    within_three_runs_now(|| {
        run += 1;
        let root = test_folder::temp(&format!("zendo-way-out-late-move-blocked-{run}"));
        let (app, mut executor, mut answers) = on_disk_with(
            real_but_never,
            &root,
            &[],
            (
                "a.md",
                &[("a.md", "b.md"), ("b.md", "never.md")],
                Some(("never.md", "# A\nmore\n")),
            ),
            false,
        );
        let mut app = Engine::new(app);
        let start = Instant::now();
        let mut given = None;
        let _ = way_out(
            Err::<(), &str>("no terminal"),
            &mut app,
            &mut executor,
            &mut answers,
            &mut given,
        );
        let took = start.elapsed();
        executor.give_up();
        drop(executor);
        let _ = fs::remove_dir_all(&root);
        assert!(
            given.as_deref().unwrap_or_default().contains("never.md"),
            "{given:?}"
        );
        over("the way out", took, Duration::from_secs(3))
    });
}

#[tokio::test]
async fn a_way_out_names_a_late_move_that_its_slow_round_left() {
    // WRITE-7, S76-38 (B4B-152, the guard of B4B-41): one round of the drain releases a slow save
    // and the move of `y.md` to `z.md`, which waits for that write until the limit: the move was
    // held before the drain, and the way out names it.
    let root = test_folder::temp("zendo-way-out-slow-round");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[("x.md", "# X\n")],
        (
            "a.md",
            &[("a.md", "a1.md"), ("a1.md", "b.md")],
            Some(("b.md", "# A\nslow\n")),
        ),
        false,
    );
    held_moves_answered(&mut app, &executor, &mut answers, 0).await;
    moves_now(
        &mut app,
        &executor,
        &root,
        &[("x.md", "y.md"), ("y.md", "z.md")],
    );
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let z = root.join("docs/notes/z.md").exists();
    let _ = fs::remove_dir_all(&root);
    assert!(!z, "the move to z.md did not go");
    assert!(
        given.as_deref().unwrap_or_default().contains("y.md to "),
        "{given:?}"
    );
}

#[tokio::test]
async fn a_way_out_names_no_late_move_that_ended() {
    // WRITE-7, FAIL-6, S76-38 (B4B-151): the limit ends in a round of the drain after the move of
    // `p.md` to `q.md` ended: its answer goes to the model, and the way out does not name it.
    let root = test_folder::temp("zendo-way-out-late-move-ended");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[("o.md", "# O\n"), ("x.md", "# X\n")],
        (
            "a.md",
            &[("a.md", "a1.md"), ("a1.md", "b.md")],
            Some(("b.md", "# A\nslow\n")),
        ),
        false,
    );
    moves_now(
        &mut app,
        &executor,
        &root,
        &[("o.md", "p.md"), ("p.md", "q.md")],
    );
    held_moves_answered(&mut app, &executor, &mut answers, 1).await;
    moves_now(
        &mut app,
        &executor,
        &root,
        &[("x.md", "y.md"), ("y.md", "z.md")],
    );
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let q = root.join("docs/notes/q.md").exists();
    let _ = fs::remove_dir_all(&root);
    let why = given.unwrap_or_default();
    assert!(!q || !why.contains("p.md to "), "q.md is there: {why}");
}

/// Saves of names of the notes folder of `root` with their texts, in their order, then the quit
/// when `quit`; the executor has the commands.
fn saves_now(app: &mut App, executor: &Executor, root: &Path, saves: &[(&str, &str)], quit: bool) {
    let at = |name: &str| root.join("docs/notes").join(name);
    let asked = saves.iter().map(|(name, text)| write_msg(at(name), text));
    let cmds = sent(app, asked.chain(quit.then(|| quit_msg().into())));
    cmds.into_iter().for_each(|cmd| executor.run(cmd));
}

/// Twenty rounds on real files: the note `note`, the moves `moves`, the saves `saves` and the quit,
/// then the exit; what the files `names` hold after each round must be `want`, and the exit ends
/// with no words.
async fn rounds(
    name: &str,
    (note, moves): (&str, &[(&str, &str)]),
    saves: &[(&str, &str)],
    names: &[&str],
    want: &[Option<&str>],
) {
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-{name}-{run}"));
        let (mut app, mut executor, mut answers) = on_disk(&root, &[], (note, moves, None), false);
        saves_now(&mut app, &executor, &root, saves, true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, names);
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        let want: Vec<Option<String>> = want.iter().map(|text| text.map(str::to_string)).collect();
        assert_eq!(found, want, "run {run}: {names:?}");
    }
}

#[tokio::test]
async fn a_save_of_the_new_name_in_a_renamed_folder_goes_to_the_new_folder() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-170): the rename of the folder `f` to `g` runs, and a save of
    // `g/a.md`, also after a save of `f/a.md`: the note is `g/a.md`, with the newest text.
    let names = ["f/a.md", "g/a.md", "g/a.md~~"];
    rounds(
        "folder-new-name",
        ("f/a.md", &[("f", "g")]),
        &[("g/a.md", "# A\n2\n")],
        &names,
        &[None, Some("# A\n2\n"), None],
    )
    .await;
    rounds(
        "folder-both-names",
        ("f/a.md", &[("f", "g")]),
        &[("f/a.md", "# A\n1\n"), ("g/a.md", "# A\n2\n")],
        &names,
        &[None, Some("# A\n2\n"), None],
    )
    .await;
}

#[tokio::test]
async fn a_save_of_the_old_name_in_a_renamed_folder_goes_to_the_new_folder() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-171): the rename of the folder `f` to `g` runs, and a save of
    // `f/a.md`: the note is `g/a.md`, with that text, and no `f/a.md` comes back.
    rounds(
        "folder-old-name",
        ("f/a.md", &[("f", "g")]),
        &[("f/a.md", "# A\n2\n")],
        &["f/a.md", "g/a.md", "g/a.md~~"],
        &[None, Some("# A\n2\n"), None],
    )
    .await;
}

#[tokio::test]
async fn a_save_after_a_held_save_goes_after_it() {
    // WRITE-18, FAIL-2, S76-27 (B4B-172): two chained moves, a save of `c.md` that waits for the
    // second, then a save of an earlier name of the note: the note is `c.md` with the newest text,
    // and no text is only in a backup.
    let names = ["a.md", "b.md", "c.md", "c.md~~"];
    let chain: &[(&str, &str)] = &[("a.md", "b.md"), ("b.md", "c.md")];
    rounds(
        "held-then-a",
        ("a.md", chain),
        &[("c.md", "# A\n1\n"), ("a.md", "# A\n2\n")],
        &names,
        &[None, None, Some("# A\n2\n"), None],
    )
    .await;
    rounds(
        "held-then-b",
        ("a.md", chain),
        &[("c.md", "# A\n1\n"), ("b.md", "# A\n2\n")],
        &names,
        &[None, None, Some("# A\n2\n"), None],
    )
    .await;
}

#[test]
fn a_way_out_names_the_saves_behind_a_move_that_never_answers() {
    // FAIL-6, FAIL-2, WRITE-7 (B4B-173): the saves of both names of a note wait in the lane behind
    // a move that never answers: the way out names their texts as not saved, with no words of a
    // backup, which no write made.
    let root = test_folder::temp("zendo-way-out-saves-behind-a-blocked-move");
    let (mut app, mut executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[],
        ("a.md", &[("a.md", "never.md")], None),
        false,
    );
    saves_now(
        &mut app,
        &executor,
        &root,
        &[("a.md", "# A\n1\n"), ("never.md", "# A\n2\n")],
        false,
    );
    let mut app = Engine::new(app);
    let mut given = None;
    let _ = way_out(
        Err::<(), &str>("no terminal"),
        &mut app,
        &mut executor,
        &mut answers,
        &mut given,
    );
    executor.give_up();
    drop(executor);
    let _ = fs::remove_dir_all(&root);
    let why = given.unwrap_or_default();
    assert!(
        why.contains("not saved") && !why.contains("backup"),
        "{why}"
    );
}

/// The answers of the runtime, each given to the core, whose commands go to the executor: until
/// no move and no write of the core and no move of the tree waits for one, then until no command
/// runs and no answer waits.
async fn all_answers(app: &mut App, executor: &Executor, answers: &mut UnboundedReceiver<Msg>) {
    // First the answers that the core waits for: no move that went to the runtime, no write and no
    // move of the tree waits; a late answer of the disk under load is not lost (TIS-3). A move or a
    // write that waits for a choice of the user gets no answer.
    let settled = |app: &App| {
        let tree = query::docs(app).tree_moves_under(Path::new("/")).is_some();
        query::docs(app).moves_waiting(true).len() == query::docs(app).moves_waiting(false).len()
            && query::docs(app).writes_none_run()
            && !tree
    };
    answers_until(app, executor, answers, settled).await;
    // Then the answers that follow them, until no command runs and no answer waits.
    executor
        .drain(answers, |answer| {
            step::update(app, answer, clock::now())
                .into_iter()
                .for_each(|c| executor.run(c))
        })
        .await;
}

/// The answers of the runtime, each given to the core, whose commands go to the executor, until
/// `done` holds, within `WITHIN`: an answer that the disk gives late under load is not lost
/// (TIS-3).
async fn answers_until(
    app: &mut App,
    executor: &Executor,
    answers: &mut UnboundedReceiver<Msg>,
    done: impl Fn(&App) -> bool,
) {
    let end = Instant::now() + WITHIN;
    while !done(app) {
        assert!(
            Instant::now() < end,
            "not within {WITHIN:?}: the answers that the test waits for"
        );
        if let Ok(Some(answer)) = time::timeout(Duration::from_millis(50), answers.recv()).await {
            run(app, executor, answer);
        }
    }
}

#[tokio::test]
async fn a_title_move_during_a_folder_rename_of_the_tree_lands_in_the_new_folder() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-190): the tree asks the rename of the folder `f` to `g`, and
    // before its answer the title of the note `f/a.md` moves it to `f/b.md`; saves of both names,
    // all answers, one more save, and the quit: the note is `g/b.md` with the newest text, `f` is
    // not there, no second file, and no text is only in a backup.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-title-move-in-a-tree-rename-{run}"));
        let (mut app, mut executor, mut answers) =
            on_disk(&root, &[], ("f/a.md", &[], None), false);
        let notes = root.join("docs/notes");
        executor.run(Cmd::File(app::FileOp::Move {
            old: notes.join("f"),
            target: notes.join("g"),
            done: Some("renamed"),
        }));
        moves_now(&mut app, &executor, &root, &[("f/a.md", "f/b.md")]);
        saves_now(
            &mut app,
            &executor,
            &root,
            &[("f/b.md", "# A\n1\n"), ("f/a.md", "# A\n2\n")],
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        saves_now(&mut app, &executor, &root, &[("g/b.md", "# A\n3\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(
            &root,
            &[
                "g/b.md", "g/a.md", "g/b.md~~", "g/a.md~~", "f/a.md", "f/b.md", "f/b.md~~",
            ],
        );
        let f = notes.join("f").exists();
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert_eq!(
            found,
            [
                Some("# A\n3\n".to_string()),
                None,
                None,
                None,
                None,
                None,
                None
            ],
            "run {run}"
        );
        assert!(!f, "run {run}: the folder f came back");
    }
}

/// The words of the end of the exit: of the quit with the limit `limit` when `quit`, else of a way
/// out; the executor gives up what still runs.
async fn words_at_the_end(
    app: &mut Engine,
    mut executor: Executor,
    answers: &mut UnboundedReceiver<Msg>,
    quit: bool,
) -> String {
    let words = if quit {
        let (exit, ..) = exit_now(app, &mut executor, answers, Duration::from_secs(1)).await;
        let Exit::Ends(words) = exit else {
            panic!("the quit stays")
        };
        words
    } else {
        let mut given = None;
        let _ = way_out(
            Err::<(), &str>("no terminal"),
            app,
            &mut executor,
            answers,
            &mut given,
        );
        given
    };
    executor.give_up();
    drop(executor);
    words.unwrap_or_default()
}

#[tokio::test]
async fn the_words_of_the_exit_name_each_held_text_once() {
    // FAIL-6, S76-38 (B4B-191): the move of `a.md` to `never.md` never answers, and the held move
    // of `never.md` to `c.md` waits for it; the saves of three names of the note wait under
    // `c.md`: the words of the quit and of a way out name the text of `c.md` once.
    for quit in [true, false] {
        let root = test_folder::temp(&format!("zendo-held-text-once-{quit}"));
        let (mut app, executor, mut answers) = on_disk_with(
            real_but_never,
            &root,
            &[],
            ("a.md", &[("a.md", "never.md"), ("never.md", "c.md")], None),
            false,
        );
        saves_now(
            &mut app,
            &executor,
            &root,
            &[
                ("a.md", "# A\n1\n"),
                ("c.md", "# A\n2\n"),
                ("never.md", "# A\n3\n"),
            ],
            quit,
        );
        let mut app = Engine::new(app);
        let words = words_at_the_end(&mut app, executor, &mut answers, quit).await;
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            words.matches("is not saved").count(),
            1,
            "quit {quit}: {words}"
        );
        assert!(
            words.contains("c.md is not saved: it waited for the move of"),
            "quit {quit}: {words}"
        );
    }
}

#[tokio::test]
async fn a_quit_names_the_saves_behind_a_move_that_never_answers() {
    // FAIL-6, FAIL-2, WRITE-7 (B4B-173, B4B-192): the saves of both names of a note wait in the
    // lane behind a move that never answers: the words of the normal quit name the text as not
    // saved, with no words of a backup, which no write made.
    let root = test_folder::temp("zendo-quit-saves-behind-a-blocked-move");
    let (mut app, executor, mut answers) = on_disk_with(
        real_but_never,
        &root,
        &[],
        ("a.md", &[("a.md", "never.md")], None),
        false,
    );
    saves_now(
        &mut app,
        &executor,
        &root,
        &[("a.md", "# A\n1\n"), ("never.md", "# A\n2\n")],
        true,
    );
    let mut app = Engine::new(app);
    let words = words_at_the_end(&mut app, executor, &mut answers, true).await;
    let a = root.join("docs/notes/a.md");
    let _ = fs::remove_dir_all(&root);
    assert!(
        words.contains(&format!(
            "the text of {} is not saved: zendo ended before its write",
            a.display()
        )),
        "{words}"
    );
    assert!(!words.contains("backup"), "{words}");
}

#[tokio::test]
async fn a_save_through_a_folder_renamed_back_keeps_the_newest_text() {
    // WRITE-1, FAIL-2, S76-27 (B4B-172, B4B-192): the folder `f` is `g` and its answer came; the
    // rename of `g` back to `f` runs, and saves of both names: the note is `f/a.md` with the
    // newest text, and no text is only in a backup.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-folder-renamed-back-{run}"));
        let (mut app, mut executor, mut answers) =
            on_disk(&root, &[], ("f/a.md", &[("f", "g")], None), false);
        saves_now(&mut app, &executor, &root, &[("g/a.md", "# A\n1\n")], false);
        all_answers(&mut app, &executor, &mut answers).await;
        moves_now(&mut app, &executor, &root, &[("g", "f")]);
        saves_now(
            &mut app,
            &executor,
            &root,
            &[("g/a.md", "# A\n2\n"), ("f/a.md", "# A\n3\n")],
            true,
        );
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["f/a.md", "f/a.md~~", "g/a.md", "g/a.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert_eq!(
            found,
            [Some("# A\n3\n".to_string()), None, None, None],
            "run {run}"
        );
    }
}

#[tokio::test]
async fn a_title_move_there_back_and_there_again_goes_to_the_runtime() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-220): the title moves `a.md` to `b.md`, back to `a.md` and to
    // `b.md` again before the first answer, then saves of `b.md` before and after all answers, and
    // the quit: the note is `b.md` with the newest text, no move waits, and no text is only in a
    // backup.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-title-there-and-back-{run}"));
        let (mut app, mut executor, mut answers) = on_disk(
            &root,
            &[],
            (
                "a.md",
                &[("a.md", "b.md"), ("b.md", "a.md"), ("a.md", "b.md")],
                Some(("b.md", "# A\n1\n")),
            ),
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        let waits = query::docs(&app).moves_wait();
        saves_now(&mut app, &executor, &root, &[("b.md", "# A\n2\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["b.md", "a.md", "b.md~~", "a.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert!(!waits, "run {run}: a move still waits after all answers");
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert_eq!(
            found,
            [Some("# A\n2\n".to_string()), None, None, None],
            "run {run}"
        );
    }
}

/// The tree asks for `op` now; the commands go to the executor.
fn tree_now(app: &mut App, executor: &Executor, op: app::FileOp) {
    let cmds = testing::tree_file(app, op, clock::now());
    cmds.into_iter().for_each(|cmd| executor.run(cmd));
}

/// The rename of the folder `old` of the notes folder of `root` to `new`, as the tree asks it.
fn folder_rename(root: &Path, old: &str, new: &str) -> app::FileOp {
    let notes = root.join("docs/notes");
    app::FileOp::Move {
        old: notes.join(old),
        target: notes.join(new),
        done: Some("renamed"),
    }
}

#[tokio::test]
async fn a_second_rename_of_a_folder_waits_for_the_first() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-222): the tree renames `f` to `g`, and before the answer `f`
    // to `h`; the title moves `f/a.md` to `f/b.md`, with saves of both names, all answers, a save
    // of `g/b.md` and the quit: the second rename waited and did not go, and the note is one file,
    // `g/b.md`, with the newest text.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-second-folder-rename-{run}"));
        let (mut app, mut executor, mut answers) =
            on_disk(&root, &[], ("f/a.md", &[], None), false);
        tree_now(&mut app, &executor, folder_rename(&root, "f", "g"));
        tree_now(&mut app, &executor, folder_rename(&root, "f", "h"));
        let said = query::status(&app).view().said.unwrap_or_default();
        moves_now(&mut app, &executor, &root, &[("f/a.md", "f/b.md")]);
        saves_now(
            &mut app,
            &executor,
            &root,
            &[("f/b.md", "# A\n1\n"), ("f/a.md", "# A\n2\n")],
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        saves_now(&mut app, &executor, &root, &[("g/b.md", "# A\n3\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["g/b.md", "g/b.md~~", "h/b.md", "f/b.md", "f/a.md"]);
        let folders = (
            root.join("docs/notes/f").exists(),
            root.join("docs/notes/h").exists(),
        );
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            found,
            [Some("# A\n3\n".to_string()), None, None, None, None],
            "run {run}"
        );
        assert_eq!(folders, (false, false), "run {run}: no folder f or h");
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert!(
            said.contains("waits"),
            "run {run}: the screen says why: {said}"
        );
    }
}

#[tokio::test]
async fn a_new_file_in_a_folder_that_is_renamed_waits_for_the_rename() {
    // FILES-13, NOTE-35, FAIL-2 (B4B-221): the tree renames `f` to `g`, and before the answer asks
    // a new file `f/n.md`: it waits, and the screen says why; after the answer a new file `g/n.md`
    // goes, the editor holds it, and the quit does not make the folder `f` again.
    for run in 0..20 {
        a_new_file_in_a_renamed_folder(
            &format!("zendo-new-file-in-a-renamed-folder-{run}"),
            perform::perform,
            run,
        )
        .await;
    }
}

#[tokio::test]
async fn a_new_file_in_a_folder_that_is_renamed_waits_for_a_late_rename() {
    // FILES-13, NOTE-35, FAIL-2 (B4B-221), TIS-3: as above on a disk that answers the rename and
    // the new file late, as a loaded machine does.
    a_new_file_in_a_renamed_folder("zendo-new-file-in-a-late-renamed-folder", late_tree_ops, 0)
        .await;
}

/// The commands on real files; the rename of the tree and a new file answer 400 ms late.
fn late_tree_ops(command: Cmd, context: &Context) -> Vec<Msg> {
    use crate::core::app::FileOp;
    if matches!(
        &command,
        Cmd::File(FileOp::Move { done: Some(_), .. } | FileOp::Make { .. })
    ) {
        thread::sleep(Duration::from_millis(400));
    }
    perform::perform(command, context)
}

/// The tree renames `f` to `g` in the folder `name` with the commands done by `perform`, a new
/// file `f/n.md` waits for the rename, and a new file `g/n.md` goes after its answer (B4B-221).
async fn a_new_file_in_a_renamed_folder(name: &str, perform: Perform<Router>, run: usize) {
    let root = test_folder::temp(name);
    let (mut app, mut executor, mut answers) =
        on_disk_with(perform, &root, &[], ("f/a.md", &[], None), false);
    let notes = root.join("docs/notes");
    let make = |name: &str| app::FileOp::Make {
        path: notes.join(name),
        title: Some("N".into()),
        template: None,
    };
    tree_now(&mut app, &executor, folder_rename(&root, "f", "g"));
    tree_now(&mut app, &executor, make("f/n.md"));
    let said = query::status(&app).view().said.unwrap_or_default();
    all_answers(&mut app, &executor, &mut answers).await;
    tree_now(&mut app, &executor, make("g/n.md"));
    // The answer of the new file opens it in the editor.
    answers_until(&mut app, &executor, &mut answers, |app| {
        query::docs(app).edit_path() == Some(&notes.join("g/n.md"))
    })
    .await;
    all_answers(&mut app, &executor, &mut answers).await;
    let open = query::docs(&app).edit_path().cloned();
    saves_now(&mut app, &executor, &root, &[], true);
    let mut app = Engine::new(app);
    let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
    drop(executor);
    let files = (notes.join("g/n.md").is_file(), notes.join("f").exists());
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        files,
        (true, false),
        "run {run}: g/n.md is there, and no folder f"
    );
    assert_eq!(open, Some(notes.join("g/n.md")), "run {run}");
    assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
    assert!(
        said.contains("waits"),
        "run {run}: the screen says why: {said}"
    );
}

#[tokio::test]
async fn a_note_moved_into_a_folder_stays_in_the_library() {
    // WRITE-1, FAIL-2, FILES-40 (B4B-224): the move of `a.md` to `f/a.md`, saves of both names, all
    // answers, a load of the notes folder, which reads only its top, a save of `f/a.md` and the
    // quit: the library kept the note, and `f/a.md` holds the newest text, with no backup.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-moved-into-a-folder-{run}"));
        let (mut app, mut executor, mut answers) = on_disk(
            &root,
            &[("f/other.md", "# O\n")],
            ("a.md", &[("a.md", "f/a.md")], None),
            false,
        );
        saves_now(
            &mut app,
            &executor,
            &root,
            &[("f/a.md", "# A\n1\n"), ("a.md", "# A\n2\n")],
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        let cmds = sent(&mut app, [reload_msg()]);
        cmds.into_iter().for_each(|cmd| executor.run(cmd));
        all_answers(&mut app, &executor, &mut answers).await;
        let kept = query::docs(&app)
            .body_of(&root.join("docs/notes/f/a.md"))
            .map(str::to_string);
        saves_now(&mut app, &executor, &root, &[("f/a.md", "# A\n3\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["f/a.md", "f/a.md~~", "a.md", "a.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            kept.as_deref(),
            Some("# A\n2\n"),
            "run {run}: the library keeps the note"
        );
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
        assert_eq!(
            found,
            [Some("# A\n3\n".to_string()), None, None, None],
            "run {run}"
        );
    }
}

#[tokio::test]
async fn four_title_moves_end_at_the_last_name() {
    // FLOAT-20, FILES-13 (B4B-242): the title moves `a.md` to `b.md`, back, there and back again
    // before the first answer, with a save, all answers, a save and the quit: each move went after
    // the one before it, none was refused, and the note is `a.md` with the newest text.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-four-title-moves-{run}"));
        let moves = [
            ("a.md", "b.md"),
            ("b.md", "a.md"),
            ("a.md", "b.md"),
            ("b.md", "a.md"),
        ];
        let (mut app, mut executor, mut answers) = on_disk(
            &root,
            &[],
            ("a.md", &moves, Some(("a.md", "# A\n1\n"))),
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        let said = query::status(&app).view().said.unwrap_or_default();
        let waits = query::docs(&app).moves_wait();
        saves_now(&mut app, &executor, &root, &[("a.md", "# A\n2\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["a.md", "b.md", "a.md~~", "b.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            found,
            [Some("# A\n2\n".to_string()), None, None, None],
            "run {run}"
        );
        assert!(!said.contains("exists") && !waits, "run {run}: {said}");
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
    }
}

#[tokio::test]
async fn a_note_in_a_renamed_folder_stays_in_the_library() {
    // WRITE-1, FAIL-2, FILES-40 (B4B-224, B4B-244): the tree moves `a.md` into the folder `f`, a
    // save, a load of the notes folder, the rename of `f` to `g` from the tree, and a load again:
    // the library keeps `g/a.md` with its text, and its next save has no backup.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-note-in-a-renamed-folder-{run}"));
        let (mut app, mut executor, mut answers) = on_disk(
            &root,
            &[("f/other.md", "# O\n")],
            ("a.md", &[], None),
            false,
        );
        let notes = root.join("docs/notes");
        let load = |app: &mut App, executor: &Executor| {
            sent(app, [reload_msg()])
                .into_iter()
                .for_each(|cmd| executor.run(cmd))
        };
        tree_now(
            &mut app,
            &executor,
            app::FileOp::Move {
                old: notes.join("a.md"),
                target: notes.join("f/a.md"),
                done: Some("moved"),
            },
        );
        all_answers(&mut app, &executor, &mut answers).await;
        saves_now(&mut app, &executor, &root, &[("f/a.md", "# A\n1\n")], false);
        load(&mut app, &executor);
        all_answers(&mut app, &executor, &mut answers).await;
        tree_now(&mut app, &executor, folder_rename(&root, "f", "g"));
        all_answers(&mut app, &executor, &mut answers).await;
        load(&mut app, &executor);
        all_answers(&mut app, &executor, &mut answers).await;
        let kept = query::docs(&app)
            .body_of(&notes.join("g/a.md"))
            .map(str::to_string);
        saves_now(&mut app, &executor, &root, &[("g/a.md", "# A\n2\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["g/a.md", "g/a.md~~", "f/a.md", "a.md"]);
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            kept.as_deref(),
            Some("# A\n1\n"),
            "run {run}: the library keeps the note"
        );
        assert_eq!(
            found,
            [Some("# A\n2\n".to_string()), None, None, None],
            "run {run}"
        );
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
    }
}

#[tokio::test]
async fn a_refused_title_move_takes_back_each_move_after_it() {
    // FILES-13, WRITE-1, FAIL-2 (B4B-260): `b.md` is another file; the title moves `a.md` to
    // `b.md`, back, there and back again before the first answer: the first is refused, and each
    // held move after it goes back with it, so nothing waits, the saves after it reach `a.md`, and
    // `b.md` keeps its text.
    for run in 0..20 {
        let root = test_folder::temp(&format!("zendo-refused-four-title-moves-{run}"));
        let moves = [
            ("a.md", "b.md"),
            ("b.md", "a.md"),
            ("a.md", "b.md"),
            ("b.md", "a.md"),
        ];
        let (mut app, mut executor, mut answers) = on_disk(
            &root,
            &[("b.md", "other\n")],
            ("a.md", &moves, Some(("a.md", "# A\n1\n"))),
            false,
        );
        all_answers(&mut app, &executor, &mut answers).await;
        let said = query::status(&app).view().said.unwrap_or_default();
        let waits = query::docs(&app).moves_wait();
        saves_now(&mut app, &executor, &root, &[("a.md", "# A\n2\n")], false);
        all_answers(&mut app, &executor, &mut answers).await;
        saves_now(&mut app, &executor, &root, &[("a.md", "# A\n3\n")], true);
        let mut app = Engine::new(app);
        let exit = exit_settled(&mut app, &mut executor, &mut answers).await;
        drop(executor);
        let found = texts(&root, &["a.md", "b.md", "a.md~~", "b.md~~"]);
        let _ = fs::remove_dir_all(&root);
        assert!(!waits, "run {run}: a move still waits");
        assert_eq!(
            found,
            [
                Some("# A\n3\n".to_string()),
                Some("other\n".to_string()),
                None,
                None
            ],
            "run {run}"
        );
        assert!(
            said.contains("exists"),
            "run {run}: the screen says why: {said}"
        );
        assert!(matches!(exit, Exit::Ends(None)), "run {run}: {exit:?}");
    }
}

/// The answers of the executor go to `app` until `done` holds, at most `WITHIN`.
async fn engine_until(
    app: &mut Engine,
    executor: &Executor,
    answers: &mut UnboundedReceiver<Msg>,
    what: &str,
    done: impl Fn(&Engine) -> bool,
) {
    while !done(app) {
        let Ok(Some(msg)) = time::timeout(WITHIN, answers.recv()).await else {
            panic!("not within {WITHIN:?}: {what}")
        };
        run(app, executor, msg);
    }
}

#[tokio::test]
async fn a_forced_close_after_a_failed_write_claims_no_backup() {
    // WRITE-44, WRITE-54, FAIL-6, FAIL-7: the text of the float fails to save at the quit; try again fails
    // too; back, and a quit again that fails; the force close names the text as not saved, and no
    // words claim a write that zendo cut off with its backup.
    use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    let (mut app, mut executor, mut answers) = typed("fails");
    let key = |app: &mut Engine, executor: &Executor, code| {
        run(
            app,
            executor,
            Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        );
    };
    let failed = |app: &Engine| query::quit_window(app).is_some_and(|w| w.failed > 0);
    let settled = |app: &Engine| failed(app) && !query::docs(app).writes_failed().is_empty();
    quit(&mut app, &executor);
    engine_until(&mut app, &executor, &mut answers, "the window", settled).await;
    key(&mut app, &executor, KeyCode::Char('r'));
    engine_until(
        &mut app,
        &executor,
        &mut answers,
        "the window again",
        settled,
    )
    .await;
    key(&mut app, &executor, KeyCode::Esc);
    assert!(!query::quit(&app), "back ends the quit");
    quit(&mut app, &executor);
    engine_until(
        &mut app,
        &executor,
        &mut answers,
        "the window again",
        settled,
    )
    .await;
    give_up(&mut app);
    let exit = exit_until(
        &mut app,
        &mut executor,
        &mut answers,
        told_to,
        &mut String::new(),
    )
    .await;
    let Exit::Ends(words) = exit else {
        panic!("the force close ends zendo: {exit:?}")
    };
    let words = words.unwrap_or_default();
    assert!(!words.contains("ended before"), "{words}");
    let after = query::exit_words(&app).unwrap_or_default();
    assert!(after.contains("is not saved"), "{after}");
}

#[tokio::test]
async fn no_autosave_starts_while_the_quit_waits() {
    // WRITE-7, WRITE-45: the quit saved the text, and no key edits it while the quit waits: the
    // autosave starts no write then, also after the pause of the autosave; only try again writes
    // the text again.
    let (mut app, executor, mut answers) = typed("fails");
    quit(&mut app, &executor);
    let failed = |app: &Engine| {
        query::quit_window(app).is_some_and(|w| w.failed > 0)
            && !query::docs(app).writes_failed().is_empty()
    };
    engine_until(&mut app, &executor, &mut answers, "the window", failed).await;
    let at = clock::at(query::now(&app).instant + Duration::from_secs(3));
    let cmds = app.update(Msg::Tick, at);
    let writes = cmds
        .iter()
        .filter(|cmd| {
            matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Writes(writes_io::Cmd::Write { .. }))
            )
        })
        .count();
    assert_eq!(writes, 0, "no autosave while the quit waits: {cmds:?}");
}
