use super::{
    Check, Failure, MAX_READ, News, Path, Range, SeekFrom, Stamp, perform, read_range, scan, stamp,
};
use crate::core::app::SafeCmd;
use crate::core::app::query;
use crate::core::app::testing;
use crate::core::app::{App, Cmd, Focus, Latest, Msg, PointerMsg, step};
use crate::core::docs::News as Docs;
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::core::shared::FileRequest;
use crate::core::shared::large_doc::{Move, Part};
use crate::core::shared::large_read;
use crate::core::shared::large_read::Scan;
use crate::core::shared::library_io;
use crate::core::shared::read_place;
use crate::core::{docs, ui};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::runtime::Executor;
use crate::runtime::perform;
use crate::runtime::platform::abort;
use crate::runtime::platform::clock;
use crate::runtime::platform::test_app;
use crate::text::decor::Decor;
use crate::text::windows;
use crate::text::windows::{Kind, Read};
use ratatui::backend::TestBackend;
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Seek;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::{fs, iter, path, thread};
use tokio::sync::mpsc;
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;
use zendo_test_support::testing::waits::Signal;

/// A folder of the test with the file `doc.md` that holds `text`.
fn file_with(name: &str, text: &str) -> PathBuf {
    let folder = test_folder::temp(name);
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("doc.md");
    fs::write(&path, text).unwrap();
    path
}

/// What a read of `scan` checks, for the bytes `bytes`.
fn check_of(scan: &Scan, bytes: &Range<u64>) -> Check {
    let block = scan.index.block();
    let (first, last) = (bytes.start / block, bytes.end.div_ceil(block));
    Check {
        stamp: scan.stamp,
        block,
        first,
        sums: scan.sums[first as usize..last as usize].to_vec(),
    }
}

fn scanned(path: &Path) -> Scan {
    scan(path, None, &[]).unwrap().scan
}

/// The text of a read of `bytes`, of a file that did not grow.
fn read_of(path: &Path, scan: &Scan, bytes: Range<u64>) -> Result<Vec<u8>, Failure> {
    let check = check_of(scan, &bytes);
    read_range(path, bytes, &check).map(|(text, grown)| {
        assert!(!grown, "the file did not grow");
        text
    })
}

// A6b draft (read off the loop): a read gives the bytes of its range and only them, while the
// file is the file of the scan.
#[test]
fn a_read_gives_the_bytes_of_its_range() {
    let path = file_with("zendo-range-read", "one\ntwo\nthree\n");
    let scan = scanned(&path);
    assert_eq!((scan.index.lines(), scan.stamp.len), (3, 14));
    assert_eq!(read_of(&path, &scan, 0..14).unwrap(), b"one\ntwo\nthree\n");
    assert_eq!(read_of(&path, &scan, 4..8).unwrap(), b"two\n");
}

// A6b draft (read off the loop), A6W-23: a read past the end of the scan is a defect of the plan:
// it answers `Past` before any IO, also for a range too large to hold; a read inside the scan that
// ends short is a change.
#[test]
fn a_read_past_the_end_is_refused() {
    let path = file_with("zendo-range-read-short", "one\ntwo\n");
    let scan = scanned(&path);
    let check = check_of(&scan, &(0..8));
    assert_eq!(
        read_range(&path, 4..12, &check),
        Err(Failure::Past { end: 12, len: 8 })
    );
    assert_eq!(
        read_range(&path, 0..1 << 44, &check),
        Err(Failure::Past {
            end: 1 << 44,
            len: 8
        })
    );
    let longer = Check {
        stamp: Stamp {
            len: 12,
            ..scan.stamp
        },
        ..check.clone()
    };
    assert_eq!(read_range(&path, 4..12, &longer), Err(Failure::Changed));
    let huge = Check {
        stamp: Stamp {
            len: MAX_READ + 10,
            ..scan.stamp
        },
        ..check
    };
    assert_eq!(
        read_range(&path, 0..MAX_READ + 1, &huge),
        Err(Failure::Past {
            end: MAX_READ + 1,
            len: MAX_READ + 10
        }),
        "a range longer than a read"
    );
}

// A6b draft (read off the loop), A6W-30: a file that another program wrote in place after the scan
// answers `Changed`, not the bytes of the new text, also when it got longer.
#[test]
fn a_file_changed_after_the_scan_answers_changed() {
    let path = file_with("zendo-range-read-changed", "one\ntwo\n");
    let scan = scanned(&path);
    fs::write(&path, "ONE\nTWO\nthree\n").unwrap();
    assert_eq!(
        read_range(&path, 0..8, &check_of(&scan, &(0..8))),
        Err(Failure::Changed)
    );
}

// A6b draft (read off the loop), A6W-22: a rewrite of the same size whose stamp the scan cannot
// tell apart, as in one tick of the clock of the file system, is seen by the sums of the blocks.
#[test]
fn a_rewrite_with_the_same_stamp_answers_changed() {
    let path = file_with("zendo-range-read-same-stamp", "one\ntwo\n");
    let mut scan = scanned(&path);
    fs::write(&path, "one\nTWO\n").unwrap();
    scan.stamp = stamp(&fs::metadata(&path).unwrap());
    assert_eq!(read_of(&path, &scan, 0..8), Err(Failure::Changed));
}

// A6b draft (read off the loop), A6W-2, A6W-22: a change that keeps the size and sets the time of
// change back is seen by the time of the change of the inode.
#[cfg(unix)]
#[test]
fn a_change_with_the_old_time_answers_changed() {
    let path = file_with("zendo-range-read-same-size", "one\ntwo\n");
    let scan = scanned(&path);
    // The write again until the clock of the file system moves the time of the change of the
    // inode, which no call sets back.
    waits::wait_until("the time of the change of the inode moves", || {
        fs::write(&path, "one\ntwo\n").unwrap();
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(scan.stamp.modified.unwrap())
            .unwrap();
        stamp(&fs::metadata(&path).unwrap()).changed != scan.stamp.changed
    });
    let check = Check {
        sums: Vec::new(),
        ..check_of(&scan, &(0..8))
    };
    assert_eq!(
        read_range(&path, 0..8, &check).err(),
        Some(Failure::Changed)
    );
}

// A6b draft (read off the loop), A6W-2: a file that a rename put in the place of the scanned one
// is another file, also with the same size and time of change. The rename keeps the device: the
// test covers the inode only (A6W-32).
#[cfg(unix)]
#[test]
fn a_file_put_in_place_by_a_rename_answers_changed() {
    let path = file_with("zendo-range-read-renamed", "one\ntwo\n");
    let mut scan = scanned(&path);
    let other = path.with_file_name("other.md");
    fs::write(&other, "one\ntwo\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&other)
        .unwrap()
        .set_modified(scan.stamp.modified.unwrap())
        .unwrap();
    fs::rename(&other, &path).unwrap();
    let now = stamp(&fs::metadata(&path).unwrap());
    scan.stamp.changed = now.changed;
    assert_eq!(read_of(&path, &scan, 0..8), Err(Failure::Changed));
}

// A6b draft (read off the loop), A6W-24: a file that is not there fails its scan, and a read of
// it is a change, so that the owner scans and tells the failure.
#[test]
fn a_missing_file_fails() {
    let folder = test_folder::temp("zendo-range-read-missing");
    let path = folder.join("gone.md");
    assert!(matches!(scan(&path, None, &[]), Err(Failure::Failed(_))));
    let check = Check {
        stamp: Stamp {
            len: 4,
            ..Stamp::default()
        },
        block: 64,
        ..Check::default()
    };
    assert_eq!(
        read_range(&path, 0..4, &check).err(),
        Some(Failure::Changed)
    );
}

// A6b draft (read off the loop), A6W-32: the stamp names the device and the inode of the file.
#[cfg(unix)]
#[test]
fn the_stamp_names_the_device_and_the_inode() {
    use std::os::unix::fs::MetadataExt;
    let path = file_with("zendo-range-read-stamp", "one\n");
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(
        stamp(&metadata).file,
        Some((metadata.dev(), metadata.ino()))
    );
}

// A6b draft (read off the loop), A6W-32: a file of the same inode on another device is another
// file.
#[cfg(unix)]
#[test]
fn a_file_of_another_device_answers_changed() {
    let path = file_with("zendo-range-read-device", "one\ntwo\n");
    let mut scan = scanned(&path);
    scan.stamp.file = scan.stamp.file.map(|(device, inode)| (device + 1, inode));
    assert_eq!(read_of(&path, &scan, 0..8), Err(Failure::Changed));
}

// A6b draft (read off the loop), A6W-31: a read of a file that grew since the scan is no change:
// it gives the bytes of its range and tells that the file grew; a file that got shorter changed.
#[test]
fn a_read_of_a_grown_file_tells_it() {
    let path = file_with("zendo-range-read-grown", "one\ntwo\n");
    let scan = scanned(&path);
    {
        use std::io::Write;
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"three\n")
            .unwrap();
    }
    assert_eq!(
        read_range(&path, 4..8, &check_of(&scan, &(4..8))),
        Ok((b"two\n".to_vec(), true))
    );
    fs::write(&path, "one\n").unwrap();
    assert_eq!(
        read_range(&path, 0..4, &check_of(&scan, &(0..4))),
        Err(Failure::Changed)
    );
}

// A6b draft (read off the loop), A6W-21, TICKET-10: a read whose task the core cancelled stops
// before its next block.
#[test]
fn a_cancelled_read_stops() {
    let path = file_with("zendo-range-read-stop", "one\ntwo\n");
    let scan = scanned(&path);
    let flag = Arc::new(AtomicBool::new(true));
    let answer = abort::running(Some(flag), || {
        read_range(&path, 0..8, &check_of(&scan, &(0..8)))
    });
    assert_eq!(
        answer,
        Err(Failure::Failed("the read was cancelled".into()))
    );
}

// A6b draft (read off the loop), A6W-27, COMP-6: `docs::Cmd::Large` goes through the commands of the
// runtime (`perform`) and answers with its document, its ticket and its read, in the message of
// the docs group, which gives it to the large documents.
#[test]
fn a_command_answers_through_the_runtime() {
    let path = file_with("zendo-range-read-command", "one\ntwo\n");
    let ticket = Latest::<()>::default().start().0;
    let context = perform::Context::default();
    let index = Cmd::docs(large_read::Cmd::Index {
        doc: 7,
        ticket,
        path: path.clone(),
        known: None,
        held: Vec::new(),
    });
    let [
        Msg::Docs(Docs::Large(News::Indexed {
            doc: 7,
            ticket: indexed,
            answer: Ok(scan),
            grown: false,
            more: false,
        })),
    ] = &perform::perform(index, &context)[..]
    else {
        panic!("no index")
    };
    assert_eq!((*indexed, scan.index.lines()), (ticket, 2));
    let read = Read {
        kind: Kind::Head,
        bytes: 0..8,
    };
    let check = Box::new(check_of(scan, &read.bytes));
    let command = Cmd::docs(large_read::Cmd::Read {
        doc: 7,
        part: Part::Head,
        ticket,
        path,
        read: read.clone(),
        check,
    });
    let answer = perform::perform(command, &context);
    assert!(
        matches!(&answer[..], [Msg::Docs(Docs::Large(News::Read { doc: 7, part: Part::Head, ticket: t, read: r, answer: Ok(text), grown: false }))] if *t == ticket && *r == read && text == b"one\ntwo\n"),
        "{answer:?}"
    );
}

/// The test of the cancel through the executor saw its stop flag set.
static SAW_STOP: AtomicBool = AtomicBool::new(false);
/// The read of the test of the cancel through the executor runs.
static READ_RUNS: Signal = Signal::new();

/// A read that runs until its task is cancelled, or for twice `WITHIN`: it looks at its stop flag
/// between its steps, as a read of a large document does.
fn read_until_stopped(_: Cmd, _: &perform::Context) -> Vec<Msg> {
    READ_RUNS.set();
    let until = Instant::now() + waits::WITHIN * 2;
    while !abort::stopped() && Instant::now() < until {
        thread::sleep(Duration::from_millis(2));
    }
    SAW_STOP.store(abort::stopped(), Ordering::SeqCst);
    vec![Msg::Tick]
}

// A6b draft (read off the loop), A6W-21, A6W-27, TICKET-8: a cancel of the core reaches a read
// of a large document that runs on its thread: the read stops, and its answer is dropped.
#[tokio::test]
async fn a_cancel_stops_a_read_that_runs() {
    SAW_STOP.store(false, Ordering::SeqCst);
    let (results, mut answers) = mpsc::unbounded_channel();
    let mut executor =
        Executor::start_with(read_until_stopped, perform::Context::default(), results);
    let ticket = Latest::<()>::default().start().0;
    let read = Read {
        kind: Kind::Place,
        bytes: 0..8,
    };
    let command = large_read::Cmd::Read {
        doc: 1,
        part: Part::Place,
        ticket,
        path: "/nowhere/big.md".into(),
        read,
        check: Box::default(),
    };
    let task = Cmd::docs(command.clone())
        .task()
        .expect("the task of the read")
        .0;
    executor.run(Cmd::docs(command));
    READ_RUNS.wait("the read runs");
    executor.run(Cmd::Safe(SafeCmd::Cancel(task, ticket)));
    // The read ends, and each answer of it is in the results.
    let mut answered = Vec::new();
    executor
        .drain(&mut answers, |msg| answered.push(format!("{msg:?}")))
        .await;
    assert!(
        answered.is_empty(),
        "the answer of a cancelled read is dropped: {answered:?}"
    );
    assert!(SAW_STOP.load(Ordering::SeqCst), "the read saw its stop");
    executor.finish(waits::WITHIN);
}

/// The lines of the file of the A6W-40 tests: 1,300 lines of 1,000 bytes, about 20 blocks.
fn log_lines(lines: usize) -> String {
    (0..lines)
        .map(|n| format!("{n:06} {}\n", "x".repeat(992)))
        .collect()
}

/// The windows of the A6W-40 tests: a head and a tail of one block each, and a place round the
/// view; block 9 is in no window.
const LOG: windows::Shape = windows::Shape {
    budget: 8 * windows::BLOCK,
    margin: 4,
};

/// The docs group of the A6W-40 tests: its large documents open windows of the margin of `LOG`.
fn group() -> docs::Docs {
    testing::docs_with_large_margin(LOG.margin)
}

fn send(docs: &mut docs::Docs, msg: docs::Msg) -> Vec<docs::Out> {
    docs.update(msg, clock::now())
}

/// Opens the file `path` in the read view of `docs`, 10 lines high, as the note pane does: the
/// library opens it as a large document, which becomes the current one, and what the large
/// documents ask first.
fn open(docs: &mut docs::Docs, path: &Path) -> (u64, Vec<docs::Out>) {
    let asked = send(docs, docs::Msg::library_open(path.to_path_buf()));
    let ticket = asked.iter().find_map(|out| match out {
        docs::Out::Library(library_io::Out::Open { ticket, .. }) => Some(*ticket),
        _ => None,
    });
    let opened = library_io::News::LargeOpened {
        ticket: ticket.expect("the open of the file"),
        path: path.to_path_buf(),
        budget: LOG.budget,
        height: 10,
    };
    let outs = send(docs, docs::Msg::News(Docs::Library(opened)));
    let doc = outs.iter().find_map(|out| match out {
        docs::Out::Do(docs::Cmd::Large(large_read::Cmd::Index { doc, .. })) => Some(*doc),
        _ => None,
    });
    (doc.expect("the scan of the open"), outs)
}

/// The view of the read view shows the lines `view`, as a move of the note pane does.
fn show(docs: &mut docs::Docs, view: Range<usize>) -> Vec<docs::Out> {
    // The cursor in the middle of the view: the view keeps its margin round the cursor.
    let to = Move::To {
        top: Some(view.start),
        row: view.start + view.len() / 2,
    };
    send(docs, docs::Msg::large_move(to, view.len()))
}

/// The watch of the disk tells that the file of the view changed.
fn touch(docs: &mut docs::Docs) -> Vec<docs::Out> {
    send(docs, docs::Msg::large_touched())
}

/// Runs the commands of the large documents among `outs` and the commands of their answers
/// through the runtime, as the executor does, with `before` before each read; a cancel drops the
/// command that waits. Gives the commands run, `limit` at most.
fn drive(
    docs: &mut docs::Docs,
    outs: Vec<docs::Out>,
    limit: usize,
    mut before: impl FnMut(),
) -> usize {
    let mut queue: VecDeque<docs::Out> = outs.into();
    let mut run = 0;
    while let Some(out) = queue.pop_front().filter(|_| run < limit) {
        match out {
            docs::Out::Do(docs::Cmd::Large(ask)) => {
                if matches!(ask, large_read::Cmd::Read { .. }) {
                    before();
                }
                run += 1;
                let news = perform(ask, path::Path::new("/nonexistent-locks"));
                queue.extend(send(docs, docs::Msg::News(Docs::Large(news))));
            }
            docs::Out::Cancel { task, ticket } => queue.retain(|out| !matches!(out, docs::Out::Do(cmd @ docs::Cmd::Large(_)) if cmd.task() == Some((task, ticket)))),
            _ => {}
        }
    }
    run
}

/// The lines `lines` of the file at `path` as it is now.
fn lines_of(path: &Path, lines: Range<usize>) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(lines.start)
        .take(lines.len())
        .map(String::from)
        .collect()
}

/// The rows of the view of `docs`, `height` lines from its top, as the screen draws them, and the
/// words of the last failure of its document.
fn drawn(docs: &docs::Docs, height: usize) -> (Vec<String>, String) {
    use crate::core::shared::large_draw::Row;
    let word = |row: Row| match row {
        Row::Text(text) | Row::Cut(text) => text,
        other => format!("{other:?}"),
    };
    let draw = docs
        .large_draw(height, 1000)
        .expect("the view of the current document");
    (draw.rows.into_iter().map(word).collect(), draw.failed)
}

fn append_line(path: &Path, n: usize) {
    use std::io::Write;
    OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(format!("{n:06} {}\n", "x".repeat(992)).as_bytes())
        .unwrap();
}

/// Writes `text` over the bytes of the file from `at`, in place: the inode stays.
fn write_at(path: &Path, at: u64, text: &[u8]) {
    use std::io::Write;
    let mut file = OpenOptions::new().write(true).open(path).unwrap();
    file.seek(SeekFrom::Start(at)).unwrap();
    file.write_all(text).unwrap();
}

/// Rewrites four bytes at `at` in place as newlines, in a file of `lines` lines that grows by a
/// line before each read, with the view on `view`: the commands run until the view shows its
/// lines, fewer than `limit`.
fn rewrite_while_growing(name: &str, (lines, at): (usize, u64), view: Range<usize>, limit: usize) {
    let path = file_with(name, &log_lines(lines));
    let mut docs = group();
    let (_, cmds) = open(&mut docs, &path);
    assert!(drive(&mut docs, cmds, 50, || {}) < 50);
    write_at(&path, at, b"\n\n\n\n");
    let mut lines = lines;
    let mut grow = || {
        append_line(&path, lines);
        lines += 1;
    };
    let shown = show(&mut docs, view.clone());
    let run = drive(&mut docs, shown, 200, &mut grow);
    assert!(
        run < limit,
        "scans and reads without an end: {run} commands"
    );
    let (rows, failed) = drawn(&docs, view.len());
    assert_eq!(failed, "");
    assert_eq!(
        rows,
        lines_of(&path, view),
        "the numbers of the lines after the rewrite"
    );
}

// A6b draft (read off the loop), A6W-40: a rewrite in place of a block that no window holds, in a
// file that grows before each read, ends: the scan after the read that saw the change checks the
// block of that read, and the view shows the new text with the line numbers of the file.
#[test]
fn a_rewritten_block_in_a_growing_file_ends() {
    rewrite_while_growing(
        "zendo-range-read-rewrite-grows",
        (1300, 600_100),
        640..642,
        16,
    );
}

// A6b draft (read off the loop), A6W-40, A6W-53: the same for block 30 of 40, which the spot
// reaches only in its fourth scan: the check of the bytes of the read that saw the change ends it
// at the first scan, in 8 commands (a scan, three reads, a scan, three reads).
#[test]
fn a_rewritten_late_block_in_a_growing_file_ends() {
    rewrite_while_growing(
        "zendo-range-read-rewrite-late",
        (2600, 1_970_100),
        1990..1992,
        12,
    );
}

// A6b draft (read off the loop), A6W-41: a rewrite in place of a block that no window holds, plus
// an append, while the view stays at the tail: each scan checks the budget of the blocks between
// the windows, in turn, and finds the change after `ceil(blocks / budget)` scans at most (20
// blocks, a budget of 8 blocks: 3 scans), so the line numbers are the numbers of the file.
#[test]
fn a_rewrite_between_the_windows_is_found_by_the_next_scan() {
    let path = file_with("zendo-range-read-rewrite-between", &log_lines(1300));
    let mut docs = group();
    let (_, cmds) = open(&mut docs, &path);
    assert!(drive(&mut docs, cmds, 50, || {}) < 50);
    let shown = show(&mut docs, 1290..1300);
    assert!(drive(&mut docs, shown, 50, || {}) < 50);
    write_at(&path, 600_100, b"\n\n\n\n");
    for line in 1300..1303 {
        append_line(&path, line);
        let touched = touch(&mut docs);
        assert!(drive(&mut docs, touched, 50, || {}) < 50);
        let shown = show(&mut docs, 1290..1300);
        assert!(drive(&mut docs, shown, 50, || {}) < 50);
    }
    assert_eq!(docs.large_lines(), Some(1307));
    assert_eq!(drawn(&docs, 10).0, lines_of(&path, 1290..1300));
}

/// For each line of `lines`: its append, a touch of the watch, and a view at the tail.
fn grow_and_touch(docs: &mut docs::Docs, path: &Path, lines: Range<usize>) {
    for line in lines {
        append_line(path, line);
        let touched = touch(docs);
        assert!(drive(docs, touched, 50, || {}) < 50);
        let shown = show(docs, line - 10..line);
        assert!(drive(docs, shown, 50, || {}) < 50);
    }
}

// A6b draft (read off the loop), A6W-41, A6W-50: in a file that grows before each scan, the spot
// goes round the old length and starts from 0 again: a rewrite after the spot passed the end is
// found within 3 scans (20 blocks, a budget of 8 blocks).
#[test]
fn a_rewrite_after_the_spot_passed_the_end_is_found() {
    let path = file_with("zendo-range-read-spot-round", &log_lines(1300));
    let mut docs = group();
    let (_, cmds) = open(&mut docs, &path);
    assert!(drive(&mut docs, cmds, 50, || {}) < 50);
    grow_and_touch(&mut docs, &path, 1300..1304);
    write_at(&path, 600_100, b"\n\n\n\n");
    grow_and_touch(&mut docs, &path, 1304..1307);
    let file = fs::read_to_string(&path).unwrap().lines().count();
    assert_eq!(docs.large_lines(), Some(file));
}

/// The app with the file `name` of `text` in the folder of `context` open in read mode on a
/// screen of 100 by 30: the open, the scan and each read done by the runtime of `context`.
fn opened_from_disk(context: &perform::Context, name: &str, text: &str) -> App {
    let path = context.root.join(name);
    fs::write(&path, text).unwrap();
    let mut app = test_app::app();
    let cmds = step::update(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
        clock::now(),
    );
    perform_all(&mut app, context, cmds);
    let open = PlainMsg::Library(LibraryPlain::Request(FileRequest::OpenFile(path)));
    let mut cmds = step::update(&mut app, Msg::docs(open), clock::now());
    cmds.extend(step::update(
        &mut app,
        Msg::Mouse(PointerMsg::Focus(Focus::Note)),
        clock::now(),
    ));
    perform_all(&mut app, context, cmds);
    app
}

/// Does each open, scan and read among `cmds` through the runtime of `context`, and those of
/// their answers.
fn perform_all(app: &mut App, context: &perform::Context, mut cmds: Vec<Cmd>) {
    while let Some(cmd) = cmds.pop() {
        if matches!(
            cmd,
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { .. }))
                | Cmd::Docs(docs::Cmd::Large(_))
        ) {
            for msg in perform::perform(cmd, context) {
                cmds.extend(step::update(app, msg, clock::now()));
            }
        }
    }
}

/// The rows of the screen of 100 by 30 of `app`.
fn screen(app: &mut App) -> Vec<String> {
    let mut terminal = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|f| {
            drop(ui::draw(
                f,
                app,
                clock::now(),
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();
    (0..30)
        .map(|y| {
            (0..100)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// Whether the screen shows the text of the file and no number: the lines of the file of the
/// test have no digit, so a number on the screen is a line number.
fn text_with_no_number(app: &mut App) -> bool {
    let rows = screen(app);
    rows.iter()
        .any(|row| row.contains("fn alpha()") || row.contains("fn gamma()"))
        && !rows
            .iter()
            .any(|row| row.contains("loading…") || row.chars().any(|c| c.is_ascii_digit()))
}

// DOC-34: a code file larger than the budget of its windows shows no line number, also after page
// downs far from its head; the same file held whole shows its line numbers. The budget is lowered
// for the test.
#[test]
fn a_large_document_shows_no_line_numbers() {
    let folder = test_folder::temp("zendo-large-no-line-numbers");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    // The lines after the first 401 differ, with no digit either: the screen shows how far the
    // view went.
    let text: String = iter::repeat_n("fn alpha() { beta(); }\n", 401)
        .chain(iter::repeat_n("fn gamma() { delta(); }\n", 8_000 - 401))
        .collect();
    let mut context = perform::Context::new(folder.clone());
    let mut whole = opened_from_disk(&context, "whole.rs", &text);
    assert!(
        !query::docs(&whole).large_shows()
            && screen(&mut whole)
                .iter()
                .any(|row| row.contains(" 1 fn alpha()")),
        "{:?}",
        screen(&mut whole)
    );
    context.large = 64 << 10;
    let mut large = opened_from_disk(&context, "large.rs", &text);
    assert!(
        query::docs(&large).large_shows(),
        "the file opens from its windows"
    );
    for _ in 0..20 {
        assert!(text_with_no_number(&mut large), "{:?}", screen(&mut large));
        let key = KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE);
        let cmds = step::update(&mut large, Msg::Key(key), clock::now());
        perform_all(&mut large, &context, cmds);
    }
    let rows = screen(&mut large);
    assert!(
        text_with_no_number(&mut large)
            && rows.iter().any(|row| row.contains("fn gamma()"))
            && !rows.iter().any(|row| row.contains("fn alpha()")),
        "past the head window: {:?}",
        screen(&mut large)
    );
    let _ = fs::remove_dir_all(&folder);
}
