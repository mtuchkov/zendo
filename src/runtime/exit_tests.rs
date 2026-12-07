//! The exit with a fake disk: the writes of documents that it holds, lets go, never ends or fails.
use super::*;
use crate::core::app::{App, Cmd, Msg};
use crate::runtime::perform::Context;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// The held writes go when this is true.
static GO: AtomicBool = AtomicBool::new(false);

/// A write of a document: "held" waits for `GO`, "never" does not end in the time of a test,
/// "fails" fails; the other commands give nothing.
fn disk(command: Cmd, _: &Context) -> Vec<Msg> {
    let Cmd::WriteNote { path, body, .. } = command else { return Vec::new() };
    match body.as_str() {
        "held\n" => (0..500).take_while(|_| !GO.load(Ordering::SeqCst)).for_each(|_| std::thread::sleep(Duration::from_millis(10))),
        "never\n" => std::thread::sleep(Duration::from_secs(30)),
        _ => {}
    }
    let result = if body.contains("fails") { Err("a.md: no room".to_string()) } else { Ok(body) };
    vec![Msg::NoteWritten { path, result }]
}

/// The app with a write of `body` that the executor runs, and the quit asked.
fn quitting(body: &str) -> (App, Executor, UnboundedReceiver<Msg>) {
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = crate::core::app::new::tests::app();
    let path = PathBuf::from("/exit/a.md");
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, path, body.into()));
    cmds.into_iter().for_each(|c| executor.run(c));
    let ((), cmds) = crate::core::app::step::run(&mut app, crate::core::app::input::quit);
    cmds.into_iter().for_each(|c| executor.run(c));
    (app, executor, answers)
}

/// The screen of `app` as text.
fn screen(app: &App) -> String {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    let context = Context::default();
    let decor = context.decor.lock().unwrap();
    term.draw(|f| drop(crate::core::app::fit::draw(app, f, crate::runtime::clock::now(), &decor))).unwrap();
    let buffer = term.backend().buffer().clone();
    (0..20).map(|y| (0..100).map(|x| buffer[(x, y)].symbol().to_string()).collect::<String>()).collect::<Vec<_>>().join("\n")
}

/// Leave with the limit `limit`, drawing each frame; the result, the frames and the time.
async fn leave_now(app: &mut App, executor: &Executor, answers: &mut UnboundedReceiver<Msg>, limit: Duration) -> (Left, Vec<String>, Duration) {
    let (start, mut frames) = (std::time::Instant::now(), Vec::new());
    let step = |app: &mut App, msg: Msg| crate::core::app::step::update(app, msg, crate::runtime::clock::now()).into_iter().for_each(|c| executor.run(c));
    let draw = |app: &mut App| {
        drop(crate::core::app::step::update(app, Msg::Resize { width: 100, height: 20 }, crate::runtime::clock::now()));
        frames.push(screen(app));
    };
    let left = leave(app, answers, limit, step, draw).await;
    (left, frames, start.elapsed())
}

#[tokio::test]
async fn the_exit_waits_for_the_writes() {
    // WRITE-7: the exit ends after the write that it waits for, and the screen draws while it
    // waits; a write that never ends holds the exit only to the time limit, and the executor
    // ends with no wait for it.
    let (mut app, mut executor, mut answers) = quitting("held\n");
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(200));
        GO.store(true, Ordering::SeqCst);
    });
    let (left, frames, took) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Ends);
    assert!(frames.len() >= 2 && took < Duration::from_secs(4), "{} frames in {took:?}", frames.len());
    assert!(frames[0].contains("saving…"), "{}", frames[0]);
    assert!(crate::core::app::cli::writes_done(&app));
    end(&mut app, &mut executor, Duration::from_secs(1), |_: &mut App, _: &Executor| {});

    let (mut app, mut executor, mut answers) = quitting("never\n");
    let (left, _, took) = leave_now(&mut app, &executor, &mut answers, Duration::from_millis(300)).await;
    assert_eq!(left, Left::Ends);
    assert!(took >= Duration::from_millis(300) && took < Duration::from_secs(2), "{took:?}");
    let start = std::time::Instant::now();
    end(&mut app, &mut executor, Duration::from_millis(100), |_: &mut App, _: &Executor| {});
    assert!(start.elapsed() < Duration::from_millis(400), "the end takes the rest of the limit");
    let start = std::time::Instant::now();
    drop(executor);
    assert!(start.elapsed() < Duration::from_millis(300), "S76-2: the drop waits no more: {:?}", start.elapsed());
}

#[test]
fn a_drop_with_no_exit_waits_only_to_the_limit() {
    // WRITE-7 (S76-2): a way out of the loop with no exit, as an error of the draw, waits for a
    // write that never ends only to the time limit.
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let ((), cmds) = crate::core::app::step::run(&mut crate::core::app::new::tests::app(), |app, cmds| crate::core::app::files::write_doc(app, cmds, PathBuf::from("/exit/never.md"), "never\n".into()));
    cmds.into_iter().for_each(|c| executor.run(c));
    std::thread::sleep(Duration::from_millis(50));
    let start = std::time::Instant::now();
    drop(executor);
    assert!(start.elapsed() < crate::runtime::EXIT_LIMIT + Duration::from_secs(1), "{:?}", start.elapsed());
}

#[tokio::test]
async fn a_write_that_fails_at_the_exit_keeps_zendo_open() {
    // WRITE-7, WRITE-3, FAIL-1: the write fails during the exit: zendo stays open, says so, and
    // keeps the text not saved; a second quit leaves.
    let (mut app, executor, mut answers) = quitting("fails\n");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Stays);
    let said = app.status.flash().as_ref().map(|f| f.0.clone()).unwrap_or_default();
    assert!(said.contains("not saved") && said.contains("quit again"), "{said}");
    let ((), cmds) = crate::core::app::step::run(&mut app, crate::core::app::input::quit);
    cmds.into_iter().for_each(|c| executor.run(c));
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, PathBuf::from("/exit/a.md"), "fails\n".into()));
    cmds.into_iter().for_each(|c| executor.run(c));
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Ends, "the second quit leaves");
}

#[tokio::test]
async fn a_later_exit_stops_again_for_a_new_failure() {
    // WRITE-7, WRITE-3 (S76-3): after a stop, the user goes on and writes a new text; the next exit
    // whose write fails stops again.
    let (mut app, executor, mut answers) = quitting("fails\n");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Stays);
    let path = PathBuf::from("/exit/a.md");
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, path.clone(), "fails, with more\n".into()));
    cmds.into_iter().for_each(|c| executor.run(c));
    let answer = tokio::time::timeout(Duration::from_secs(5), answers.recv()).await.unwrap().unwrap();
    crate::core::app::step::update(&mut app, answer, crate::runtime::clock::now()).into_iter().for_each(|c| executor.run(c));
    let ((), cmds) = crate::core::app::step::run(&mut app, crate::core::app::input::quit);
    cmds.into_iter().for_each(|c| executor.run(c));
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, path.clone(), "fails, with more\n".into()));
    cmds.into_iter().for_each(|c| executor.run(c));
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Stays, "the text changed since the stop: its failure stops the exit again");
}

#[tokio::test]
async fn a_failed_write_of_the_float_at_the_exit_keeps_its_text() {
    // WRITE-7, WRITE-3 (S76-1): the quit from the float saves its note; when the write fails at the
    // exit, the float still holds the text, not saved.
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(disk, Context::default(), results);
    let mut app = crate::core::app::new::tests::app();
    app.cfg.notes_dir = PathBuf::from("/exit/notes");
    let run = |app: &mut App, f: &dyn Fn(&mut App, &mut crate::core::app::Commands)| {
        let ((), cmds) = crate::core::app::step::run(app, |app, cmds| f(app, cmds));
        cmds.into_iter().for_each(|c| executor.run(c));
    };
    run(&mut app, &|app, cmds| crate::core::app::float::open_float(app, cmds));
    let key = |app: &mut App, k: KeyEvent| crate::core::app::step::update(app, Msg::Key(k), crate::runtime::clock::now()).into_iter().for_each(|c| executor.run(c));
    for c in "fails".chars() {
        key(&mut app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    key(&mut app, KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(app.quit, "the quit key of the float quits");
    let (left, _, _) = leave_now(&mut app, &executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(left, Left::Stays);
    assert!(app.docs.writer().float().is_some(), "the float stays open");
    assert!(app.docs.writer().editor().text().contains("fails") && app.docs.writer().editor().dirty, "{:?}", app.docs.writer().editor().text());
}

#[tokio::test]
async fn saving_shows_over_a_message() {
    // WRITE-7 (S76-4): "saving…" shows while the exit waits, also over a message of the status
    // bar.
    let (mut app, _executor, _answers) = quitting("held\n");
    crate::core::app::info::flash(&mut app, "a message of the last seconds");
    drop(crate::core::app::step::update(&mut app, Msg::Resize { width: 100, height: 20 }, crate::runtime::clock::now()));
    let shown = screen(&app);
    assert!(shown.contains("saving…"), "{shown}");
    GO.store(true, Ordering::SeqCst);
}

/// The whole exit with the limit `limit`, counting the calls of the quit steps; the result and the
/// time.
async fn exit_now(app: &mut App, executor: &mut Executor, answers: &mut UnboundedReceiver<Msg>, limit: Duration) -> (Exit, usize, Duration) {
    let (start, mut settled) = (std::time::Instant::now(), 0);
    let step = |app: &mut App, executor: &Executor, msg: Msg| crate::core::app::step::update(app, msg, crate::runtime::clock::now()).into_iter().for_each(|c| executor.run(c));
    let settle = |_: &mut App, _: &Executor| {
        settled += 1;
        true
    };
    let exit = exit(app, executor, answers, limit, (step, settle), |_: &mut App, _: &Executor| {}).await;
    (exit, settled, start.elapsed())
}

#[tokio::test]
async fn the_exit_stays_before_the_steps_of_the_quit() {
    // WRITE-7, FAIL-1 (S76-6, S76-8 X9): a write that fails at the exit keeps zendo open before
    // the steps of the quit stop anything.
    let (mut app, mut executor, mut answers) = quitting("fails\n");
    let (exit, settled, _) = exit_now(&mut app, &mut executor, &mut answers, Duration::from_secs(5)).await;
    assert_eq!(exit, Exit::Stays);
    assert_eq!(settled, 0, "the steps of the quit did not run");
}

#[tokio::test]
async fn the_exit_keeps_one_limit_and_names_what_it_gave_up() {
    // WRITE-7, FAIL-6 (S76-5, S76-8 X8, X10): the waits of the exit share one limit, and the exit
    // names the file whose write did not end.
    let (mut app, mut executor, mut answers) = quitting("never\n");
    let (exit, settled, took) = exit_now(&mut app, &mut executor, &mut answers, Duration::from_millis(400)).await;
    assert_eq!(settled, 1);
    assert!(took < Duration::from_millis(700), "one limit for the whole exit: {took:?}");
    let Exit::Ends(Some(why)) = exit else { panic!("the exit gave up: {exit:?}") };
    assert!(why.contains("a.md"), "{why}");
}
