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
    let result = if body == "fails\n" { Err("a.md: no room".to_string()) } else { Ok(body) };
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
    drop(executor);
    assert!(start.elapsed() < Duration::from_secs(5), "the exit ends at the time limit");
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
