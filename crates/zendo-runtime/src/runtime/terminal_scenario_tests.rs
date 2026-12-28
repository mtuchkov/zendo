//! Scenarios of the loop of the program with fake services that record each call: what the loop
//! gives to `update`, what the core asks for, and what the services do (MSG-1, MSG-2, CORE-3,
//! ASYNC-1, ASYNC-2). Each loop writes the frame of the mouse of the process: the tests are serial
//! with the other tests of the loop.
use super::tests::{
    ENDS_WITHIN, Flushes, Odd, Takes, WITHIN, begin_never, forget_the_waits, frame_after, key_of,
    music_answered, plays_nothing, quit_key, reload_msg, sent, two_notes, wait_until,
    wait_until_telling, waited_at_step, waits_settled, waits_so_far, waits_with_no_timer,
};
use super::{Begin, Executor, Input, Msg, Start, mpsc, run_on};
use crate::core::app::query;
use crate::core::app::{Cmd, Config, FileOp, Focus, PointerMsg, info};
use crate::core::docs::PlainMsg;
use crate::core::shared::agent;
use crate::core::shared::disk::{Look, Seen};
use crate::core::shared::library_io;
use crate::core::shared::state::State;
use crate::core::ui;
use crate::core::{agent as core_agent, docs};
use crate::runtime::Engine;
use crate::runtime::executor_hooks::{self, HeldLooks};
use crate::runtime::perform::Context;
use crate::runtime::platform::frames::Hold;
use crate::runtime::platform::testing::Watch;
use crate::runtime::platform::tree_watch;
use crate::runtime::test_app;
use crate::text::decor::Decor;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::style::Color;
use std::any::Any;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, mpsc as sync_mpsc};
use std::time::{Duration, Instant};
use std::{fs, io, mem, panic, thread};
use tokio::{task, time};
use zendo_test_support::test_folder;

/// What the loop did while a test records.
pub(in crate::runtime) enum Did {
    /// One `update`: the kind and the text of its message, and the state of the model before and
    /// after it.
    Update {
        kind: &'static str,
        msg: String,
        before: Vec<String>,
        after: Vec<String>,
    },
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

/// The fake delete of a file began, and what lets it end: it ends when the test drops the sender.
static DELETE: Mutex<(bool, Option<Receiver<()>>)> = Mutex::new((false, None));

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap()
}

/// The number of steps of the loop in the record, while a test records.
pub(in crate::runtime) fn steps() -> usize {
    lock(&RECORD).as_ref().map_or(0, Vec::len)
}

/// A test records what the loop does.
pub(in crate::runtime) fn recording() -> bool {
    lock(&RECORD).is_some()
}

/// One more step of the loop in the record, while a test records.
pub(in crate::runtime) fn record(did: impl FnOnce() -> Did) {
    if let Some(record) = lock(&RECORD).as_mut() {
        record.push(did());
    }
}

/// The commands as text.
fn texts<C: Debug>(commands: &[C]) -> Vec<String> {
    commands
        .iter()
        .map(|command| format!("{command:?}"))
        .collect()
}

/// `update` ran; `seen` is its message and the state before it, while a test records.
pub(in crate::runtime) fn updated(
    app: &dyn Any,
    seen: Option<(String, Vec<String>)>,
    kind: &'static str,
) {
    if let Some((msg, before)) = seen {
        record(|| Did::Update {
            kind,
            msg,
            before,
            after: state_of(app),
        });
    }
}

/// What the check "only `update` changes the model" compares: the screen of the model at its
/// size and its time, with no cache, and the parts of the model that a screen may not show: the
/// focus, the overlays, the saved state, the size and the quit.
pub(in crate::runtime) fn state_of(app: &dyn Any) -> Vec<String> {
    let app: &Engine = app
        .downcast_ref()
        .expect("the loop of a test runs the engine of the app");
    let (width, height) = (
        query::screen(app).width.max(1),
        query::screen(app).height.max(1),
    );
    let mut terminal = ratatui::Terminal::new(TestBackend::new(width, height)).expect("a terminal");
    terminal
        .draw(|f| drop(ui::draw_screen(f, app, query::now(app), Decor::none())))
        .expect("a draw");
    let mut state: Vec<String> = terminal
        .backend()
        .buffer()
        .content()
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect();
    state.extend([
        format!("{:?} {:?}", query::focus(app), query::overlays(app)),
        query::state(app).text(),
        format!("{:?} quit {}", query::screen(app), query::quit(app)),
    ]);
    state
}

/// What watches the loops of the tests of the app: the recorder of the scenarios, and the waits
/// that the tests of the loop read.
pub(in crate::runtime) struct Watcher;

impl Watch for Watcher {
    fn waits(&self, timers: [Option<time::Instant>; 4], kept: time::Instant, on_way: bool) {
        super::tests::waits(timers, kept, on_way);
    }

    fn recording(&self) -> bool {
        recording()
    }

    fn subs(&self, subs: Vec<String>) {
        record(|| Did::Subs(subs));
    }

    fn state_of(&self, app: &dyn Any) -> Vec<String> {
        state_of(app)
    }

    fn updated(&self, app: &dyn Any, seen: Option<(String, Vec<String>)>, kind: &'static str) {
        updated(app, seen, kind);
    }

    fn asked(&self, commands: Vec<String>) {
        record(|| Did::Asked(commands));
    }
}

/// The commands that the core returned.
fn asked_of(did: &[Did]) -> Vec<&String> {
    did.iter()
        .filter_map(|did| {
            if let Did::Asked(commands) = did {
                Some(commands)
            } else {
                None
            }
        })
        .flatten()
        .collect()
}

/// The loop of `app` with `begin` on a terminal of 80 × 24 whose frames go to `flushes`, while
/// `script` sends the inputs; the quit key after it ends the loop. What the loop did, and what the
/// script saw.
async fn recorded<T: Send + 'static>(
    app: &mut Engine,
    start: &mut Start,
    (begin, flushes): (Begin, &Flushes),
    script: impl FnOnce(&mpsc::UnboundedSender<Input>) -> T + Send + 'static,
) -> (Vec<Did>, T) {
    recorded_to(app, start, (begin, flushes, io::sink()), script).await
}

/// As `recorded`, with the bytes that the loop writes beside the frames going to `out`.
async fn recorded_to<T: Send + 'static>(
    app: &mut Engine,
    start: &mut Start,
    (begin, flushes, out): (Begin, &Flushes, impl io::Write + Send + 'static),
    script: impl FnOnce(&mpsc::UnboundedSender<Input>) -> T + Send + 'static,
) -> (Vec<Did>, T) {
    // The first commands that the test gave are of the core: they are in the record before the
    // loop starts.
    *lock(&RECORD) = Some(vec![Did::Asked(texts(&start.first))]);
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    // The quit goes also after a script that failed, so that the loop ends.
    let seen = thread::spawn(move || {
        let seen = panic::catch_unwind(AssertUnwindSafe(|| script(&keys_tx)));
        let _ = keys_tx.send(quit_key());
        seen.unwrap_or_else(|panic| panic::resume_unwind(panic))
    });
    let terminal = ratatui::Terminal::new(Odd(
        TestBackend::new(80, 24),
        Takes::Time(Duration::ZERO),
        false,
        Arc::clone(flushes),
    ))
    .expect("a terminal");
    plays_nothing(start);
    let run = run_on(
        (terminal, out, Hold::EachFrame),
        app,
        &mut keys,
        start,
        begin,
    );
    let ended = time::timeout(ENDS_WITHIN, run)
        .await
        .expect("the loop ends");
    let did = lock(&RECORD).take().unwrap_or_default();
    assert!(ended.is_ok(), "{ended:?}");
    (
        did,
        task::spawn_blocking(move || seen.join().expect("the script"))
            .await
            .expect("the script"),
    )
}

/// The messages that `update` got: their kinds and their texts.
fn updates(did: &[Did]) -> Vec<(&'static str, &str)> {
    did.iter()
        .filter_map(|did| {
            if let Did::Update { kind, msg, .. } = did {
                Some((*kind, msg.as_str()))
            } else {
                None
            }
        })
        .collect()
}

/// A fake disk: the load of the notes gives no note, a write ends; each other command gives
/// nothing. Each call and each answer is recorded.
fn answers(command: Cmd, _: &Context) -> Vec<Msg> {
    lock(&CALLS).push(format!("{command:?}"));
    let answers = match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { ticket, .. })) => {
            vec![Msg::docs(library_io::News::Loaded {
                ticket,
                notes: Vec::new(),
                gone: Vec::new(),
                busy: Vec::new(),
            })]
        }
        Cmd::Write { file, .. } => vec![Msg::Wrote {
            file,
            failure: None,
        }],
        _ => Vec::new(),
    };
    lock(&ANSWERS).extend(
        answers
            .iter()
            .map(|msg| (Instant::now(), format!("{msg:?}"))),
    );
    answers
}

/// The look at the disk of a test: the facts never change but for the number of the look, so the
/// source tells them once for each look.
fn look(look: &Look) -> Seen {
    lock(&CALLS).push(format!("look {look:?}"));
    Seen {
        number: look.number,
        ..Default::default()
    }
}

/// The walk of the find panel of a test: it finds no file.
fn walk(roots: &[PathBuf]) -> Vec<PathBuf> {
    lock(&CALLS).push(format!("walk {roots:?}"));
    Vec::new()
}

/// The executor of a test with the fake services that record.
fn recording_services(_: &Engine, results: mpsc::UnboundedSender<Msg>) -> Executor {
    executor_hooks::start_slow(answers, results, (look, walk))
}

/// The start of the program with the fake services that record (A12R-20).
fn begin_recorded(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    super::start::begin_with(app, start, results, recording_services)
}

/// An input event, read now.
fn input(event: Event) -> Input {
    Input {
        event,
        read: Instant::now(),
    }
}

/// The start of a model that loads its notes.
fn loading(mut app: Engine) -> (Engine, Start) {
    let first = sent(&mut app, [reload_msg()]);
    (
        app,
        Start {
            first,
            ..Start::default()
        },
    )
}

// MSG-1, MSG-2: each event from outside the core becomes one message, and each goes into
// `update`: a key, a paste, a click, a resize, the answer of the load of the notes, the facts of
// the source of the disk and the timer of the burst each give one message, and no input gives
// another. The model changes only in `update`: its state after each `update` (its screen at its
// size, its focus, its overlays, its saved state) is its state before the next one. After the
// timer of the burst the loop waits with no timer: no second one comes.
#[tokio::test]
#[serial_test::serial(shown)]
async fn each_event_becomes_one_message() {
    lock(&CALLS).clear();
    forget_the_waits();
    // The question of the music at the first start was answered: the inputs go to the panes.
    let mut app = Engine::new(test_app::app());
    let _ = sent(&mut app, [music_answered()]);
    let (mut app, mut start) = loading(app);
    let began = Instant::now();
    let (did, ()) = recorded(
        &mut app,
        &mut start,
        (begin_recorded, &Flushes::default()),
        move |keys| {
            // The start settled: the notes, the writes and the facts of the disk came, and no timer
            // waits after them.
            let answered = [
                STARTS[0],
                ("Docs(Library(LoadNotes", "Docs(Library(Loaded"),
                ("Write {", "Wrote"),
            ];
            // The fake disk answers none of the other commands of the start: the cancel of an old load
            // of the notes, the tips, the play of the music, the highlights of an empty frame.
            let silent = ["Safe(Cancel(", "Tips {", "Sound(Music(Play(", "Highlight("];
            wait_until_telling(
                "the start settles",
                || start_settled(began, (&answered, &silent)),
                record_so_far,
            );
            let click = MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 7,
                row: 5,
                modifiers: KeyModifiers::NONE,
            };
            let events = [
                key_of(KeyCode::Char('j'), KeyModifiers::NONE),
                input(Event::Paste("a pasted text".into())),
                input(Event::Mouse(click)),
                input(Event::Resize(100, 30)),
            ];
            // Each wait of the loop from the burst to its timer has that timer.
            let burst = Instant::now();
            events.into_iter().for_each(|event| drop(keys.send(event)));
            // The timer after the burst came, and the loop waits with no timer for a second one.
            assert!(
                recorded_until(|got| got
                    .iter()
                    .position(|(_, msg)| msg.contains("width: 100"))
                    .is_some_and(|last| got[last..].iter().any(|(kind, _)| *kind == "Tick"))),
                "the timer after the burst"
            );
            wait_until(
                "the loop waits with no timer after the timer of the burst",
                || waits_with_no_timer(burst),
            );
        },
    )
    .await;
    let updates = updates(&did);
    let states: Vec<(&Vec<String>, &Vec<String>)> = did
        .iter()
        .filter_map(|did| {
            if let Did::Update { before, after, .. } = did {
                Some((before, after))
            } else {
                None
            }
        })
        .collect();
    for (i, pair) in states.windows(2).enumerate() {
        assert_eq!(
            pair[0].1,
            pair[1].0,
            "the model changed between `update` {i} ({}) and the next one ({})",
            updates[i].1,
            updates[i + 1].1
        );
    }
    // The inputs of the terminal: the size at the start, the four events, and the quit key.
    let inputs: Vec<&str> = updates
        .iter()
        .filter(|(kind, _)| ["Key", "Paste", "Pointer", "Resize", "Focus"].contains(kind))
        .map(|(_, msg)| *msg)
        .collect();
    assert_eq!(
        inputs.len(),
        6,
        "one message for each input, and no other: {inputs:#?}"
    );
    let one = |what: &str, want: &dyn Fn(&str, &str) -> bool| {
        assert_eq!(
            updates.iter().filter(|(kind, msg)| want(kind, msg)).count(),
            1,
            "one message of {what}: {updates:#?}"
        )
    };
    one("the key", &|kind, msg| {
        kind == "Key" && msg.contains("Char('j')")
    });
    one("the paste", &|kind, msg| {
        kind == "Paste" && msg.contains("a pasted text")
    });
    one("the click", &|kind, msg| {
        kind == "Pointer"
            && msg.contains("Down(Left)")
            && msg.contains("target: Pane(Note), x: 7, y: 3")
    });
    one("the resize", &|_, msg| {
        msg.contains("Resize { width: 100, height: 30 }")
    });
    one("the answer of the load", &|_, msg| {
        msg.starts_with("Docs(Library(Loaded")
    });
    assert_eq!(
        updates
            .iter()
            .filter(|(_, msg)| msg.starts_with("Docs(Library(Seen("))
            .count(),
        looks_of(&did),
        "one fact of the disk for each look of the record, of the source and of the core: \
         {updates:#?}"
    );
    // One timer after the last input of the burst. On a loaded machine the loop can take the
    // inputs in two cycles, with the timer of the first part between them, but never a timer
    // inside one cycle.
    let burst = updates
        .iter()
        .position(|(_, msg)| msg.contains("a pasted text"))
        .expect("the paste");
    let last = updates
        .iter()
        .position(|(_, msg)| msg.contains("Resize { width: 100"))
        .expect("the resize");
    let (inside, after) = (&updates[burst..last], &updates[last..]);
    let ticks = |part: &[(&str, &str)]| part.iter().filter(|(kind, _)| *kind == "Tick").count();
    let cycles = 1 + inside
        .iter()
        .filter(|(kind, _)| *kind == "Frame")
        .count()
        .min(1);
    assert!(
        ticks(after) == 1 && ticks(inside) < cycles,
        "one timer after the burst: {updates:#?}"
    );
}

/// The `update` calls of the record so far: their kinds and texts.
fn updates_now() -> Vec<(&'static str, String)> {
    lock(&RECORD)
        .iter()
        .flatten()
        .filter_map(|did| {
            if let Did::Update { kind, msg, .. } = did {
                Some((*kind, msg.clone()))
            } else {
                None
            }
        })
        .collect()
}

/// The commands of the start that get an answer with any disk of a test, and the kind of the
/// message of each answer: the start of the music tells its output, which is the output of a test
/// (`recorded`), so that it opens on each machine. A test whose disk answers more (`answers`) adds
/// its commands.
const STARTS: [(&str, &str); 1] = [("Sound(Music(Start(", "Sound")];

/// Each command of the record that gets an answer has it: the source of the disk told its facts
/// once for each look of the record (`looks_of`), as in `each_event_becomes_one_message`, and each
/// command of `answered` (its name, and the kind of the message of its answer) got as many answers
/// as the record asked for it. A command that the services of the test do not answer is not in
/// `answered`.
fn start_answered(got: &[(&'static str, String)], answered: &[(&str, &str)]) -> bool {
    let record = lock(&RECORD);
    let did = record.as_deref().unwrap_or_default();
    let asked = |name: &str| {
        asked_of(did)
            .iter()
            .filter(|cmd| cmd.starts_with(name))
            .count()
    };
    let came = |kind: &str| {
        got.iter()
            .filter(|(k, msg)| *k == kind || msg.starts_with(kind))
            .count()
    };
    came("Docs(Library(Seen(") >= looks_of(did)
        && answered
            .iter()
            .all(|(name, kind)| came(kind) >= asked(name))
}

/// The looks at the disk of the record: of the subscriptions and of the `LookAtDisk` commands of
/// the core, each once. A fact goes to the core only when it is new and not older (SUB-3,
/// TICKET-1): a subscription to the look that a `LookAtDisk` asked for, as the first full step of
/// a start can ask, tells its fact once, whichever of the two looks first.
///
/// The count makes two assumptions. It fails where one of them does not hold, and the record then
/// has fewer facts than looks: the assert of the events fails with the updates, and
/// `start_answered` never holds, so the wait of the start ends with "the start settles" and the
/// record.
///
/// - Two looks with different texts have different numbers: the fake `look` of these scenarios
///   answers with a fact that holds only the number of its look. It fails where two looks have the
///   same number and differ in their text, such as a `LookAtDisk` that names only the unknown
///   branches and a subscription of the same number that names all of them.
/// - No look tells after a look with a higher number: a fact with a lower number does not go
///   (`tell_disk`). It fails, for example, where two looks of the core are in flight, each on its
///   own thread, and the later one tells first, or where the source of the disk still looks with
///   the number of the subscription that it read before the step that asked a newer look of the
///   core, and that look tells first. The scenarios hold it: a start asks at most one
///   `LookAtDisk`, in a step before the first subscription to the disk, so the source looks with
///   the same number, and the inputs of the events scenario ask none. The start of the events
///   scenario asks none either: the look of `init` goes with the commands that `tests::app` drops,
///   and the steps after it name no new path and no unknown branch.
fn looks_of(did: &[Did]) -> usize {
    let subs = did.iter().filter_map(|did| {
        if let Did::Subs(subs) = did {
            Some(subs)
        } else {
            None
        }
    });
    let watched = subs
        .flatten()
        .filter_map(|sub| sub.strip_prefix("Disk(")?.strip_suffix(')'));
    let asked = asked_of(did).into_iter().filter_map(|cmd| {
        cmd.strip_prefix("Docs(Library(LookAtDisk(")?
            .strip_suffix(")))")
    });
    watched.chain(asked).collect::<BTreeSet<&str>>().len()
}

/// The start of the loop settled: each command of the start that gets an answer has it (with the
/// commands of `answered`), the loop waits after the report of the write of its last frame, with
/// no frame on its way to the terminal, no step came since the wait began, and the wait, which
/// began after `after`, has no timer. A `Drawn` after the last `Frame` can be the report of the
/// frame before the last one, while the last one is still on its way: its report would wake the
/// loop after the start. The steps that follow the state ran after the last answer, in its
/// `update` or at the timer after it, in any order of the answers: a timer that waits for them is
/// a timer of the wait. The services of the test answer no command of `silent`; a command of the
/// start that is in none of these lists fails the test, so that a new command with an answer does
/// not make it flaky.
fn start_settled(after: Instant, (answered, silent): (&[(&str, &str)], &[&str])) -> bool {
    let got = updates_now();
    let settled = last_of(&got, "Drawn") > last_of(&got, "Frame")
        && start_answered(&got, answered)
        && waited_at_step() == steps()
        && waits_settled(after);
    // The commands are read after the start settled: no step came since the loop waits, so each
    // command of the start is in the record.
    if settled {
        let known = |cmd: &String| {
            cmd.starts_with("Docs(Library(LookAtDisk")
                || answered.iter().any(|(name, _)| cmd.starts_with(name))
                || silent.iter().any(|name| cmd.starts_with(name))
        };
        let unknown: Vec<String> = asked_of(lock(&RECORD).as_deref().unwrap_or_default())
            .into_iter()
            .filter(|cmd| !known(cmd))
            .cloned()
            .collect();
        assert!(
            unknown.is_empty(),
            "a command of the start that the test does not know whether its services answer: {unknown:#?}"
        );
        let looks = looks_of(lock(&RECORD).as_deref().unwrap_or_default());
        assert_eq!(
            seen_in(&got),
            looks,
            "one fact of the disk for each look of the start: {}",
            record_so_far()
        );
    }
    settled
}

/// The record so far, for the failure of a wait: the messages that `update` took (the start of
/// each), the commands that the core asked for, and its subscriptions to the sources.
fn record_so_far() -> String {
    let record = lock(&RECORD);
    let did = record.as_deref().unwrap_or_default();
    let took: Vec<String> = updates(did)
        .into_iter()
        .map(|(kind, msg)| format!("{kind}: {}", msg.chars().take(100).collect::<String>()))
        .collect();
    let subs: Vec<&String> = did
        .iter()
        .filter_map(|did| {
            if let Did::Subs(subs) = did {
                Some(subs)
            } else {
                None
            }
        })
        .flatten()
        .collect();
    format!(
        "the messages: {took:#?}\nthe commands: {:#?}\nthe subscriptions: {subs:#?}",
        asked_of(did)
    )
}

/// The place of the last `update` of `kind` in `got`.
fn last_of(got: &[(&'static str, String)], kind: &str) -> Option<usize> {
    got.iter().rposition(|(k, _)| *k == kind)
}

/// True when the `update` calls of the record, their kinds and texts, make `done` hold within
/// `WITHIN`: a script waits for the loop, also on a loaded machine.
fn recorded_until(done: impl Fn(&[(&'static str, String)]) -> bool) -> bool {
    let got = updates_now;
    let until = Instant::now() + WITHIN;
    while !done(&got()) && Instant::now() < until {
        thread::sleep(Duration::from_millis(20));
    }
    done(&got())
}

// ASYNC-1 (S3-2, 8.5): a loop whose model waits for no time and whose services have no news does
// not wake: after the start, and after a key, its frame and the report of its write, the loop
// waits with no timer but the one of the end of a minute of frame writes, whose digest goes to the
// log then (FRAME-9). From the wait after the start to the end of the loop, it waits only after
// the turns that the key needs: no news and no timer woke it between them. A wait after the work
// of the end of a minute is not counted.
#[tokio::test]
#[serial_test::serial(shown)]
async fn an_idle_loop_does_not_wake() {
    forget_the_waits();
    let (mut app, mut start) = (two_notes("zendo-loop-idle"), Start::default());
    let (flushes, began) = (Flushes::default(), Instant::now());
    let shown = Arc::clone(&flushes);
    let (did, (idle, at)) = recorded(&mut app, &mut start, (begin_never, &flushes), move |keys| {
        let last = || lock(&shown).last().map_or(began, |(at, ..)| *at);
        // The disk of `begin_never` answers none of the other commands of the start: the tips, the
        // play of the music, the writes of the state, the highlights of an empty frame.
        let silent = [
            "Tips {",
            "Sound(Music(Play(",
            "Write { file: State",
            "Highlight(",
        ];
        wait_until_telling(
            "the start settles",
            || start_settled(last(), (&STARTS, &silent)),
            record_so_far,
        );
        let idle = (waits_so_far(), steps());
        let sent = Instant::now();
        let _ = keys.send(key_of(KeyCode::Char('j'), KeyModifiers::NONE));
        frame_after(&shown, sent, "the frame of the key", |_, _| true);
        wait_until(
            "the loop waited after the key and after the report of the write of its frame",
            || waits_so_far() - idle.0 >= 2,
        );
        wait_until(
            "the loop waits with no timer and no frame on its way after the key",
            || waits_settled(last()),
        );
        idle
    })
    .await;
    // The turns that the key needs, each followed by a wait: the key, the timer that settles after
    // it, and the reports of the writes of their two frames. A key that comes when the last settle
    // is older than its interval settles at once and has no timer; a frame that the next one
    // replaced has no report. The script ends when no frame is on its way, so each report has its
    // turn before the quit, which ends the loop with no wait.
    let woke = waits_so_far() - idle;
    assert!(
        (2..=4).contains(&woke),
        "the idle loop waited {woke} times for a key: {:#?}",
        updates(&did[at..])
    );
}

/// The bytes that the loop of a test writes to its terminal beside the frames.
#[derive(Clone, Default)]
struct Bytes(Arc<Mutex<Vec<u8>>>);

impl io::Write for Bytes {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        lock(&self.0).extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Sends `input`, and waits until the loop settled after it: `update` took it, the writer reported
/// the frame of its cycle, and the loop waits with no frame on its way, no timer, and no step
/// since the wait began. The failure names `what`.
fn settled_after(keys: &mpsc::UnboundedSender<Input>, input: Input, what: &str) {
    let inputs = |got: &[(&'static str, String)]| {
        got.iter()
            .filter(|(kind, _)| ["Key", "Pointer"].contains(kind))
            .count()
    };
    let (sent, took) = (Instant::now(), inputs(&updates_now()));
    let _ = keys.send(input);
    wait_until_telling(
        &format!("the loop settles after {what}"),
        || {
            let got = updates_now();
            inputs(&got) > took
                && last_of(&got, "Drawn") > last_of(&got, "Frame")
                && waited_at_step() == steps()
                && waits_settled(sent)
        },
        record_so_far,
    );
}

// FRAME-4 (issue #152): a move of the mouse that changes nothing on the screen sends nothing to
// the terminal: no frame and no byte. Each move comes in a cycle of its own, when the loop settled
// after the input before it, so the writer reported the frame of each move before the next one
// comes. A key after the moves still draws its frame.
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_move_of_the_mouse_that_changes_nothing_sends_nothing() {
    forget_the_waits();
    let (mut app, mut start) = (two_notes("zendo-loop-still-mouse"), Start::default());
    let (flushes, bytes, began) = (Flushes::default(), Bytes::default(), Instant::now());
    let (shown, wrote) = (Arc::clone(&flushes), bytes.clone());
    let terminal: (Begin, _, _) = (begin_never, &flushes, bytes);
    let (did, (before, after, last)) = recorded_to(&mut app, &mut start, terminal, move |keys| {
        let seen = || (lock(&shown).len(), lock(&wrote.0).len());
        let first = || lock(&shown).last().map_or(began, |(at, ..)| *at);
        // The disk of `begin_never` answers none of the other commands of the start.
        let silent = [
            "Tips {",
            "Sound(Music(Play(",
            "Write { file: State",
            "Highlight(",
        ];
        wait_until_telling(
            "the start settles",
            || start_settled(first(), (&STARTS, &silent)),
            record_so_far,
        );
        // The frame of a key, after the bytes of the start: the writer knows what the terminal
        // shows.
        let key = |code| key_of(code, KeyModifiers::NONE);
        settled_after(keys, key(KeyCode::Char('j')), "the key j");
        let before = seen();
        for n in 0..8 {
            let moved = MouseEvent {
                kind: MouseEventKind::Moved,
                column: 5 + 9 * n,
                row: 2 + 2 * n,
                modifiers: KeyModifiers::NONE,
            };
            settled_after(keys, input(Event::Mouse(moved)), &format!("move {n}"));
        }
        let after = seen();
        settled_after(keys, key(KeyCode::Char('k')), "the key k");
        (before, after, seen())
    })
    .await;
    let moves = updates(&did)
        .iter()
        .filter(|(kind, msg)| *kind == "Pointer" && msg.contains("Moved"))
        .count();
    assert_eq!(moves, 8, "the core took each move: {:#?}", updates(&did));
    assert_eq!(
        after, before,
        "the frames and the bytes of the terminal before and after the moves"
    );
    assert!(last.0 > after.0, "the key after the moves draws its frame");
}

/// The hold on the looks of the core of the loop of `begin_held_looks`, for its script.
static HELD_LOOKS: Mutex<Option<Arc<HeldLooks>>> = Mutex::new(None);

/// The executor of `begin_never`, whose looks of the core wait until the script opens their hold.
/// The first commands of its test ask for no look.
fn begin_held_looks(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    let executor = begin_never(app, start, results);
    *lock(&HELD_LOOKS) = Some(HeldLooks::hold(&executor));
    executor
}

/// The facts of the disk that `update` took.
fn seen_in(got: &[(&'static str, String)]) -> usize {
    got.iter()
        .filter(|(_, msg)| msg.starts_with("Docs(Library(Seen("))
        .count()
}

// SUB-3, TICKET-1: the start tells each fact of the disk once, also when the source of the disk
// looks before the look of the core of the same number: the look of the core, which waits until
// the source told, finds that fact told and sends it not again. A second fact would wake the idle
// loop after its start.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_start_tells_a_fact_of_the_disk_once_whoever_looks_first() {
    forget_the_waits();
    let (mut app, mut start) = (two_notes("zendo-loop-fact-once"), Start::default());
    let (flushes, began) = (Flushes::default(), Instant::now());
    let shown = Arc::clone(&flushes);
    let (_, (sent, seen)) = recorded(
        &mut app,
        &mut start,
        (begin_held_looks, &flushes),
        move |_| {
            wait_until("the loop holds the looks of the core", || {
                lock(&HELD_LOOKS).is_some()
            });
            let held = lock(&HELD_LOOKS).take().expect("the hold");
            wait_until_telling(
                "the source of the disk tells first",
                || seen_in(&updates_now()) >= 1,
                record_so_far,
            );
            held.open();
            let sent = held.sent(1);
            let last = || lock(&shown).last().map_or(began, |(at, ..)| *at);
            let silent = [
                "Tips {",
                "Sound(Music(Play(",
                "Write { file: State",
                "Highlight(",
            ];
            wait_until_telling(
                "the start settles",
                || start_settled(last(), (&STARTS, &silent)),
                record_so_far,
            );
            (sent, seen_in(&updates_now()))
        },
    )
    .await;
    assert_eq!(sent, [false], "the look of the core finds its fact told");
    assert_eq!(
        seen, 1,
        "one fact of the disk for the one look of the start"
    );
}

/// A model with the chat open, which has the keys; the question of the music at the first start
/// was answered.
fn chat() -> Engine {
    let mut app = Engine::new(test_app::app());
    let open = Msg::agent(core_agent::Msg::view_open());
    let _ = sent(&mut app, [open, music_answered()]);
    let _ = sent(&mut app, [Msg::Mouse(PointerMsg::Focus(Focus::Claude))]);
    app
}

/// The executor of a test whose fake agent sent 50 parts of a text before the loop takes its
/// first message.
fn begin_burst(app: &Engine, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let key = info::key(app);
    (0..50).for_each(|i| {
        drop(results.send(Msg::agent(agent::Event::Text {
            key: key.clone(),
            text: format!("w{i:02} "),
        })))
    });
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
    let shown = Arc::clone(&flushes);
    // The quit goes when a frame shows the whole text.
    let whole = move || {
        lock(&shown)
            .iter()
            .any(|(_, text, ..)| text.contains("w00") && text.contains("w49"))
    };
    let (did, ()) = recorded(&mut app, &mut start, (begin_burst, &flushes), move |_| {
        wait_until("a frame with the whole text", whole)
    })
    .await;
    let updates = updates(&did);
    let parts: Vec<usize> = updates
        .iter()
        .enumerate()
        .filter(|(_, (kind, _))| *kind == "Agent")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(parts.len(), 50, "{updates:#?}");
    let (first, last) = (parts[0], parts[49]);
    assert!(
        updates[first..=last]
            .iter()
            .all(|(kind, _)| *kind == "Agent"),
        "no frame between the parts: {updates:#?}"
    );
    assert!(
        updates[last..].iter().any(|(kind, _)| *kind == "Frame"),
        "a frame after the parts: {updates:#?}"
    );
    let flushes = lock(&flushes);
    assert!(
        flushes
            .iter()
            .any(|(_, text, ..)| text.contains("w00") && text.contains("w49")),
        "a frame shows the whole text"
    );
    assert!(
        flushes
            .iter()
            .all(|(_, text, ..)| !text.contains("w00") || text.contains("w49")),
        "no frame shows a part of the text only"
    );
}

// CORE-3: the runtime makes no decision of its own. With fake services that record each call, a
// scenario of keys, answers and events calls a service only for a command or a subscription that
// the core returned, each command once, and each answer of a service comes to the core. Each input
// goes when `update` took the one before it, and the quit goes when each answer so far came to
// the core.
#[tokio::test]
#[serial_test::serial(shown)]
async fn the_runtime_does_only_what_the_core_asks() {
    lock(&CALLS).clear();
    lock(&ANSWERS).clear();
    let (mut app, mut start) = loading(two_notes("zendo-loop-only-asked"));
    let (did, quit) = recorded(
        &mut app,
        &mut start,
        (begin_recorded, &Flushes::default()),
        |keys| {
            let plain = |code| key_of(code, KeyModifiers::NONE);
            let inputs = |got: &[(&'static str, String)]| {
                got.iter()
                    .filter(|(kind, _)| ["Key", "Paste"].contains(kind))
                    .count()
            };
            for (n, event) in [
                plain(KeyCode::Char('/')),
                plain(KeyCode::Char('b')),
                plain(KeyCode::Esc),
                plain(KeyCode::Char('j')),
                input(Event::Paste("text".into())),
            ]
            .into_iter()
            .enumerate()
            {
                let _ = keys.send(event);
                assert!(
                    recorded_until(|got| inputs(got) > n),
                    "`update` took the input {n}"
                );
            }
            // The load of the notes at the start answers: there is an answer, and each one so far came.
            let mut quit = Instant::now();
            wait_until(
                "the answer of the load of the notes, and each answer so far, came to the core",
                || {
                    quit = Instant::now();
                    let came: Vec<String> = lock(&RECORD)
                        .iter()
                        .flatten()
                        .filter_map(|did| {
                            if let Did::Update { msg, .. } = did {
                                Some(msg.clone())
                            } else {
                                None
                            }
                        })
                        .collect();
                    let answers: Vec<String> = lock(&ANSWERS)
                        .iter()
                        .filter(|(at, _)| *at < quit)
                        .map(|(_, answer)| answer.clone())
                        .collect();
                    answers
                        .iter()
                        .any(|answer| answer.starts_with("Docs(Library(Loaded"))
                        && answers.iter().all(|answer| came.contains(answer))
                },
            );
            quit
        },
    )
    .await;
    let asked = asked_of(&did);
    let subs: Vec<&String> = did
        .iter()
        .filter_map(|did| {
            if let Did::Subs(subs) = did {
                Some(subs)
            } else {
                None
            }
        })
        .flatten()
        .collect();
    let calls = lock(&CALLS).clone();
    assert!(
        calls.iter().any(|call| call.starts_with("look "))
            && calls
                .iter()
                .any(|call| call.starts_with("Docs(Library(LoadNotes")),
        "{calls:#?}"
    );
    let mut left = asked.clone();
    for call in &calls {
        if let Some(look) = call.strip_prefix("look ") {
            assert!(
                subs.iter().any(|sub| **sub == format!("Disk({look})"))
                    || asked
                        .iter()
                        .any(|cmd| **cmd == format!("Docs(Library(LookAtDisk({look})))")),
                "a look that no subscription asked for: {look}"
            );
        } else if let Some(roots) = call.strip_prefix("walk ") {
            assert!(
                asked
                    .iter()
                    .any(|cmd| cmd
                        .starts_with(&format!("Docs(Find(Worker(Walk {{ roots: {roots}, "))),
                "a walk that no command asked for: {roots}"
            );
        } else {
            let i = left
                .iter()
                .position(|cmd| *cmd == call)
                .unwrap_or_else(|| panic!("a call that no command asked for: {call}\n{asked:#?}"));
            left.remove(i);
        }
    }
    let mut messages: Vec<&str> = updates(&did).into_iter().map(|(_, msg)| msg).collect();
    // An answer after the quit can come when the program has ended: it has no reader then.
    let answers: Vec<String> = lock(&ANSWERS)
        .iter()
        .filter(|(at, _)| *at < quit)
        .map(|(_, answer)| answer.clone())
        .collect();
    assert!(!answers.is_empty());
    for answer in &answers {
        let i = messages
            .iter()
            .position(|msg| msg == answer)
            .unwrap_or_else(|| panic!("an answer that did not come to the core: {answer}"));
        messages.remove(i);
    }
}

/// A disk whose delete of a file ends when the test lets it (`DELETE`); each other command gives
/// nothing.
fn slow_delete(command: Cmd, _: &Context) -> Vec<Msg> {
    let Cmd::File(op @ FileOp::Delete { .. }) = command else {
        return Vec::new();
    };
    let ends = mem::replace(&mut *lock(&DELETE), (true, None)).1;
    let _ = ends.map(|ends| ends.recv());
    *lock(&DELETED) = Some(Instant::now());
    vec![Msg::FileDone {
        op,
        result: Ok(None),
    }]
}

/// The start of the program with a disk whose delete of a file is slow; the tree scans the disk.
fn begin_slow_delete(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    super::start::begin_with(app, start, results, |app, results| {
        Executor::start_with(
            slow_delete,
            Context::new(query::root(app).to_path_buf()),
            results,
        )
    })
}

/// The background of the row of `name` on the screen `buffer`, in the second cell after the name:
/// the cursor of the tree colors its whole row.
fn background(buffer: &Buffer, name: &str) -> Option<Color> {
    let width = usize::from(buffer.area.width);
    let cells = buffer.content();
    let n = name.chars().count();
    let at = (0..cells.len().saturating_sub(n)).find(|&i| {
        i % width + n <= width
            && name
                .chars()
                .zip(&cells[i..i + n])
                .all(|(c, cell)| cell.symbol() == c.to_string())
    })?;
    cells
        .get(at + n + 1)
        .filter(|_| (at + n + 1) % width > at % width)
        .map(|cell| cell.bg)
}

// ASYNC-1: the loop never waits for a command. The user confirms the delete of a file, whose
// answer the fake disk holds until the test lets it go, and moves the cursor of the tree two rows
// down: the screen shows the cursor on its new row while the delete still runs. The scans of the
// tree wait for a gate of the test, so the first key comes after their answer (#231).
#[tokio::test]
#[serial_test::serial(shown)]
async fn a_key_is_handled_while_a_command_runs() {
    let root = test_folder::temp("zendo-loop-slow-delete");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("docs")).expect("the folder");
    ["alpha.md", "bravo.md", "charlie.md"]
        .iter()
        .for_each(|name| fs::write(root.join("docs").join(name), "# note\n").expect("a file"));
    *lock(&DELETED) = None;
    let (lets_go, ends) = sync_mpsc::channel::<()>();
    *lock(&DELETE) = (false, Some(ends));
    let cfg = Config {
        root: root.clone(),
        notes_dir: root.join("docs"),
        ..Config::default()
    };
    let mut app = test_app::app_of(cfg);
    // The tree was open at the last run: the saved state says so.
    let tree = State {
        tree: true,
        ..State::unread()
    };
    test_app::loaded(&mut app, tree);
    let mut app = Engine::new(app);
    let fill = PlainMsg::try_from(docs::Msg::tree_fill()).expect("a request of a test");
    let first = sent(&mut app, [Msg::docs(fill)]);
    let _ = sent(&mut app, [music_answered()]);
    let _ = sent(&mut app, [Msg::Mouse(PointerMsg::Focus(Focus::Tree))]);
    let mut start = Start {
        first,
        ..Start::default()
    };
    let flushes = Flushes::default();
    let shown = Arc::clone(&flushes);
    let scans = tree_watch::hold(&root);
    let (_, (selected, sent)) = recorded(
        &mut app,
        &mut start,
        (begin_slow_delete, &flushes),
        move |keys| {
            // The first frame that shows `name`.
            let found = |name: &str| {
                lock(&shown)
                    .iter()
                    .find(|(_, text, ..)| text.contains(name))
                    .map(|(.., buffer)| buffer.clone())
            };
            let frame_with = |name: &str| {
                wait_until(&format!("a frame that shows {name}"), || {
                    found(name).is_some()
                });
                found(name).unwrap_or_default()
            };
            // The head of the tree names `**/docs/**` before the scan answers, when the tree has no
            // row and the key would unfold nothing: the scans wait for the gate, so no frame has the
            // row of the folder yet. The row comes with the answer of the scan.
            frame_with("docs/");
            assert!(
                found("] docs/").is_none(),
                "the row of the folder before the answer of the scan"
            );
            scans.open();
            frame_with("] docs/");
            let _ = keys.send(key_of(KeyCode::Char('='), KeyModifiers::NONE));
            // The cursor is on the folder: its background is the one of the cursor.
            // The tree shows the names of the notes with no `.md`.
            let open = frame_with("charlie");
            let selected = background(&open, "] docs/")
                .filter(|bg| background(&open, "charlie") != Some(*bg))
                .expect("the cursor on the folder");
            // Each key goes when `update` took the one before it.
            let taken = || {
                lock(&RECORD)
                    .iter()
                    .flatten()
                    .filter(|did| matches!(did, Did::Update { kind: "Key", .. }))
                    .count()
            };
            for code in [KeyCode::Down, KeyCode::Delete, KeyCode::Char('y')] {
                let before = taken();
                let _ = keys.send(key_of(code, KeyModifiers::NONE));
                wait_until(&format!("`update` takes the key {code:?}"), || {
                    taken() > before
                });
            }
            wait_until("the delete runs", || lock(&DELETE).0);
            let sent = Instant::now();
            (0..2).for_each(|_| drop(keys.send(key_of(KeyCode::Down, KeyModifiers::NONE))));
            // The delete ends when a frame after the keys showed the cursor on charlie.
            let moved = || {
                lock(&shown).iter().any(|(at, .., buffer)| {
                    sent < *at && background(buffer, "charlie") == Some(selected)
                })
            };
            wait_until("a frame with the cursor on charlie", moved);
            drop(lets_go);
            wait_until("the delete ends", || lock(&DELETED).is_some());
            (selected, sent)
        },
    )
    .await;
    let _ = fs::remove_dir_all(&root);
    let deleted = lock(&DELETED).expect("the delete ended");
    assert!(sent < deleted, "the keys came while the delete ran");
    let flushes = lock(&flushes);
    let moved = flushes.iter().any(|(at, .., buffer)| {
        sent < *at && *at < deleted && background(buffer, "charlie") == Some(selected)
    });
    assert!(
        moved,
        "a frame shows the cursor on charlie before the delete ended"
    );
}
