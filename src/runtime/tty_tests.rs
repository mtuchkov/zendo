//! The terminal of the writer of the frames on a pipe that nobody reads.
use super::{Arc, Duration, File, Given, Instant, Tty};
use std::io::Write;
use std::io::Read;

/// A pipe whose ends do not block, as the terminal of a `Tty` that holds `given`, and its other
/// end.
fn piped(given: &Given) -> (Tty, std::io::PipeReader) {
    let (reader, writer) = std::io::pipe().unwrap();
    let file = File::from(std::os::fd::OwnedFd::from(writer));
    rustix::fs::fcntl_setfl(&file, rustix::fs::OFlags::NONBLOCK).unwrap();
    rustix::fs::fcntl_setfl(&reader, rustix::fs::OFlags::NONBLOCK).unwrap();
    (Tty { file: Arc::new(file), given: Arc::clone(given) }, reader)
}

/// What waits in the pipe now.
fn drain(reader: &mut std::io::PipeReader) -> usize {
    let mut bytes = vec![0; 1 << 16];
    std::iter::from_fn(|| reader.read(&mut bytes).ok().filter(|n| *n > 0)).sum()
}

#[test]
fn a_terminal_that_does_not_read_does_not_hold_the_way_back() {
    // FAIL-8 (S81-1): the writer waits for a terminal that does not read outside the lock of the
    // terminal: the way back gets the lock at once, and after it no byte of the writer goes out.
    // The time of the way back is a bound: a run over it runs again.
    crate::testing::within_three_runs_now(|| {
        let given = Given::default();
        let (mut tty, mut reader) = piped(&given);
        let (wrote, ended) = std::sync::mpsc::channel();
        std::thread::spawn(move || drop(wrote.send(tty.write_all(&vec![b'x'; 1 << 20]))));
        crate::testing::waits::wait_until("the writer fills the pipe and waits outside the lock", || given.waited());
        let start = Instant::now();
        let back = given.give_back(Duration::from_secs(2));
        let took = start.elapsed();
        assert!(back.is_some(), "the way back gets the lock");
        drop(back);
        let before = drain(&mut reader);
        assert!(before > 0, "the writer filled the pipe");
        let ended = ended.recv_timeout(crate::testing::waits::WITHIN).expect("the writer stops at the way back");
        assert!(ended.is_err(), "the writer stops at the way back");
        // The writer returned: no write of it comes after the drain.
        assert_eq!(drain(&mut reader), 0, "no byte after the way back");
        crate::testing::over("the way back waits for one write at most", took, Duration::from_millis(100))
    });
}
