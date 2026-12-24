//! The reads of the files of the hooks by the thread of a terminal.
use super::{
    Arc, Duration, Hooks, Instant, Ordering, OwnedFd, READ_ANYWAY, Shared, State, Tell, Teller,
    foreground, runs_a_command,
};
use crate::session::screen::Replies;
use crate::text::hooks::EVENTS;
use std::io::pipe;
use std::os::fd::AsFd;
use std::sync::Mutex;
use std::time::SystemTime;
use std::{fs, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

// ATTN-1, ASYNC-1 (S81-54): a hook that writes a word of the same size within one tick of the
// clock of the file system leaves the size and the time of the file as they were: the thread reads
// the file at every tenth look too, so the new word still comes.
#[test]
fn a_word_of_the_same_size_at_the_same_time_still_comes() {
    let dir = test_folder::temp("zendo-teller-same");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let state = dir.join("1.state");
    let write = |word: &str, at: SystemTime| {
        fs::write(&state, word).unwrap();
        fs::File::options()
            .write(true)
            .open(&state)
            .unwrap()
            .set_modified(at)
            .unwrap();
    };
    let at = SystemTime::now() - Duration::from_secs(60);
    write("works", at);
    let hooks = Hooks {
        state: state.clone(),
        inbox: None,
    };
    let mut teller = Teller::new(
        (false, Instant::now()),
        Tell::nowhere(),
        Some(hooks),
        None,
        Arc::default(),
    );
    assert_eq!(teller.hooks().0, Some(State::Works));
    write("waits", at);
    let words: Vec<Option<State>> = (0..READ_ANYWAY)
        .map(|_| {
            teller.looks = teller.looks.wrapping_add(1);
            teller.hooks().0
        })
        .collect();
    assert!(words.contains(&Some(State::Waits)), "{words:?}");
    let _ = fs::remove_dir_all(&dir);
}

// ASYNC-1, TERM-18, SESSIONS-6: a look that reads the screen says that it waits for it, so that
// the reader of a program that floods its terminal gives way. While the reader holds the screen,
// the look waits as a waiting thread; without that the reader takes the lock again and again, the
// change *busy* of the look does not come, and a quit stops the command without the question.
#[test]
fn a_look_at_the_screen_lets_the_reader_give_way() {
    use std::num::NonZeroU16;
    let (rows, cols) = (NonZeroU16::new(4).unwrap(), NonZeroU16::new(20).unwrap());
    let parser = vt100::Parser::new_with_callbacks(rows, cols, 0, Replies::default());
    let screen = Arc::new(Shared {
        parser: Mutex::new(parser),
        waiting: Default::default(),
    });
    let file: OwnedFd = fs::File::open("/dev/null").unwrap().into();
    let mut teller = Teller::new(
        (true, Instant::now()),
        Tell::nowhere(),
        None,
        None,
        Arc::default(),
    );
    let looks = teller.looks();
    // The reader is in the middle of its output.
    let held = screen.parser.lock().unwrap();
    let seen = Arc::clone(&screen);
    let look = thread::spawn(move || teller.look(&file, &seen, Instant::now()));
    waits::wait_until("the look says that it waits for the screen", || {
        screen.waiting.load(Ordering::SeqCst) == 1
    });
    drop(held);
    look.join().unwrap();
    assert_eq!(looks.load(Ordering::SeqCst), 1, "the look ended");
}

// TERM-18, FAIL-1: a shell runs a command when the foreground group of its terminal is not the
// shell. A look that cannot read the group, or a shell without a pid, tells nothing, so the quit
// keeps what the thread of the terminal saw last and does not take the shell for free.
#[test]
fn a_look_without_the_group_or_the_pid_tells_nothing() {
    assert_eq!(
        runs_a_command(Some(42), Some(42)),
        Some(false),
        "the shell is in the foreground"
    );
    assert_eq!(
        runs_a_command(Some(43), Some(42)),
        Some(true),
        "a command is in the foreground"
    );
    assert_eq!(runs_a_command(None, Some(42)), None, "no group");
    assert_eq!(runs_a_command(Some(43), None), None, "no pid");
}

// TERM-18, FAIL-1: the look at the foreground group of a terminal, which the thread of the terminal,
// the look of the quit and the end of the exit share, tells nothing for a file that is no terminal.
#[test]
fn a_file_that_is_no_terminal_has_no_foreground_group() {
    let (reader, _writer) = pipe().expect("a pipe");
    assert_eq!(foreground(reader.as_fd()), None);
}

// ATTN-1: each state word that `text::hooks` writes in the file of a session is read back as the
// state with the same word (the writer, the reader and `State::word` agree).
#[test]
fn each_word_that_the_hooks_write_is_read_back() {
    let dir = test_folder::temp("zendo-teller-words");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let state = dir.join("1.state");
    for (event, word) in EVENTS {
        fs::write(&state, word).unwrap();
        let read = super::hook_state(&state);
        assert_eq!(read.map(State::word), Some(word), "{event}");
    }
    let _ = fs::remove_dir_all(&dir);
}
