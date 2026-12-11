//! The executor alone, with a command that takes as long as the test says.
use std::time::{Duration, Instant};

use tokio::sync::mpsc::unbounded_channel;

use super::{Context, Executor};
use crate::core::app::{Cmd, Msg, Own};

/// A write that takes the milliseconds that its text names, and answers with its text.
fn slow(command: Cmd, _: &Context) -> Vec<Msg> {
    let Cmd::Write { file, text } = command else { panic!("not a write: {command:?}") };
    let text = text.made();
    std::thread::sleep(Duration::from_millis(text.parse().unwrap_or(0)));
    vec![Msg::Wrote { file, failure: Some(text) }]
}

/// The limit of the exit in a test where each command ends long before it.
const LIMIT: Duration = Duration::from_secs(30);

fn write(millis: u64) -> Cmd {
    Cmd::Write { file: Own::State, text: millis.to_string().into() }
}

fn text(msg: Option<Msg>) -> String {
    match msg {
        Some(Msg::Wrote { failure: Some(text), .. }) => text,
        other => panic!("not the answer of a write: {other:?}"),
    }
}

#[tokio::test]
async fn a_command_does_not_hold_its_caller() {
    // ASYNC-1, COMMAND-6: `run` returns at once, and the result comes later as a message.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    let asked = Instant::now();
    executor.run(write(300));
    assert!(asked.elapsed() < Duration::from_millis(100), "the caller waited for the command");
    assert!(answers.try_recv().is_err(), "the command ended at once");
    assert_eq!(text(answers.recv().await), "300");
    executor.finish(LIMIT);
}

#[tokio::test]
async fn writes_end_in_the_order_of_their_requests() {
    // WRITE-1: the first write is the slow one, and its answer still comes first.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    [200, 50, 0].into_iter().for_each(|millis| executor.run(write(millis)));
    let order = [text(answers.recv().await), text(answers.recv().await), text(answers.recv().await)];
    assert_eq!(order, ["200", "50", "0"]);
    executor.finish(LIMIT);
}

/// The read of a test lets go of its thread once the test opens this gate, or after 3 seconds.
static READ_GATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A disk whose read blocks its thread until the test lets it go, and a fake agent that answers
/// the check of the light model at once.
fn blocking_read(command: Cmd, _: &Context) -> Vec<Msg> {
    match command {
        Cmd::Read { .. } => {
            let until = Instant::now() + Duration::from_secs(3);
            while !READ_GATE.load(std::sync::atomic::Ordering::SeqCst) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
            vec![Msg::Wrote { file: Own::State, failure: Some("read".into()) }]
        }
        Cmd::CheckApi(_) => vec![Msg::ApiChecked(None)],
        other => panic!("not a command of the test: {other:?}"),
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_blocking_call_does_not_hold_the_executor() {
    // ASYNC-3: on a runtime with one thread, a read that blocks its thread does not hold the
    // answer of the agent, which comes to the core while the read still blocks.
    READ_GATE.store(false, std::sync::atomic::Ordering::SeqCst);
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(blocking_read, Context::default(), results);
    let file = std::path::PathBuf::from("/blocked/a.md");
    executor.run(Cmd::Read { why: crate::core::app::Why::Tab(file.clone()), source: crate::docs::disk::Source::IsFile(file) });
    let api = crate::agent::api::Api { path: "claude".into(), model: "haiku".into(), effort: None, env: Default::default() };
    executor.run(Cmd::CheckApi(api));
    let first = tokio::time::timeout(Duration::from_secs(2), answers.recv()).await;
    assert!(matches!(first, Ok(Some(Msg::ApiChecked(None)))), "the answer of the agent comes first: {first:?}");
    READ_GATE.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(text(answers.recv().await), "read", "the read ends after the gate opens");
    executor.finish(LIMIT);
}

#[test]
fn the_exit_waits_for_the_writes() {
    // WRITE-7: `finish` returns when each write that was asked for is done.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.run(write(150));
    executor.run(write(0));
    executor.finish(LIMIT);
    assert_eq!([text(answers.try_recv().ok()), text(answers.try_recv().ok())], ["150", "0"]);
}

/// The next look at the disk among the results, within `wait`.
async fn next_look(answers: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>, wait: Duration) -> Option<crate::docs::disk::Seen> {
    let end = tokio::time::Instant::now() + wait;
    loop {
        match tokio::time::timeout_at(end, answers.recv()).await {
            Ok(Some(Msg::DiskSeen(seen))) => return Some(*seen),
            Ok(Some(_)) => {}
            _ => return None,
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_of_the_core_and_the_source_of_the_disk_tell_one_sequence() {
    // SUB-3, TICKET-1: the source of the disk looks first; then a note comes, and a look that the
    // core asked for tells two notes. The note goes: the source tells it, because it compares the
    // disk with the last fact that the core got, also from a look of the core.
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-executor-looks-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let look = crate::docs::disk::Look { root: root.clone(), notes: root.join("docs"), number: 1, ..Default::default() };
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::new(root.clone()), results);
    executor.subscribe(&[crate::core::app::Sub::Disk(look.clone())]);
    let first = next_look(&mut answers, Duration::from_secs(3)).await.expect("the first look of the source");
    assert_eq!(first.notes.0, 1);
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    executor.run(Cmd::LookAtDisk(look));
    let by_core = next_look(&mut answers, Duration::from_secs(3)).await.expect("the look of the core");
    assert_eq!(by_core.notes.0, 2);
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    let told = next_look(&mut answers, Duration::from_millis(2500)).await;
    executor.subscribe(&[]);
    executor.finish(LIMIT);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(told.map(|seen| seen.notes.0), Some(1), "the source tells that the note is gone");
}

/// A read of the clipboard that hangs for six seconds, as a tool of the system that gives no
/// answer; a write as `slow`; each other command answers with its name.
fn hangs(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::ReadClipboard { .. } => {
            std::thread::sleep(Duration::from_secs(6));
            Vec::new()
        }
        Cmd::Write { .. } => slow(command, context),
        other => vec![Msg::Wrote { file: Own::State, failure: Some(format!("{other:?}")) }],
    }
}

fn read_clipboard() -> Cmd {
    Cmd::ReadClipboard { into: crate::core::app::PasteInto::Chat }
}

/// The texts of the answers of the writes that are there now.
fn answered(answers: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>) -> Vec<String> {
    std::iter::from_fn(|| answers.try_recv().ok()).map(|msg| text(Some(msg))).collect()
}

#[test]
fn the_exit_has_a_time_limit_and_loses_no_write() {
    // WRITE-7: a command that only gives an answer hangs in front of two writes. The exit ends
    // within its limit and names the write that did not end in it (S76-2); the writes are done,
    // in their order, on a thread of their own.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(read_clipboard());
    executor.run(write(50));
    executor.run(write(0));
    std::thread::sleep(Duration::from_millis(100));
    let asked = Instant::now();
    assert_eq!(executor.finish(Duration::from_millis(300)), Some("the write of the state of zendo"));
    assert!(asked.elapsed() < Duration::from_millis(1000), "the exit waited {:?} for a read", asked.elapsed());
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(answered(&mut answers), ["50", "0"], "the writes behind the read are done, in their order");
}

#[test]
fn the_exit_does_not_start_a_read_whose_answer_nobody_takes() {
    // WRITE-7: at the exit, a read that waits behind a write is not done; the write is.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(write(200));
    executor.run(read_clipboard());
    executor.run(write(0));
    let asked = Instant::now();
    assert_eq!(executor.finish(LIMIT), None);
    assert!(asked.elapsed() < Duration::from_secs(3), "the exit waited {:?} for a read", asked.elapsed());
    assert_eq!(answered(&mut answers), ["200", "0"]);
}

#[test]
fn the_exit_does_not_give_up_a_write_that_runs() {
    // WRITE-7: a write that still runs after the limit is not lost: the exit names it, so that
    // the screen can say it, and the drop waits for it within the limit.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(write(800));
    executor.run(write(0));
    let asked = Instant::now();
    assert_eq!(executor.finish(Duration::from_millis(100)), Some("the write of the state of zendo"));
    assert!(asked.elapsed() < Duration::from_millis(700), "the limit is over after {:?}", asked.elapsed());
    assert!(answered(&mut answers).is_empty(), "the write still runs");
    // The drop waits for them within the limit.
    drop(executor);
    assert_eq!(answered(&mut answers), ["800", "0"]);
}

#[test]
fn an_executor_that_is_dropped_does_its_writes() {
    // WRITE-7: a way out of the loop with no `finish`, as an error of the draw, loses no write.
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow, Context::default(), results);
    executor.run(write(300));
    executor.run(write(0));
    drop(executor);
    assert_eq!(answered(&mut answers), ["300", "0"]);
}

#[tokio::test]
async fn a_scan_of_the_tree_goes_to_the_source_of_the_tree() {
    // SUB-3, TICKET-1: the executor gives a scan of the tree that the core asked for to the
    // sources, which keep one sequence of the facts of the tree; no thread of a command does it.
    use crate::docs::tree::{Scan, Want};
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-executor-scan-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let scan = Scan { root: root.clone(), want: Want::Under { under: root.clone(), text: false }, notes: None, named: Vec::new() };
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::new(root.clone()), results);
    executor.run(Cmd::ScanTree(scan));
    let answer = tokio::time::timeout(Duration::from_secs(10), answers.recv()).await;
    executor.finish(LIMIT);
    let _ = std::fs::remove_dir_all(&root);
    let Ok(Some(Msg::TreeScanned(found))) = answer else { panic!("not the answer of the sources: {answer:?}") };
    assert_eq!(found.files, vec![std::path::PathBuf::from("docs/a.md")]);
}

#[tokio::test]
async fn the_music_output_comes_to_the_core_by_itself() {
    // LOFI-3, ASYNC-1 (8.5): the core hears that the output of the music opened, with no tick of
    // the loop.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, Context::default(), results);
    executor.run(Cmd::Music(crate::music::Ask::Start(crate::music::Output::Test)));
    let told = answers.try_recv().ok();
    executor.finish(LIMIT);
    assert!(matches!(told, Some(Msg::MusicOutput(true))), "{told:?}");
}

/// As `slow`; a write of the text "boom" panics, as a defect in a command does.
fn bomb(command: Cmd, cx: &Context) -> Vec<Msg> {
    assert!(!matches!(&command, Cmd::Write { text: crate::core::app::cmd::own_text::OwnText::Made(text), .. } if text == "boom"), "a defect in a command");
    slow(command, cx)
}

#[tokio::test]
async fn a_panic_in_an_ordered_command_keeps_the_lane() {
    // COMMAND-2, FAIL-1, WRITE-1: the write that panicked answers with its failure, and the
    // lane does the write behind it.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(bomb, Context::default(), results);
    executor.run(Cmd::Write { file: Own::State, text: "boom".into() });
    executor.run(write(0));
    let wait = Duration::from_secs(5);
    let first = tokio::time::timeout(wait, answers.recv()).await.ok().flatten();
    let second = tokio::time::timeout(wait, answers.recv()).await.ok().flatten();
    executor.finish(LIMIT);
    assert!(text(first).contains("a defect in a command"), "the failure of the write that panicked");
    assert_eq!(text(second), "0", "the write after it");
}

#[tokio::test]
async fn a_panic_in_a_plain_command_gives_an_answer() {
    // COMMAND-2, FAIL-1: a command on a thread of its own that panics sends its failure.
    fn plain(_: Cmd, _: &Context) -> Vec<Msg> {
        panic!("a defect in a read");
    }
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(plain, Context::default(), results);
    executor.run(Cmd::LoadTips { config: Default::default(), profile: None });
    let got = tokio::time::timeout(Duration::from_secs(5), answers.recv()).await;
    executor.finish(LIMIT);
    assert!(matches!(&got, Ok(Some(Msg::CommandFailed { command, error })) if command == "LoadTips" && error.contains("a defect in a read")), "{got:?}");
}

// DOC-3, TICKET-10 (D25-5): the highlight goes through the dedupe of the executor: a frame whose
// window has no checkpoint parses from the top with the text of its ask and colors the window in
// one answer, and the same frame again, which the cache has, starts no parse and gives no answer.
#[tokio::test]
async fn the_highlight_of_a_window_starts_a_parse_only_when_the_cache_needs_one() {
    use crate::text::decor::{Highlight, asks};
    let (results, mut answers) = unbounded_channel();
    let context = Context::default();
    let decor = std::sync::Arc::clone(&context.decor);
    let mut executor = Executor::start_with(super::perform, context, results);
    let lines: String = (0..2_000).map(|i| format!("let x{i} = {i}; // n\n")).collect();
    let mut kept = crate::text::markdown::Kept::code("rs");
    kept.update(&crate::text::markdown::plain(&lines), 80, None);
    let ask = || Cmd::Highlight(Box::new(Highlight::Frame(asks(&kept, 1_950..2_000))));
    executor.run(ask());
    assert!(matches!(answers.recv().await, Some(Msg::Highlighted)), "the window has its colors");
    executor.run(ask());
    assert!(tokio::time::timeout(Duration::from_millis(300), answers.recv()).await.is_err(), "the cache has the window: no answer");
    assert_eq!(decor.lock().unwrap().parses(), 0, "no parse runs");
    executor.finish(LIMIT);
}

/// A write of a document that takes the milliseconds that its body names, and answers with its
/// body; each other command as `slow`.
fn slow_notes(command: Cmd, context: &Context) -> Vec<Msg> {
    let Cmd::WriteNote { path, body, .. } = command else { return slow(command, context) };
    std::thread::sleep(Duration::from_millis(body.parse().unwrap_or(0)));
    vec![Msg::NoteWritten { path, result: Ok(body) }]
}

fn write_note(name: &str, millis: u64) -> Cmd {
    Cmd::WriteNote { path: std::path::PathBuf::from(format!("/notes/{name}.md")), body: millis.to_string().into(), base: None, queued: false, new: false }
}

/// The answers that are there now: the body of a write of a document, the text of another write.
fn answers_now(answers: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>) -> Vec<String> {
    std::iter::from_fn(|| answers.try_recv().ok())
        .filter(|msg| !matches!(msg, Msg::WritesEnded { .. }))
        .map(|msg| match msg {
            Msg::NoteWritten { path, result: Ok(body) } => format!("{}:{body}", path.file_stem().unwrap_or_default().to_string_lossy()),
            other => text(Some(other)),
        })
        .collect()
}

#[test]
fn an_ordered_command_waits_for_the_writes_of_documents_before_it() {
    // WRITE-1, FILES-13, JUMP-3: the writes of two documents run side by side; a command in
    // order that the core asked for after them runs when both are done.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow_notes, Context::default(), results);
    executor.run(write_note("a", 600));
    executor.run(write_note("b", 0));
    executor.run(write(0));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(answers_now(&mut answers), ["b:0"], "the second document waited for the first, or the command in order did not wait");
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answers_now(&mut answers), ["a:600", "0"]);
}

#[test]
fn the_exit_waits_for_the_writes_of_documents() {
    // WRITE-7: the writes of documents run in queues of their own; `finish` waits for them, and
    // names one that still runs after the limit; the drop waits for it within the limit.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow_notes, Context::default(), results);
    executor.run(write_note("a", 200));
    assert_eq!(executor.finish(LIMIT), None);
    assert_eq!(answers_now(&mut answers), ["a:200"]);

    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow_notes, Context::default(), results);
    executor.run(write_note("a", 900));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(executor.finish(Duration::from_millis(100)), Some("the write of a document"));
    assert!(answers_now(&mut answers).is_empty(), "the write still runs");
    // The drop waits for them within the limit.
    drop(executor);
    assert_eq!(answers_now(&mut answers), ["a:900"]);
}

/// The fake disk of the tests of COMMAND-7: the paths whose writes it holds until the test lets
/// them go, and the paths whose writes started. One mutex and one condition variable (S72-8);
/// each test has paths of its own.
#[derive(Default)]
struct Held {
    held: Vec<std::path::PathBuf>,
    started: Vec<std::path::PathBuf>,
}

static DISK: std::sync::Mutex<Held> = std::sync::Mutex::new(Held { held: Vec::new(), started: Vec::new() });
static CHANGED: std::sync::Condvar = std::sync::Condvar::new();

/// A write of a document that waits while its path is held, and fails when its body is "fails".
fn held_notes(command: Cmd, context: &Context) -> Vec<Msg> {
    let Cmd::WriteNote { path, body, .. } = command else { return slow(command, context) };
    DISK.lock().unwrap().started.push(path.clone());
    CHANGED.notify_all();
    drop(CHANGED.wait_timeout_while(DISK.lock().unwrap(), Duration::from_secs(10), |disk| disk.held.contains(&path)).unwrap());
    if body == "outside" {
        return vec![Msg::NoteOutside { path, disk: "theirs".into() }];
    }
    let result = if body == "fails" { Err(format!("{}: no room", path.file_name().unwrap().to_string_lossy())) } else { Ok(body) };
    vec![Msg::NoteWritten { path, result }]
}

fn note_path(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("/command-7/{name}.md"))
}

/// A write of the note `name` that waits until the test lets it go.
fn held_note(name: &str, body: &str) -> Cmd {
    DISK.lock().unwrap().held.push(note_path(name));
    Cmd::WriteNote { path: note_path(name), body: body.into(), base: None, queued: false, new: false }
}

fn let_go(name: &str) {
    DISK.lock().unwrap().held.retain(|p| *p != note_path(name));
    CHANGED.notify_all();
}

/// Waits until the write of the note `name` started.
fn started(name: &str) {
    drop(CHANGED.wait_timeout_while(DISK.lock().unwrap(), Duration::from_secs(10), |disk| !disk.started.contains(&note_path(name))).unwrap());
}

/// A question of the thread `key` that reads the notes `reads`, which the core names.
fn prompt(key: &str, reads: &[&str]) -> Cmd {
    let reads = reads.iter().map(|name| note_path(name)).collect();
    Cmd::Agent(crate::agent::Cmd::Prompt { key: key.into(), known: None, text: "a question".into(), attach: Vec::new(), reads })
}

fn cancel(key: &str) -> Cmd {
    Cmd::Agent(crate::agent::Cmd::Cancel { key: key.into() })
}

/// The executor with the fake disk and a fake agent, whose commands come to the second value.
fn with_agent() -> (Executor, tokio::sync::mpsc::UnboundedReceiver<crate::agent::Cmd>, tokio::sync::mpsc::UnboundedReceiver<Msg>) {
    let (results, answers) = unbounded_channel();
    let executor = Executor::start_with(held_notes, Context::default(), results);
    let (agent, asked) = crate::agent::AgentHandle::fake();
    executor.adopt_agent(agent);
    (executor, asked, answers)
}

/// The commands that the agent got by now: their kinds and threads.
fn sent(asked: &mut tokio::sync::mpsc::UnboundedReceiver<crate::agent::Cmd>) -> Vec<String> {
    std::iter::from_fn(|| asked.try_recv().ok()).map(|c| format!("{c:?}").split([',', '}']).next().unwrap_or_default().replace(" {", "").trim().to_string()).collect()
}

/// The loop wakes within a second when the writes of a question end, and the questions go (S72-7).
async fn woken(executor: &Executor) {
    assert!(tokio::time::timeout(Duration::from_secs(1), executor.wake().notified()).await.is_ok(), "the loop did not wake");
    executor.service_messages();
}

#[tokio::test]
async fn a_question_goes_after_the_write_of_its_note() {
    // COMMAND-7 (S72-1, S72-4): a question waits for the last write of the note that it reads,
    // also of an earlier step; the commands of its thread wait behind it; the commands of another
    // thread and the answers to the agent go at once.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("asks", "saved"));
    started("asks");
    executor.run(prompt("k", &["asks"]));
    executor.run(Cmd::Agent(crate::agent::Cmd::Model { key: "k".into(), model: "m".into() }));
    executor.run(cancel("other"));
    executor.run(Cmd::Agent(crate::agent::Cmd::Answer { request: 1, option: None }));
    assert_eq!(sent(&mut asked), ["Cancel key: \"other\"", "Answer request: 1"], "the question went before the write ended");
    let_go("asks");
    woken(&executor).await;
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\"", "Model key: \"k\""]);
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_waits_only_for_the_notes_that_it_reads() {
    // COMMAND-7 (S72-1, S72-2): a write of another note does not hold the question, and the
    // failure of that write does not stop it.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("another", "fails"));
    started("another");
    executor.run(prompt("k", &["read"]));
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\""]);
    let_go("another");
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_whose_note_was_not_saved_does_not_go() {
    // COMMAND-7 (C7-1, S72-3): a Forget of the thread drops the question that waits, and the
    // commands of the thread after it go; the write of the note fails: the question does not go,
    // and the core hears it with the failure, which names the note.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("fails", "fails"));
    executor.run(prompt("k", &["fails"]));
    executor.run(Cmd::Agent(crate::agent::Cmd::Forget { key: "k".into() }));
    executor.run(Cmd::Agent(crate::agent::Cmd::Open { key: "k".into(), known: None }));
    let_go("fails");
    woken(&executor).await;
    assert_eq!(sent(&mut asked), ["Forget key: \"k\"", "Open key: \"k\""], "a Forget drops the question that waits");
    let told: Vec<String> = std::iter::from_fn(|| answers.try_recv().ok()).map(|m| format!("{m:?}")).collect();
    assert!(told.iter().any(|m| m.contains("TurnEnd") && m.contains("cancelled")), "{told:?}");
    executor.finish(LIMIT);

    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("fails-2", "fails"));
    executor.run(prompt("k", &["fails-2"]));
    let_go("fails-2");
    woken(&executor).await;
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = std::iter::from_fn(|| answers.try_recv().ok()).map(|m| format!("{m:?}")).collect();
    assert!(told.iter().any(|m| m.contains("QuestionNotSent") && m.contains("fails-2.md: no room")), "{told:?}");
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_cancel_drops_a_question_that_waits() {
    // COMMAND-7 (S72-3): `esc` while the question waits for its write: the agent gets nothing, and
    // the core hears the end of the turn as after a stop.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("stopped", "saved"));
    executor.run(prompt("k", &["stopped"]));
    executor.run(cancel("k"));
    let_go("stopped");
    executor.finish(LIMIT);
    executor.service_messages();
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = std::iter::from_fn(|| answers.try_recv().ok()).map(|m| format!("{m:?}")).collect();
    assert!(told.iter().any(|m| m.contains("TurnEnd") && m.contains("cancelled")), "{told:?}");
}

#[tokio::test]
async fn an_open_of_the_thread_waits_behind_its_question() {
    // COMMAND-7 (S72-11, G6): the Open of a thread goes after the question of the thread that waits.
    let (mut executor, mut asked, _answers) = with_agent();
    executor.run(held_note("open", "saved"));
    started("open");
    executor.run(prompt("k", &["open"]));
    executor.run(Cmd::Agent(crate::agent::Cmd::Open { key: "k".into(), known: None }));
    assert!(sent(&mut asked).is_empty(), "the Open went before the question");
    let_go("open");
    woken(&executor).await;
    assert_eq!(sent(&mut asked), ["Prompt key: \"k\"", "Open key: \"k\""]);
    executor.finish(LIMIT);
}

#[tokio::test]
async fn a_question_whose_note_changed_outside_does_not_go() {
    // COMMAND-7 (S72-11, G10): the write of the note met a change from outside and wrote nothing:
    // the question does not go, and the reason says so.
    let (mut executor, mut asked, mut answers) = with_agent();
    executor.run(held_note("changed", "outside"));
    executor.run(prompt("k", &["changed"]));
    let_go("changed");
    woken(&executor).await;
    assert!(sent(&mut asked).is_empty());
    let told: Vec<String> = std::iter::from_fn(|| answers.try_recv().ok()).map(|m| format!("{m:?}")).collect();
    assert!(told.iter().any(|m| m.contains("QuestionNotSent") && m.contains("changed outside zendo")), "{told:?}");
    executor.finish(LIMIT);
}

/// An executor with the telemetry on, in a folder of the test `name`, and the folder.
fn measured(name: &str) -> (Executor, std::path::PathBuf) {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-executor-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(|_, _| Vec::new(), Context::default(), results);
    executor.set_telemetry(crate::telemetry::Telemetry::start(&dir, 11));
    (executor, dir)
}

/// The records of the kind `kind` in the log of `dir`, once it has at least `least` of them: the
/// writer of the log may end its write after the limit of the exit (TELEM-9).
fn records(dir: &std::path::Path, kind: &str, least: usize) -> Vec<serde_json::Value> {
    let of = |record: &serde_json::Value| record["kind"] == kind;
    crate::telemetry::read_when(dir, Duration::from_secs(30), |records| records.iter().filter(|record| of(record)).count() >= least).into_iter().filter(of).collect()
}

// BUDGET-3, BUDGET-5 (S81-20): a cycle with a paste of 20 ms and two cursor keys of 1 ms each, and
// a second cycle of 2 ms: the telemetry log holds one record, of the first cycle, with the paste
// type with a count of 1 and 20 ms, and the cursor type with a count of 2.
#[tokio::test]
async fn a_slow_cycle_gets_a_record() {
    let (mut executor, dir) = measured("slow-cycle");
    let t = Instant::now();
    let at = |a: u64, b: u64| (t + Duration::from_millis(a), t + Duration::from_millis(b));
    executor.updated("Paste", at(0, 20));
    executor.updated("Key", at(20, 21));
    executor.updated("Key", at(21, 22));
    executor.viewed(at(22, 23));
    executor.updated("Key", at(100, 101));
    executor.viewed(at(101, 102));
    let _ = executor.finish(Duration::from_secs(2));
    let cycles = records(&dir, "slow_cycle", 1);
    assert_eq!(cycles.len(), 1, "{cycles:?}");
    assert_eq!((cycles[0]["messages"]["Paste"]["count"].as_u64(), cycles[0]["messages"]["Paste"]["micros"].as_u64()), (Some(1), Some(20_000)));
    assert_eq!(cycles[0]["messages"]["Key"]["count"].as_u64(), Some(2));
    assert_eq!(records(&dir, "slow_update", 1).len(), 1, "the paste is a slow update too (BUDGET-6)");
    let _ = std::fs::remove_dir_all(&dir);
}

// FRAME-9 (S81-19, 8.5): a minute of writes is due at its end, and goes to the log at the wake of
// the loop then, not at the next write; the minute that runs goes at the end, also of a way out by
// an error or a panic, which all end the executor.
#[tokio::test]
async fn the_digest_of_a_minute_goes_out_at_the_tick_and_at_the_end() {
    let (mut executor, dir) = measured("minutes");
    let now = crate::runtime::digest::minute_of(chrono::Utc::now());
    executor.wrote(now - 2, Duration::from_millis(3));
    assert!(executor.due().is_some_and(|at| at <= std::time::Instant::now()), "the minute that ended is due");
    executor.housekeep();
    assert!(executor.minutes.borrow_mut().flush().is_none(), "the wake sent the minute that ended");
    executor.wrote(now, Duration::from_millis(4));
    let due = executor.due().expect("the minute that runs is due at its end");
    assert!(due <= std::time::Instant::now() + Duration::from_secs(61), "{due:?}");
    executor.housekeep();
    let _ = executor.finish(Duration::from_secs(2));
    let digests = records(&dir, "frame_writes", 2);
    assert_eq!(digests.iter().map(|record| record["count"].as_u64()).collect::<Vec<_>>(), [Some(1), Some(1)], "{digests:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// BUDGET-7 (S81-90): the end of the executor writes the count of the records that the limit dropped
// and that no later record counted.
#[tokio::test]
async fn the_end_writes_the_count_of_the_dropped_records() {
    let (mut executor, dir) = measured("dropped");
    let start = std::time::Instant::now();
    (0..13u32).for_each(|n| executor.updated("Key", (start + Duration::from_millis(u64::from(n) * 5), start + Duration::from_millis(u64::from(n) * 5 + 5))));
    let _ = executor.finish(Duration::from_secs(2));
    let dropped = records(&dir, "slow_dropped", 1);
    assert_eq!(dropped.iter().map(|record| record["dropped"].as_u64()).collect::<Vec<_>>(), [Some(3)], "{dropped:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_whole_exit_keeps_one_limit() {
    // WRITE-7, TELEM-9 (B4B-3): a telemetry whose write takes 3 s and a write of 5 s in the lane:
    // the exit ends within its one limit, not a limit for each part after the telemetry.
    let dir = crate::runtime::test_folder::temp("zendo-exit-one-limit");
    let _ = std::fs::remove_dir_all(&dir);
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.set_telemetry(crate::telemetry::Telemetry::writing(&dir, 1, |_, _| {
        std::thread::sleep(Duration::from_secs(3));
        Ok(())
    }));
    executor.measure(serde_json::json!({ "kind": "probe" }));
    executor.run(write(5000));
    std::thread::sleep(Duration::from_millis(50));
    let asked = Instant::now();
    let _ = executor.finish(Duration::from_millis(300));
    assert!(asked.elapsed() < Duration::from_millis(700), "the exit took {:?}", asked.elapsed());
    executor.give_up();
    let _ = std::fs::remove_dir_all(&dir);
}

/// The previews that the fake service started, by the line that each asks for.
static PREVIEWS: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

/// A preview of find that takes 200 ms, and a write as `slow`: a fake slow service.
fn slow_preview(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::FindPreview { ticket, line, .. } => {
            PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(line);
            std::thread::sleep(Duration::from_millis(200));
            vec![Msg::FindPreview { ticket, note: None, kept: None }]
        }
        Cmd::LoadNotes { dir, .. } => {
            PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(dir.to_string_lossy().len());
            Vec::new()
        }
        other => slow(other, context),
    }
}

fn preview(ticket: crate::core::app::Ticket, line: usize) -> Cmd {
    Cmd::FindPreview { ticket, path: "a.md".into(), line, width: 80, height: 20 }
}

#[tokio::test]
async fn a_cancelled_request_gives_no_answer() {
    // TICKET-6, TICKET-8 (B4A-2): the cancel of a request that a newer one replaced aborts its
    // task: the task that runs gives no answer, and the newer one answers.
    let mut tickets = crate::core::app::Latest::<()>::default();
    let ((first, _), (second, replaced)) = (tickets.start(), tickets.start());
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow_preview, Context::default(), results);
    executor.run(preview(first, 7001));
    std::thread::sleep(Duration::from_millis(50));
    executor.run(Cmd::cancel(crate::core::app::Task::Preview, replaced).expect("the replaced ticket"));
    executor.run(preview(second, 7002));
    tokio::time::sleep(Duration::from_millis(600)).await;
    let answered: Vec<_> = std::iter::from_fn(|| answers.try_recv().ok()).filter_map(|msg| if let Msg::FindPreview { ticket, .. } = msg { Some(ticket) } else { None }).collect();
    assert_eq!(answered, [second], "only the newer request answers");
    assert_eq!(executor.aborts.len(), 0, "the ended tasks leave no handle");
}

#[test]
fn a_cancelled_request_that_waits_does_not_start() {
    // TICKET-7, TICKET-8 (B4A-2): a task that waits in the lane behind a write, whose request
    // ended, does not start.
    let mut tickets = crate::core::app::Latest::<()>::default();
    let (ticket, _) = tickets.start();
    let (results, _answers) = unbounded_channel();
    let executor = Executor::start_with(slow_preview, Context::default(), results);
    executor.run(write(300));
    // A folder whose name has 7,003 chars names this load in the list of the fake service.
    let dir = std::path::PathBuf::from("/".repeat(7003));
    executor.run(Cmd::LoadNotes { ticket, dir, extra: Vec::new(), open: None });
    executor.run(Cmd::cancel(crate::core::app::Task::Notes, tickets.cancel()).expect("the ticket that waits"));
    // The lane does the write, then comes to the load.
    std::thread::sleep(Duration::from_millis(600));
    assert!(!PREVIEWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&7003), "the load did not start");
    assert_eq!(executor.aborts.len(), 0, "the load left no handle");
}

/// A read of the file of a step that takes 200 ms, and the rest as `slow_preview`: a fake slow
/// disk.
fn slow_step_read(command: Cmd, context: &Context) -> Vec<Msg> {
    match command {
        Cmd::Read { why: why @ crate::core::app::Why::Step { .. }, .. } => {
            std::thread::sleep(Duration::from_millis(200));
            vec![Msg::WasRead { why, text: Some(String::new()) }]
        }
        other => slow_preview(other, context),
    }
}

fn step_read(ticket: crate::core::app::Ticket) -> Cmd {
    let why = crate::core::app::Why::Step { place: "docs/a.md".into(), line: Some(1), output: None, ticket };
    Cmd::Read { why, source: crate::docs::disk::Source::File("/nowhere/docs/a.md".into()) }
}

#[tokio::test]
async fn a_cancelled_read_of_the_file_of_a_step_gives_no_answer() {
    // TICKET-6, TICKET-8 (A5R-2): the read of the file of a step click keeps an abort handle
    // while it runs; the cancel of a later click aborts it, and only the later read answers.
    let mut tickets = crate::core::app::Latest::<()>::default();
    let ((first, _), (second, replaced)) = (tickets.start(), tickets.start());
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::start_with(slow_step_read, Context::default(), results);
    executor.run(step_read(first));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(executor.aborts.len(), 1, "the read that runs has its abort handle");
    executor.run(Cmd::cancel(crate::core::app::Task::Step, replaced).expect("the replaced ticket"));
    executor.run(step_read(second));
    tokio::time::sleep(Duration::from_millis(600)).await;
    let ticket_of = |msg| if let Msg::WasRead { why: crate::core::app::Why::Step { ticket, .. }, .. } = msg { Some(ticket) } else { None };
    let answered: Vec<_> = std::iter::from_fn(|| answers.try_recv().ok()).filter_map(ticket_of).collect();
    assert_eq!(answered, [second], "only the read of the later click answers");
    assert_eq!(executor.aborts.len(), 0, "the ended reads leave no handle");
}
