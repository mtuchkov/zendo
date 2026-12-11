//! Scenarios of the loop of the program with fake services that record each call: what the loop
//! gives to `update`, what the core asks for, and what the services do (MSG-1, MSG-2, CORE-3,
//! ASYNC-1, ASYNC-2). Each loop writes the frame of the mouse of the process: the tests are serial
//! with the other tests of the loop.
use super::tests::{Flushes, Odd, key_of, quit_key, two_notes};
use super::*;
use crate::core::app::Cmd;
use crate::runtime::frames::Hold;
use crate::runtime::perform::Context;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// What the loop did while a test records.
pub(super) enum Did {
    /// One `update`: the kind and the text of its message, and the state of the model before and
    /// after it.
    Update { kind: &'static str, msg: String, before: Vec<String>, after: Vec<String> },
    /// The commands of a step of the core, as they leave the core: of `update`, of the start, of
    /// the steps of the quit, and the first commands that the test gave.
    Asked(Vec<String>),
    /// The subscriptions of the core that went to the sources.
    Subs(Vec<String>),
}

/// The record of the loop that runs in this process, while a test records.
static RECORD: Mutex<Option<Vec<Did>>> = Mutex::new(None);

/// The calls of the fake services, and the answers that they gave with their times, in this
/// process.
static CALLS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ANSWERS: Mutex<Vec<(Instant, String)>> = Mutex::new(Vec::new());

/// The time at which the fake delete of a file ended.
static DELETED: Mutex<Option<Instant>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A test records what the loop does.
pub(super) fn recording() -> bool {
    lock(&RECORD).is_some()
}

/// One more step of the loop in the record, while a test records.
pub(super) fn record(did: impl FnOnce() -> Did) {
    if let Some(record) = lock(&RECORD).as_mut() {
        record.push(did());
    }
}

/// The commands as text.
fn texts(commands: &[Cmd]) -> Vec<String> {
    commands.iter().map(|command| format!("{command:?}")).collect()
}

/// `update` ran; `seen` is its message and the state before it, while a test records.
pub(super) fn updated(app: &App, seen: Option<(String, Vec<String>)>, kind: &'static str) {
    if let Some((msg, before)) = seen {
        record(|| Did::Update { kind, msg, before, after: state_of(app) });
    }
}

/// A step of the core outside `update` returned `commands`.
pub(super) fn asked(commands: &[Cmd]) {
    record(|| Did::Asked(texts(commands)));
}

/// What the check "only `update` changes the model" compares: the screen of the model at its
/// size and its time, with no cache, and the parts of the model that a screen may not show: the
/// focus, the overlays, the saved state, the size and the quit.
pub(super) fn state_of(app: &App) -> Vec<String> {
    let (width, height) = (app.screen.width.max(1), app.screen.height.max(1));
    let mut terminal = ratatui::Terminal::new(TestBackend::new(width, height)).expect("a terminal");
    terminal.draw(|f| drop(crate::core::app::fit::draw(app, f, app.now, crate::text::decor::Decor::none()))).expect("a draw");
    let mut state: Vec<String> = terminal.backend().buffer().content().chunks(usize::from(width)).map(|row| row.iter().map(|cell| cell.symbol()).collect()).collect();
    state.extend([format!("{:?} {:?}", app.focus, app.overlays), app.state.text(), format!("{:?} quit {}", app.screen, app.quit)]);
    state
}

/// The commands that the core returned.
fn asked_of(did: &[Did]) -> Vec<&String> {
    did.iter().filter_map(|did| if let Did::Asked(commands) = did { Some(commands) } else { None }).flatten().collect()
}

/// The loop of `app` with `begin` on a terminal of 80 × 24 whose frames go to `flushes`, while
/// `script` sends the inputs; the quit key after it ends the loop. What the loop did, and what the
/// script saw.
async fn recorded<T: Send + 'static>(app: &mut App, start: &mut Start, (begin, flushes): (Begin, &Flushes), script: impl FnOnce(&mpsc::UnboundedSender<Input>) -> T + Send + 'static) -> (Vec<Did>, T) {
    // The first commands that the test gave are of the core: they are in the record before the
    // loop starts.
    *lock(&RECORD) = Some(vec![Did::Asked(texts(&start.first))]);
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    // The quit goes also after a script that failed, so that the loop ends.
    let seen = std::thread::spawn(move || {
        let seen = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| script(&keys_tx)));
        let _ = keys_tx.send(quit_key());
        seen.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    });
    let terminal = ratatui::Terminal::new(Odd(TestBackend::new(80, 24), Duration::ZERO, false, std::sync::Arc::clone(flushes))).expect("a terminal");
    let run = run_on((terminal, std::io::sink(), Hold::EachFrame), app, &mut keys, start, begin);
    let ended = tokio::time::timeout(Duration::from_secs(30), run).await.expect("the loop ends");
    let did = lock(&RECORD).take().unwrap_or_default();
    assert!(ended.is_ok(), "{ended:?}");
    (did, tokio::task::spawn_blocking(move || seen.join().expect("the script")).await.expect("the script"))
}

/// The messages that `update` got: their kinds and their texts.
fn updates(did: &[Did]) -> Vec<(&'static str, &str)> {
    did.iter().filter_map(|did| if let Did::Update { kind, msg, .. } = did { Some((*kind, msg.as_str())) } else { None }).collect()
}

/// A fake disk: the load of the notes gives no note, a write ends; each other command gives
/// nothing. Each call and each answer is recorded.
fn answers(command: Cmd, _: &Context) -> Vec<Msg> {
    lock(&CALLS).push(format!("{command:?}"));
    let answers = match command {
        Cmd::LoadNotes { ticket, .. } => vec![Msg::NotesLoaded { ticket, notes: Vec::new(), gone: Vec::new(), busy: Vec::new() }],
        Cmd::Write { file, .. } => vec![Msg::Wrote { file, failure: None }],
        _ => Vec::new(),
    };
    lock(&ANSWERS).extend(answers.iter().map(|msg| (Instant::now(), format!("{msg:?}"))));
    answers
}

/// The look at the disk of a test: the facts never change, so the source tells them once.
fn look(look: &crate::docs::disk::Look) -> crate::docs::disk::Seen {
    lock(&CALLS).push(format!("look {look:?}"));
    crate::docs::disk::Seen::default()
}

/// The walk of the find panel of a test: it finds no file.
fn walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    lock(&CALLS).push(format!("walk {roots:?}"));
    Vec::new()
}

/// The executor of a test with the fake services that record.
fn recording_services(_: &App, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start_with(answers, Context::default(), results);
    executor.slow_services(look, walk);
    executor
}

/// The start of the program with the fake services that record (A12R-20).
fn begin_recorded(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    super::start::begin_with(app, start, results, recording_services)
}

/// An input event, read now.
fn input(event: Event) -> Input {
    Input { event, read: Instant::now() }
}

/// The start of a model that loads its notes.
fn loading(mut app: App) -> (App, Start) {
    let ((), first) = crate::core::app::step::run(&mut app, crate::core::app::files::reload);
    (app, Start { first, ..Start::default() })
}

// MSG-1, MSG-2: each event from outside the core becomes one message, and each goes into
// `update`: a key, a paste, a click, a resize, the answer of the load of the notes, the facts of
// the source of the disk and the timer of the burst each give one message, and no input gives
// another. The model changes only in `update`: its state after each `update` (its screen at its
// size, its focus, its overlays, its saved state) is its state before the next one.
#[tokio::test]
#[serial_test::serial(shown)]
async fn each_event_becomes_one_message() {
    lock(&CALLS).clear();
    // The question of the music at the first start was answered: the inputs go to the panes.
    let mut app = crate::core::app::new::tests::app();
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Answer(false)));
    let (mut app, mut start) = loading(app);
    let (did, ()) = recorded(&mut app, &mut start, (begin_recorded, &Flushes::default()), |keys| {
        // The start settled: the notes and the facts of the disk came, and the timer after them.
        assert!(recorded_until(|got| got.iter().position(|(kind, _)| *kind == "DiskSeen").is_some_and(|seen| got[seen..].iter().any(|(kind, _)| *kind == "Tick"))), "the start settles");
        let click = MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: 7, row: 5, modifiers: KeyModifiers::NONE };
        let events = [key_of(KeyCode::Char('j'), KeyModifiers::NONE), input(Event::Paste("a pasted text".into())), input(Event::Mouse(click)), input(Event::Resize(100, 30))];
        events.into_iter().for_each(|event| drop(keys.send(event)));
        // The timer after the burst came, and the time of a second one passed.
        assert!(recorded_until(|got| got.iter().position(|(_, msg)| msg.contains("width: 100")).is_some_and(|last| got[last..].iter().any(|(kind, _)| *kind == "Tick"))), "the timer after the burst");
        std::thread::sleep(crate::core::app::wake::SETTLE_EVERY * 2);
    })
    .await;
    let updates = updates(&did);
    let states: Vec<(&Vec<String>, &Vec<String>)> = did.iter().filter_map(|did| if let Did::Update { before, after, .. } = did { Some((before, after)) } else { None }).collect();
    for (i, pair) in states.windows(2).enumerate() {
        assert_eq!(pair[0].1, pair[1].0, "the model changed between `update` {i} ({}) and the next one ({})", updates[i].1, updates[i + 1].1);
    }
    // The inputs of the terminal: the size at the start, the four events, and the quit key.
    let inputs: Vec<&str> = updates.iter().filter(|(kind, _)| ["Key", "Paste", "Pointer", "Resize", "Focus"].contains(kind)).map(|(_, msg)| *msg).collect();
    assert_eq!(inputs.len(), 6, "one message for each input, and no other: {inputs:#?}");
    let one = |what: &str, want: &dyn Fn(&str, &str) -> bool| assert_eq!(updates.iter().filter(|(kind, msg)| want(kind, msg)).count(), 1, "one message of {what}: {updates:#?}");
    one("the key", &|kind, msg| kind == "Key" && msg.contains("Char('j')"));
    one("the paste", &|kind, msg| kind == "Paste" && msg.contains("a pasted text"));
    one("the click", &|kind, msg| kind == "Pointer" && msg.contains("Down(Left)") && msg.contains("target: Pane(Note), x: 7, y: 3"));
    one("the resize", &|_, msg| msg.contains("Resize { width: 100, height: 30 }"));
    one("the answer of the load", &|kind, _| kind == "NotesLoaded");
    let looks = asked_of(&did).iter().filter(|cmd| cmd.starts_with("LookAtDisk")).count();
    assert_eq!(updates.iter().filter(|(kind, _)| *kind == "DiskSeen").count(), 1 + looks, "the source tells its facts once, and each look of the core once: {updates:#?}");
    // One timer after the last input of the burst. On a loaded machine the loop can take the
    // inputs in two cycles, with the timer of the first part between them, but never a timer
    // inside one cycle.
    let burst = updates.iter().position(|(_, msg)| msg.contains("a pasted text")).expect("the paste");
    let last = updates.iter().position(|(_, msg)| msg.contains("Resize { width: 100")).expect("the resize");
    let (inside, after) = (&updates[burst..last], &updates[last..]);
    let ticks = |part: &[(&str, &str)]| part.iter().filter(|(kind, _)| *kind == "Tick").count();
    let cycles = 1 + inside.iter().filter(|(kind, _)| *kind == "Frame").count().min(1);
    assert!(ticks(after) == 1 && ticks(inside) < cycles, "one timer after the burst: {updates:#?}");
}

/// True when the `update` calls of the record, their kinds and texts, make `done` hold within
/// 10 s: a script waits for the loop, also on a loaded machine.
fn recorded_until(done: impl Fn(&[(&'static str, String)]) -> bool) -> bool {
    let got = || -> Vec<(&'static str, String)> { lock(&RECORD).iter().flatten().filter_map(|did| if let Did::Update { kind, msg, .. } = did { Some((*kind, msg.clone())) } else { None }).collect() };
    // A bound of wall time, not a pause: the loop ends as soon as `done` holds. Under a heavy load
    // of the machine the start can take more than 10 s, so the bound is generous.
    let until = Instant::now() + Duration::from_secs(60);
    while !done(&got()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    done(&got())
}

/// A model with the chat open, which has the keys; the question of the music at the first start
/// was answered.
fn chat() -> App {
    let mut app = crate::core::app::new::tests::app();
    let ((), _) = crate::core::app::step::run(&mut app, crate::core::app::chat::toggle_chat);
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Answer(false)));
    app.focus = crate::core::app::Focus::Claude;
    app
}

/// The executor of a test whose fake agent sent 50 parts of a text before the loop takes its
/// first message.
fn begin_burst(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let key = crate::core::app::info::key(app);
    (0..50).for_each(|i| drop(results.send(Msg::Agent(crate::agent::Event::Text { key: key.clone(), text: format!("w{i:02} ") }))));
    begin_recorded(app, start, results)
}

// ASYNC-2: 50 parts of a text that the agent sent before the loop takes the next message go to
// `update`, all of them, and then the loop draws one frame: no frame comes between them, and the
// terminal gets no frame with a part of the text only.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_burst_of_messages_gives_one_frame() {
    let mut app = chat();
    let mut start = Start::default();
    let flushes = Flushes::default();
    let (did, ()) = recorded(&mut app, &mut start, (begin_burst, &flushes), |_| std::thread::sleep(Duration::from_millis(500))).await;
    let updates = updates(&did);
    let parts: Vec<usize> = updates.iter().enumerate().filter(|(_, (kind, _))| *kind == "Agent").map(|(i, _)| i).collect();
    assert_eq!(parts.len(), 50, "{updates:#?}");
    let (first, last) = (parts[0], parts[49]);
    assert!(updates[first..=last].iter().all(|(kind, _)| *kind == "Agent"), "no frame between the parts: {updates:#?}");
    assert!(updates[last..].iter().any(|(kind, _)| *kind == "Frame"), "a frame after the parts: {updates:#?}");
    let flushes = lock(&flushes);
    assert!(flushes.iter().any(|(_, text, ..)| text.contains("w00") && text.contains("w49")), "a frame shows the whole text");
    assert!(flushes.iter().all(|(_, text, ..)| !text.contains("w00") || text.contains("w49")), "no frame shows a part of the text only");
}

// CORE-3: the runtime makes no decision of its own. With fake services that record each call, a
// scenario of keys, answers and events calls a service only for a command or a subscription that
// the core returned, each command once, and each answer of a service comes to the core.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_runtime_does_only_what_the_core_asks() {
    lock(&CALLS).clear();
    lock(&ANSWERS).clear();
    let (mut app, mut start) = loading(two_notes());
    let (did, quit) = recorded(&mut app, &mut start, (begin_recorded, &Flushes::default()), |keys| {
        let plain = |code| key_of(code, KeyModifiers::NONE);
        for event in [plain(KeyCode::Char('/')), plain(KeyCode::Char('b')), plain(KeyCode::Esc), plain(KeyCode::Char('j')), input(Event::Paste("text".into()))] {
            std::thread::sleep(Duration::from_millis(150));
            let _ = keys.send(event);
        }
        std::thread::sleep(Duration::from_millis(1500));
        Instant::now()
    })
    .await;
    let asked = asked_of(&did);
    let subs: Vec<&String> = did.iter().filter_map(|did| if let Did::Subs(subs) = did { Some(subs) } else { None }).flatten().collect();
    let calls = lock(&CALLS).clone();
    assert!(calls.iter().any(|call| call.starts_with("look ")) && calls.iter().any(|call| call.starts_with("LoadNotes")), "{calls:#?}");
    let mut left = asked.clone();
    for call in &calls {
        if let Some(look) = call.strip_prefix("look ") {
            assert!(subs.iter().any(|sub| **sub == format!("Disk({look})")) || asked.iter().any(|cmd| **cmd == format!("LookAtDisk({look})")), "a look that no subscription asked for: {look}");
        } else if let Some(roots) = call.strip_prefix("walk ") {
            assert!(asked.iter().any(|cmd| **cmd == format!("Find(Walk({roots}))")), "a walk that no command asked for: {roots}");
        } else {
            let i = left.iter().position(|cmd| *cmd == call).unwrap_or_else(|| panic!("a call that no command asked for: {call}\n{asked:#?}"));
            left.remove(i);
        }
    }
    let mut messages: Vec<&str> = updates(&did).into_iter().map(|(_, msg)| msg).collect();
    // An answer after the quit can come when the program has ended: it has no reader then.
    let answers: Vec<String> = lock(&ANSWERS).iter().filter(|(at, _)| *at < quit).map(|(_, answer)| answer.clone()).collect();
    assert!(!answers.is_empty());
    for answer in &answers {
        let i = messages.iter().position(|msg| msg == answer).unwrap_or_else(|| panic!("an answer that did not come to the core: {answer}"));
        messages.remove(i);
    }
}

/// A disk whose delete of a file takes 1.5 seconds; each other command gives nothing.
fn slow_delete(command: Cmd, _: &Context) -> Vec<Msg> {
    let Cmd::File(op @ crate::core::app::FileOp::Delete { .. }) = command else { return Vec::new() };
    std::thread::sleep(Duration::from_millis(1500));
    *lock(&DELETED) = Some(Instant::now());
    vec![Msg::FileDone { op, result: Ok(None) }]
}

/// The start of the program with a disk whose delete of a file is slow; the tree scans the disk.
fn begin_slow_delete(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    super::start::begin_with(app, start, results, |app, results| Executor::start_with(slow_delete, Context::new(app.cfg.root.clone()), results))
}

/// The background of the row of `name` on the screen `buffer`, in the second cell after the name:
/// the cursor of the tree colors its whole row.
fn background(buffer: &ratatui::buffer::Buffer, name: &str) -> Option<ratatui::style::Color> {
    let width = usize::from(buffer.area.width);
    let cells = buffer.content();
    let n = name.chars().count();
    let at = (0..cells.len().saturating_sub(n)).find(|&i| i % width + n <= width && name.chars().zip(&cells[i..i + n]).all(|(c, cell)| cell.symbol() == c.to_string()))?;
    cells.get(at + n + 1).filter(|_| (at + n + 1) % width > at % width).map(|cell| cell.bg)
}

// ASYNC-1: the loop never waits for a command. The user confirms the delete of a file, whose
// answer the fake disk holds, and moves the cursor of the tree two rows down: the screen shows the
// cursor on its new row while the delete still runs.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_key_is_handled_while_a_command_runs() {
    let root = crate::runtime::test_folder::temp("zendo-loop-slow-delete");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).expect("the folder");
    ["alpha.md", "bravo.md", "charlie.md"].iter().for_each(|name| std::fs::write(root.join("docs").join(name), "# note\n").expect("a file"));
    *lock(&DELETED) = None;
    let mut app = crate::core::app::new::tests::app();
    (app.cfg.root, app.cfg.notes_dir, app.state.tree) = (root.clone(), root.join("docs"), true);
    let ((), first) = crate::core::app::step::run(&mut app, crate::core::app::info::scan_tree);
    let ((), _) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Answer(false)));
    app.focus = crate::core::app::Focus::Tree;
    let mut start = Start { first, ..Start::default() };
    let flushes = Flushes::default();
    let shown = std::sync::Arc::clone(&flushes);
    let (_, (selected, sent)) = recorded(&mut app, &mut start, (begin_slow_delete, &flushes), move |keys| {
        let until = Instant::now() + Duration::from_secs(5);
        // The first frame that shows `name`, within the time of the test.
        let frame_with = |name: &str| {
            let found = || lock(&shown).iter().find(|(_, text, ..)| text.contains(name)).map(|(.., buffer)| buffer.clone());
            while found().is_none() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(20));
            }
            found()
        };
        frame_with("docs/").expect("the tree");
        let _ = keys.send(key_of(KeyCode::Char('='), KeyModifiers::NONE));
        // The cursor is on the folder: its background is the one of the cursor.
        // The tree shows the names of the notes with no `.md`.
        let open = frame_with("charlie").expect("the open folder");
        let selected = background(&open, "] docs/").filter(|bg| background(&open, "charlie") != Some(*bg)).expect("the cursor on the folder");
        for code in [KeyCode::Down, KeyCode::Delete, KeyCode::Char('y'), KeyCode::Down, KeyCode::Down] {
            std::thread::sleep(Duration::from_millis(100));
            let _ = keys.send(key_of(code, KeyModifiers::NONE));
        }
        let sent = Instant::now();
        while lock(&DELETED).is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        (selected, sent)
    })
    .await;
    let _ = std::fs::remove_dir_all(&root);
    let deleted = lock(&DELETED).expect("the delete ended");
    assert!(sent < deleted, "the keys came while the delete ran");
    let flushes = lock(&flushes);
    let moved = flushes.iter().any(|(at, .., buffer)| sent < *at && *at < deleted && background(buffer, "charlie") == Some(selected));
    assert!(moved, "a frame shows the cursor on charlie before the delete ended");
}
