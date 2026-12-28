//! The save of a large document on real files, each test in a folder of its own, with its lock
//! files in a folder of their own beside it.
use crate::core::app::SafeCmd;
use crate::core::app::query;
use crate::core::shared::backup_io;
use crate::core::shared::library_io;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{BaseHash, Draft, Path, Saved, Step, io, save, save_with};
use crate::atomic::{backup_of, disk};
use crate::core::app::{App, Cmd, Focus, Msg, PointerMsg, step};
use crate::core::docs;
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::core::shared::FileRequest;
use crate::core::shared::backup::{Found, Side};
use crate::core::shared::backup_io::Cmd as BackupCmd;
use crate::core::shared::large_read::Scan;
use crate::keys;
use crate::keys::KeyEvent;
use crate::runtime::docs::range_scan::scan;
use crate::runtime::perform::{Context, perform};
use crate::runtime::platform::clock;
use crate::runtime::test_app;
use std::collections::VecDeque;
use zendo_test_support::test_folder;

/// The folder of the files of the test `name`, and the folder of its lock files; an earlier run of
/// the test leaves nothing.
fn dirs(name: &str) -> (PathBuf, PathBuf) {
    let top = test_folder::temp(&format!("zendo-large-save-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    (top.join("files"), top.join("locks"))
}

/// A text of `lines` lines over several blocks of the index: "line 0", "line 1", ...
fn long_text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n}\n")).collect()
}

/// The scan of `path` as it is now.
fn scanned(path: &Path) -> Scan {
    scan(path, None, &[]).unwrap().scan
}

/// The names of the files in `folder`.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// A draft over `scan`, a file of `long_text`, with the edits of the tests: line 1 is new, line
/// 20,000 goes, and a line comes at the end; and the lines of the edited document.
fn some_edits(scan: &Scan) -> (Draft, Vec<String>) {
    let (mut draft, lines) = (Draft::new(scan), scan.index.lines());
    let mut list: Vec<String> = (0..lines).map(|n| format!("line {n}")).collect();
    for (range, with) in [
        (1..2, vec!["changed".to_string()]),
        (20_000..20_001, Vec::new()),
        (lines - 1..lines - 1, vec!["new".to_string()]),
    ] {
        assert!(draft.edits_mut().replace(range.clone(), with.clone()));
        list.splice(range, with);
    }
    (draft, list)
}

/// The file `big.md` with `text` in the folder of the test `name`, and the folder of the locks.
fn big_file(name: &str, text: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (folder, locks) = dirs(name);
    let path = folder.join("big.md");
    fs::write(&path, text).unwrap();
    (folder, locks, path)
}

// DOC-31 (A6b, user 2026-12-09): the save of a large document reads the whole file under its lock,
// applies the edits and writes it in place (WRITE-8): the file holds the edited text, keeps its
// identity, and no backup stays.
#[test]
fn a_save_writes_the_edited_text_in_place() {
    let (folder, locks, path) = big_file("written", &long_text(50_000));
    let scan = scanned(&path);
    assert!(scan.sums.len() > 3, "the file has several blocks");
    let inode = fs::metadata(&path).unwrap().ino();
    let (draft, list) = some_edits(&scan);
    let Saved::Written(wrote) = save(&locks, &path, &draft, None).unwrap() else {
        panic!("not written")
    };
    assert!(
        wrote.is_of(&scanned(&path)),
        "the answer names the bytes that the save wrote (A6W-132)"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), list.join("\n") + "\n");
    assert_eq!(
        fs::metadata(&path).unwrap().ino(),
        inode,
        "the file keeps its identity"
    );
    assert_eq!(names(&folder), ["big.md"], "no backup stays");
}

// DOC-31, WRITE-13 (A6b, user 2026-12-09): a file without the length and the block sums of its
// scan, and not only grown from them, is not written over: a byte changed in a block that no
// window holds, a file that grew after such a change, a file cut short, a file that is gone. The
// save answers a conflict, the file stays as it is, and no backup comes.
#[test]
fn a_file_changed_on_disk_is_a_conflict() {
    let text = long_text(50_000);
    let (folder, locks, path) = big_file("changed", &text);
    let (draft, _) = some_edits(&scanned(&path));
    let other = text.replacen("line 30000\n", "line 30001\n", 1);
    assert_eq!(other.len(), text.len());
    let grown = other.clone() + "more\n";
    let cut = text[..text.len() - 20].to_string();
    for changed in [other, grown, cut] {
        fs::write(&path, &changed).unwrap();
        assert!(matches!(
            save(&locks, &path, &draft, None).unwrap(),
            Saved::Changed
        ));
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            changed,
            "the file stays as it is"
        );
        assert_eq!(names(&folder), ["big.md"]);
    }
    fs::remove_file(&path).unwrap();
    assert!(matches!(
        save(&locks, &path, &draft, None).unwrap(),
        Saved::Changed
    ));
    assert!(names(&folder).is_empty(), "no file comes");
}

// DOC-43, WRITE-18, WRITE-19 (issue #72): with no copy of the base, a file that only grew since the scan, an append from
// another program, is not written over: it keeps the version from outside, and the edited text of
// zendo goes into the backup `name~~`. The answer names the two files with their bytes and hashes
// for the question of the choice, and holds the text of neither; a second save meets the backup
// that waits and writes nothing (WRITE-26).
#[test]
fn a_grown_file_keeps_the_edited_text_beside_it() {
    let text = long_text(50_000);
    let (folder, locks, path) = big_file("grown", &text);
    let (draft, list) = some_edits(&scanned(&path));
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    fs::write(&path, &grown).unwrap();
    let Saved::Kept(waiting) = save(&locks, &path, &draft, None).unwrap() else {
        panic!("the edited text is kept beside the file")
    };
    let edited = list.join("\n") + "\n";
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        grown,
        "the file keeps the version from outside"
    );
    assert_eq!(
        fs::read_to_string(backup_of(&path)).unwrap(),
        edited,
        "name~~ holds the text of zendo"
    );
    assert_eq!(names(&folder), ["big.md", "big.md~~"]);
    assert_eq!(
        (waiting.path.clone(), waiting.backup.clone()),
        (path.clone(), backup_of(&path))
    );
    let (file, kept) = (waiting.file.clone().unwrap(), waiting.kept.clone().unwrap());
    assert_eq!(
        (file.len, file.hash),
        (grown.len() as u64, BaseHash::of(&grown))
    );
    assert_eq!(
        (kept.len, kept.hash),
        (edited.len() as u64, BaseHash::of(&edited))
    );
    let shown = format!("{waiting:?}");
    assert!(!shown.contains("line 1"), "no text: {shown}");
    assert!(
        matches!(save(&locks, &path, &draft, None).unwrap(), Saved::Waits(_)),
        "the backup waits for the choice"
    );
    assert_eq!(fs::read_to_string(backup_of(&path)).unwrap(), edited);
    assert_eq!(fs::read_to_string(&path).unwrap(), grown);
}

// A6W-102, WRITE-10: the edits keep the scan whose lines they count. After a change outside with
// as many lines and bytes, a new scan of the file is not the scan of the edits, and their save is
// a conflict, never a write of the old line numbers over the new text; a draft over the new scan
// saves.
#[test]
fn edits_over_an_older_scan_are_a_conflict() {
    let text = long_text(50_000);
    let (_, locks, path) = big_file("older-scan", &text);
    let (draft, _) = some_edits(&scanned(&path));
    let outside = text.replacen("line 1\nline 2\n", "line 2\nline 1\n", 1);
    fs::write(&path, &outside).unwrap();
    let now = scanned(&path);
    assert_eq!(
        (now.index.lines(), now.stamp.len),
        (50_000, text.len() as u64),
        "as many lines and bytes"
    );
    assert!(!draft.is_over(&now), "the edits are over the scan before");
    assert!(matches!(
        save(&locks, &path, &draft, None).unwrap(),
        Saved::Changed
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), outside);
    let (fresh, _) = some_edits(&now);
    assert!(fresh.is_over(&now));
    assert!(matches!(
        save(&locks, &path, &fresh, None).unwrap(),
        Saved::Written(_)
    ));
}

// A6W-101, WRITE-10: a base whose sums do not cover the whole file, or cover more, is not the base
// of the file: one sum, none, one too many. The save is a conflict, and the file keeps its bytes.
#[test]
fn a_base_that_does_not_cover_the_file_is_refused() {
    let text = long_text(50_000);
    let (_, locks, path) = big_file("cut-base", &text);
    let scan = scanned(&path);
    let cut = |sums: Vec<u64>| {
        some_edits(&Scan {
            sums,
            ..scan.clone()
        })
        .0
    };
    for draft in [
        cut(scan.sums[..1].to_vec()),
        cut(Vec::new()),
        cut([scan.sums.clone(), vec![0]].concat()),
    ] {
        assert!(
            matches!(save(&locks, &path, &draft, None).unwrap(), Saved::Changed),
            "{:?} sums",
            draft.base().sums().len()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}

// A6b (user, 2026-12-09), FAIL-5: a large file that is not UTF-8 text keeps its bytes.
#[test]
fn a_file_that_is_not_utf8_is_not_written_over() {
    let bytes = [long_text(10).as_bytes(), b"caf\xe9\n"].concat();
    let (folder, locks) = dirs("not-utf8");
    let path = folder.join("big.md");
    fs::write(&path, &bytes).unwrap();
    let mut draft = Draft::new(&scanned(&path));
    draft.edits_mut().replace(0..1, vec!["new".to_string()]);
    let error = save(&locks, &path, &draft, None).unwrap_err().to_string();
    assert!(error.contains("not UTF-8"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

// A6W-100, WRITE-26, WRITE-29, DOC-27: a backup `name~~` that waits stops the save before the file
// is read; neither file changes. The answer names the two files with their bytes and hashes, and
// holds the text of neither; the choice of the user with those hashes goes to the disk.
#[test]
fn a_backup_that_waits_stops_the_save_without_its_text() {
    let text = long_text(50_000);
    let (folder, locks, path) = big_file("waits", &text);
    let (draft, _) = some_edits(&scanned(&path));
    fs::write(backup_of(&path), "theirs\n").unwrap();
    let Saved::Waits(waiting) = save(&locks, &path, &draft, None).unwrap() else {
        panic!("a backup waits")
    };
    assert_eq!(
        (
            fs::read_to_string(&path).unwrap(),
            fs::read_to_string(backup_of(&path)).unwrap()
        ),
        (text.clone(), "theirs\n".to_string())
    );
    assert_eq!(
        (waiting.path.clone(), waiting.backup.clone()),
        (path.clone(), backup_of(&path))
    );
    let file = waiting.file.clone().expect("the file is there");
    let kept = waiting.kept.clone().expect("the backup is there");
    assert_eq!(
        (file.len, file.hash.clone()),
        (text.len() as u64, BaseHash::of(&text))
    );
    assert_eq!((kept.len, kept.hash.clone()), (7, BaseHash::of("theirs\n")));
    let shown = format!("{waiting:?}");
    assert!(
        !shown.contains("line 1") && !shown.contains("theirs\n"),
        "no text: {shown}"
    );
    let mut context = Context::new(folder);
    context.locks = locks;
    let choose = BackupCmd::Choose {
        path: path.clone(),
        keep: Side::Backup,
        file: Some(file.hash),
        backup: Some(kept.hash),
    };
    match super::super::perform_backup::reconcile(&context, choose) {
        backup_io::News::Found {
            found: Found::Chosen(Side::Backup),
            ..
        } => {}
        other => panic!("the choice is not on the disk: {other:?}"),
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "theirs\n");
}

/// A disk whose writes of the file put half of the content and then fail, `times` times.
fn stops_halfway(times: usize) -> impl Fn(Step) -> io::Result<()> {
    let left = AtomicUsize::new(times);
    move |step: Step| match step {
        Step::Put(path, content) if take_one(&left) => {
            disk(Step::Put(path, &content[..content.len() / 2]))?;
            Err(io::Error::other("the disk is full"))
        }
        step => disk(step),
    }
}

// A6b (user, 2026-12-09), WRITE-6, FAIL-2, FAIL-7: a save that stops halfway leaves the file whole:
// the old text in place and no backup; when the restore stops too, the backup holds the old text.
#[test]
fn a_save_stopped_halfway_leaves_the_file_or_its_backup_whole() {
    let text = long_text(50_000);
    let (folder, locks, path) = big_file("halfway", &text);
    let (draft, _) = some_edits(&scanned(&path));
    assert!(save_with(&locks, &path, (&draft, None), &stops_halfway(1)).is_err());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        text,
        "the old text is in place"
    );
    assert_eq!(names(&folder), ["big.md"], "no backup stays");
    let error = save_with(&locks, &path, (&draft, None), &stops_halfway(2))
        .unwrap_err()
        .to_string();
    assert!(error.contains("half written"), "{error}");
    assert_eq!(
        fs::read_to_string(backup_of(&path)).unwrap(),
        text,
        "the backup holds the old text"
    );
}

/// Does the commands of the large document of `app` and its open with `context`, and the
/// commands of their answers, until none is left; the other commands are not for this test.
fn drive(app: &mut App, context: &Context, cmds: Vec<Cmd>) {
    let mut queue: VecDeque<Cmd> = cmds.into();
    while let Some(cmd) = queue.pop_front() {
        match cmd {
            Cmd::Safe(SafeCmd::Cancel(task, ticket)) => queue.retain(|cmd| {
                !matches!(cmd, Cmd::Docs(docs::Cmd::Large(_))) || cmd.task() != Some((task, ticket))
            }),
            cmd @ (Cmd::Docs(docs::Cmd::Large(_))
            | Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { .. }))) => {
                for msg in perform(cmd, context) {
                    queue.extend(step::update(app, msg, clock::now()));
                }
            }
            _ => {}
        }
    }
}

fn press(app: &mut App, context: &Context, code: keys::KeyCode, modifiers: keys::KeyModifiers) {
    let cmds = step::update(app, Msg::Key(KeyEvent::new(code, modifiers)), clock::now());
    drive(app, context, cmds);
}

/// The number of the line of the cursor, as the screen draws the line `line <n>` of the view.
fn cursor_line(app: &App) -> usize {
    use crate::core::shared::large_draw::Row;
    let draw = query::docs(app).large_draw(30, 100).expect("the view");
    let row = draw.cursor.and_then(|at| draw.rows.get(at).cloned());
    let Some(Row::Text(text) | Row::Cut(text)) = row else {
        panic!("no line of the cursor: {draw:?}");
    };
    let number = text
        .trim()
        .strip_prefix("line ")
        .and_then(|n| n.parse().ok());
    number.expect("the line of the cursor names its number")
}

// DOC-31, DOC-32: a file larger than the budget of its windows, with `\r\n` line ends, opens in
// write mode; an edit of a line in its middle, saved with esc, gives the file with that line
// changed and each other byte as it was, the line ends kept. Undo after the save takes the edit
// back, and the next save writes the file as it was.
#[test]
fn a_large_document_saves_its_edits_from_the_file() {
    use crate::keys::{KeyCode, KeyModifiers};
    let text: String = (0..50_000).map(|n| format!("line {n}\r\n")).collect();
    let (_, locks, path) = big_file("write-mode", &text);
    let mut context = Context::new(path.parent().unwrap().to_path_buf());
    (context.locks, context.large) = (locks, 64 << 10);
    let mut app = test_app::app();
    step::update(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
        clock::now(),
    );
    let open = PlainMsg::Library(LibraryPlain::Request(FileRequest::OpenFile(path.clone())));
    let cmds = step::update(&mut app, Msg::docs(open), clock::now());
    drive(&mut app, &context, cmds);
    let cmds = step::update(
        &mut app,
        Msg::Mouse(PointerMsg::Focus(Focus::Note)),
        clock::now(),
    );
    drive(&mut app, &context, cmds);
    (0..900).for_each(|_| press(&mut app, &context, KeyCode::PageDown, KeyModifiers::NONE));
    let row = cursor_line(&app);
    assert!(
        (20_000..30_000).contains(&row),
        "the middle of the file: {row}"
    );
    press(&mut app, &context, KeyCode::Char('i'), KeyModifiers::NONE);
    "edited "
        .chars()
        .for_each(|c| press(&mut app, &context, KeyCode::Char(c), KeyModifiers::NONE));
    press(&mut app, &context, KeyCode::Esc, KeyModifiers::NONE);
    let expected = text.replacen(
        &format!("\r\nline {row}\r\n"),
        &format!("\r\nedited line {row}\r\n"),
        1,
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        expected.as_bytes(),
        "the edited line, each other byte as it was"
    );
    assert!(
        !query::docs(&app).large_saving()
            && !query::docs(&app).large_autosave_waits()
            && query::docs(&app).large_warning().is_none()
    );
    press(&mut app, &context, KeyCode::Char('i'), KeyModifiers::NONE);
    press(
        &mut app,
        &context,
        KeyCode::Char('z'),
        KeyModifiers::CONTROL,
    );
    press(&mut app, &context, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        fs::read(&path).unwrap(),
        text.as_bytes(),
        "undo after the save takes the edit back"
    );
}

/// The app with the large document `path` open in the note pane, with `context`.
fn opened(path: &Path, context: &Context) -> App {
    let mut app = test_app::app();
    let resize = Msg::Resize {
        width: 100,
        height: 30,
    };
    step::update(&mut app, resize, clock::now());
    let open = PlainMsg::Library(LibraryPlain::Request(FileRequest::OpenFile(
        path.to_path_buf(),
    )));
    let cmds = step::update(&mut app, Msg::docs(open), clock::now());
    drive(&mut app, context, cmds);
    let focus = Msg::Mouse(PointerMsg::Focus(Focus::Note));
    let cmds = step::update(&mut app, focus, clock::now());
    drive(&mut app, context, cmds);
    app
}

// DOC-37 (issue #72): the first edit of write mode copies the file into the folder of the copies,
// off the loop; the save writes the file, and the end of write mode with all edits saved removes
// the copy.
#[test]
fn write_mode_copies_the_base_off_the_loop() {
    use crate::keys::{KeyCode, KeyModifiers};
    let text = long_text(50_000);
    let (folder, locks, path) = big_file("copies", &text);
    let bases = super::super::large_base::folder(&locks);
    let mut context = Context::new(folder.clone());
    (context.locks, context.large) = (locks, 64 << 10);
    let mut app = opened(&path, &context);
    press(&mut app, &context, KeyCode::Char('i'), KeyModifiers::NONE);
    assert!(names_in(&bases).is_empty(), "no copy before an edit");
    press(&mut app, &context, KeyCode::Char('x'), KeyModifiers::NONE);
    let copies = names_in(&bases);
    assert_eq!(copies.len(), 1, "one copy: {copies:?}");
    assert_eq!(fs::read(bases.join(&copies[0])).unwrap(), text.as_bytes());
    press(&mut app, &context, KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(fs::read_to_string(&path).unwrap(), format!("x{text}"));
    assert!(names_in(&bases).is_empty(), "the copy goes with write mode");
    assert_eq!(names(&folder), ["big.md"]);
}

/// The names of the files in `folder`; none when it is not there.
fn names_in(folder: &Path) -> Vec<String> {
    if folder.exists() {
        names(folder)
    } else {
        Vec::new()
    }
}

/// Takes one of the times left, unless none is left.
fn take_one(left: &AtomicUsize) -> bool {
    let mut now = left.load(Ordering::SeqCst);
    while now > 0 {
        match left.compare_exchange(now, now - 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return true,
            Err(seen) => now = seen,
        }
    }
    false
}
