//! A probe of #216, only on the branch `ci/macos-probe`: the raw bytes that the recorder of each
//! shell gets, the writes and the resizes of its terminal, and the result of each command.
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// One step that the recorder of a terminal saw, with the microseconds since its start.
#[derive(Clone, Debug)]
pub enum Event {
    /// The bytes of one read of the terminal, and the phase of the recorder before them.
    Chunk(u128, &'static str, Vec<u8>),
    /// zendo put a command into the shell (`Recorder::run`).
    Run(u128),
    /// The user pressed `enter` (`Recorder::enter`).
    Enter(u128),
    /// Bytes for the program.
    Write(u128, Vec<u8>),
    /// The terminal got a new size (rows, columns).
    Resize(u128, u16, u16),
    /// The prompt was ready for a command of zendo: the size of the screen (rows, columns) and the
    /// column of the cursor.
    Put(u128, u16, u16, u16),
}

/// The end of one command: what the recorder held, and the text of its result.
#[derive(Clone, Debug)]
pub struct Record {
    pub command: String,
    pub sent: String,
    pub events: Vec<Event>,
    pub out: Vec<u8>,
    pub text: String,
}

static RECORDS: Mutex<Vec<Record>> = Mutex::new(Vec::new());

/// 0: a command goes in one write; 1: in two writes, the first up to the last column of the row
/// of the prompt; 2: the same, one character later.
pub static SPLIT: AtomicUsize = AtomicUsize::new(0);

pub fn split() -> usize {
    SPLIT.load(Ordering::SeqCst)
}

pub fn push(r: Record) {
    RECORDS.lock().unwrap().push(r);
}

/// The records since the last take.
pub fn take() -> Vec<Record> {
    std::mem::take(&mut *RECORDS.lock().unwrap())
}

/// The microseconds since `start`, which the first call sets.
pub fn since(start: &mut Option<Instant>) -> u128 {
    start.get_or_insert_with(Instant::now).elapsed().as_micros()
}
