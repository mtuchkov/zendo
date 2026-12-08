//! The loop of the program on test terminals, with a fake disk: the exit and the way out of an
//! error, as the program runs them (R2C-8).
use super::*;
use crate::core::app::Cmd;
use crate::runtime::perform::Context;
use ratatui::backend::{ClearType, TestBackend, WindowSize};
use ratatui::buffer::Cell;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Size};

/// A disk whose writes of documents never end in the time of a test.
fn never(command: Cmd, _: &Context) -> Vec<Msg> {
    if matches!(command, Cmd::WriteNote { .. }) {
        std::thread::sleep(Duration::from_secs(30));
    }
    Vec::new()
}

/// The executor of a test: the disk `never`, and the first commands of the start.
fn begin_never(_: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start_with(never, Context::default(), results);
    executor_run(&executor, std::mem::take(&mut start.first));
    executor
}

/// An app with a write of a document that runs at the start, and the start that holds it.
fn writing() -> (App, Start) {
    let mut app = crate::core::app::new::tests::app();
    let ((), cmds) = crate::core::app::step::run(&mut app, |app, cmds| crate::core::app::files::write_doc(app, cmds, std::path::PathBuf::from("/loop/a.md"), "a\n".into()));
    (app, Start { first: cmds, ..Start::default() })
}

/// The quit key, read now.
fn quit_key() -> Input {
    Input { event: Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)), read: Instant::now() }
}

// WRITE-7, R2C-8 (S76-2, E3, Q2c): a quit of the loop with a write that never ends ends within one
// time limit, though the steps of the quit make the loop call the exit twice: a terminal of the
// model makes the quit ask the runtime for the facts of the terminals after the first wait. The
// exit names what it gave up.
#[tokio::test]
async fn a_quit_of_the_loop_ends_within_one_limit() {
    let (mut app, mut start) = writing();
    // A shell in the model, with no program: its command to start is not done.
    let ((), _start_the_shell) = crate::core::app::step::run(&mut app, |app, cmds| drop(crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::OpenShell { i: 0, root: std::path::PathBuf::from("/loop") }))));
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    keys_tx.send(quit_key()).unwrap();
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(TestBackend::new(80, 24)).unwrap(), std::io::sink()), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(EXIT_LIMIT + Duration::from_secs(3), run).await.expect("the loop ends");
    assert!(ended.is_ok(), "{ended:?}");
    assert!(begun.elapsed() < EXIT_LIMIT + Duration::from_millis(1500), "one limit for the quit: {:?}", begun.elapsed());
    assert!(start.given_up.as_deref().is_some_and(|why| why.contains("a.md")), "{:?}", start.given_up);
}

/// A terminal whose writer panics at its first frame.
struct Panics(TestBackend);

impl ratatui::backend::Backend for Panics {
    type Error = <TestBackend as ratatui::backend::Backend>::Error;

    fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(&mut self, _: I) -> Result<(), Self::Error> {
        panic!("the terminal of the test breaks");
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.0.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.0.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.0.clear()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        self.0.clear_region(clear_type)
    }
    fn size(&self) -> Result<Size, Self::Error> {
        self.0.size()
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.0.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        self.0.flush()
    }
}

// WRITE-7, FRAME-1, R2C-8 (S76-10, E9): a writer of the frames that stops ends the loop; the way
// out ends the executor within the limit and names the write that it gave up, so that the last
// sync of the notes waits.
#[tokio::test]
async fn a_writer_that_stops_ends_the_loop_within_the_limit() {
    let (mut app, mut start) = writing();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        // A key after the first frame: the loop draws again, and finds the writer gone.
        std::thread::sleep(Duration::from_millis(300));
        let _ = keys_tx.send(Input { event: Event::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)), read: Instant::now() });
        std::thread::sleep(Duration::from_secs(10));
    });
    let begun = Instant::now();
    let run = run_on((ratatui::Terminal::new(Panics(TestBackend::new(80, 24))).unwrap(), std::io::sink()), &mut app, &mut keys, &mut start, begin_never);
    let ended = tokio::time::timeout(EXIT_LIMIT + Duration::from_secs(3), run).await.expect("the loop ends");
    assert!(ended.is_err(), "the loop ends with the failure");
    assert!(begun.elapsed() < EXIT_LIMIT + Duration::from_millis(1500), "{:?}", begun.elapsed());
    assert!(start.given_up.as_deref().is_some_and(|why| why.contains("a.md")), "{:?}", start.given_up);
}
