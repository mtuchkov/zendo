//! Write mode of a large document with the answers of a fake runtime: the scan, the reads and the
//! save of a text in memory, in blocks of 1 KiB, each block with the sum of its bytes.
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{
    App, At, BaseHash, Cmd, Commands, Focus, Msg, Task, cli, conflict, files, files_apply, info,
    step as app_step, wake, write_large,
};
use crate::core::shared::large_doc;
use crate::core::shared::large_doc::Step;
use crate::core::shared::large_draft;
use crate::core::shared::large_draft::Saved;
use crate::core::shared::large_read;
use crate::core::shared::large_read::{Failure, Scan, Stamp};
use crate::core::shared::library_io;
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::{docs, ui};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::decor::Decor;
use crate::text::windows::LineIndex;
use ratatui::style::Color;
use std::path::PathBuf;
use std::time::Duration;
use zendo_test_support::testing::screen::test_terminal;

/// The budget of the windows in these tests: a head and a tail of 8 KiB, a ring of 48 KiB.
const BUDGET: u64 = 64 << 10;

/// The message of the root that gives the answer `news` to the large documents, through the docs
/// group (COMP-6).
fn to_docs(news: large_read::News) -> Msg {
    Msg::docs(news)
}

/// `lines` lines of 12 bytes, `line 000000` on.
fn text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n:06}\n")).collect()
}

fn step(app: &mut App, msg: Msg) -> Vec<Cmd> {
    app_step::update(app, msg, times::now())
}

fn key(app: &mut App, code: KeyCode) -> Vec<Cmd> {
    step(app, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

fn typed(app: &mut App, words: &str) -> Vec<Cmd> {
    words
        .chars()
        .flat_map(|c| key(app, KeyCode::Char(c)))
        .collect()
}

/// The commands of large documents among `cmds`, without the ones that a cancel among them ends.
fn asks(cmds: &[Cmd]) -> Vec<large_read::Cmd> {
    let cancelled = |ask: &large_read::Cmd| {
        cmds.iter().any(|cmd| matches!(cmd, Cmd::Safe(SafeCmd::Cancel(task, ticket)) if Cmd::docs(ask.clone()).task() == Some((*task, *ticket))))
    };
    cmds.iter()
        .filter_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Large(ask)) = cmd {
                Some(ask.clone())
            } else {
                None
            }
        })
        .filter(|ask| !cancelled(ask))
        .collect()
}

/// The scan of `text`: each block of 1 KiB has the sum of its bytes, which a change of a byte
/// changes.
fn scan_of(text: &str) -> Scan {
    let mut index = LineIndex::new(1024);
    index.push(text.as_bytes());
    let sums = text
        .as_bytes()
        .chunks(1024)
        .map(|block| block.iter().map(|byte| u64::from(*byte)).sum())
        .collect();
    Scan {
        index,
        sums,
        stamp: Stamp {
            len: text.len() as u64,
            ..Stamp::default()
        },
    }
}

/// The answer of the runtime to the scan or the read `ask` for the file that holds `text`; none
/// for a save.
fn answer(ask: &large_read::Cmd, text: &str) -> Option<Msg> {
    Some(to_docs(match ask.clone() {
        large_read::Cmd::Index { doc, ticket, .. } => large_read::News::Indexed {
            doc,
            ticket,
            answer: Ok(Box::new(scan_of(text))),
            grown: false,
            more: false,
        },
        large_read::Cmd::Read {
            doc,
            part,
            ticket,
            read,
            ..
        } => {
            let bytes = text.as_bytes()[usize::try_from(read.bytes.start).unwrap()
                ..usize::try_from(read.bytes.end).unwrap()]
                .to_vec();
            large_read::News::Read {
                doc,
                part,
                ticket,
                read,
                answer: Ok(bytes),
                grown: false,
            }
        }
        large_read::Cmd::Keep {
            doc, ticket, key, ..
        } => large_read::News::Kept {
            doc,
            ticket,
            key,
            answer: Ok(true),
        },
        large_read::Cmd::Forget { doc, .. } => large_read::News::Forgot { doc },
        large_read::Cmd::Save { .. } => return None,
    }))
}

/// Answers each scan and read of `asks`, and of the answers, until none is left; the commands of
/// the answers, with the saves that no answer took.
fn answer_all(app: &mut App, text: &str, mut asks_now: Vec<large_read::Cmd>) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    while let Some(ask) = asks_now.pop() {
        if let Some(msg) = answer(&ask, text) {
            let now = step(app, msg);
            asks_now.extend(asks(&now));
            cmds.extend(now);
        }
    }
    cmds
}

/// The app on a screen of 100 by 30 with the large document `/r/big.log` of `text` open in write
/// mode, its scan and its first reads answered.
fn writing(text: &str) -> App {
    let mut app = tests::app();
    step(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
    );
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, PathBuf::from("/r/big.log"));
    let out = app_step::finish(&mut app, cmds);
    let (ticket, height) = out
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
                ticket,
                visible,
                ..
            })) = cmd
            {
                Some((*ticket, visible.height))
            } else {
                None
            }
        })
        .expect("the open");
    app.focus = Focus::Note;
    let scan = asks(&step(
        &mut app,
        Msg::docs(library_io::News::LargeOpened {
            ticket,
            path: PathBuf::from("/r/big.log"),
            budget: BUDGET,
            height,
        }),
    ));
    answer_all(&mut app, text, scan);
    key(&mut app, KeyCode::Char('i'));
    assert!(write_large::writes(&app), "write mode is on");
    app
}

/// The rows of the screen.
fn screen(app: &mut App) -> Vec<String> {
    let at = times::now();
    let mut terminal = test_terminal(100, 30);
    terminal
        .draw(|f| {
            drop(ui::draw(
                f,
                app,
                at,
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .expect("a draw");
    let buffer = terminal.backend().buffer().clone();
    (0..30)
        .map(|y| {
            (0..100)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

/// The color of the status bar, the last row, where `words` start in it at `at`.
fn status_color(app: &mut App, at: At, words: &str) -> Option<Color> {
    let mut terminal = test_terminal(100, 30);
    terminal
        .draw(|f| {
            drop(ui::draw(
                f,
                app,
                at,
                read_place::Pass::Screen,
                Decor::none(),
            ))
        })
        .expect("a draw");
    let buffer = terminal.backend().buffer().clone();
    let bar: String = (0..100).map(|x| buffer[(x, 29)].symbol()).collect();
    let x = bar.find(words).map(|i| bar[..i].chars().count() as u16)?;
    Some(buffer[(x, 29)].fg)
}

fn shows(app: &mut App, words: &str) -> bool {
    screen(app).iter().any(|row| row.contains(words))
}

fn flash(app: &App) -> String {
    app.status.view().said.unwrap_or_default()
}

/// The one save among `cmds`: its draft applied to `text`, and the answer that it wrote.
fn save_of(cmds: &[Cmd], text: &str) -> (String, large_read::News) {
    let saves: Vec<large_read::Cmd> = asks(cmds)
        .into_iter()
        .filter(|ask| matches!(ask, large_read::Cmd::Save { .. }))
        .collect();
    let [
        large_read::Cmd::Save {
            doc,
            ticket,
            path,
            draft,
            ..
        },
    ] = &saves[..]
    else {
        panic!("one save: {saves:?}")
    };
    let saved = String::from_utf8(
        draft
            .edits()
            .apply(text.as_bytes())
            .expect("the edits are over the file"),
    )
    .unwrap();
    let scan = scan_of(&saved);
    let written = large_draft::Written {
        len: scan.stamp.len,
        block: scan.index.block(),
        sums: scan.sums,
        copied: false,
        copy_failed: None,
    };
    (
        saved,
        large_read::News::Saved {
            doc: *doc,
            ticket: *ticket,
            path: path.clone(),
            answer: Ok(Saved::Written(written)),
        },
    )
}

/// Whether `cmds` hold a save.
fn saves(cmds: &[Cmd]) -> bool {
    asks(cmds)
        .iter()
        .any(|ask| matches!(ask, large_read::Cmd::Save { .. }))
}

/// The answer `msg` with `saved` in place of what the save did.
fn told(msg: large_read::News, saved: Saved) -> Msg {
    let large_read::News::Saved {
        doc, ticket, path, ..
    } = msg
    else {
        panic!("no save")
    };
    to_docs(large_read::News::Saved {
        doc,
        ticket,
        path,
        answer: Ok(saved),
    })
}

/// The commands of `f` on the app.
fn run(app: &mut App, f: impl FnOnce(&mut App, &mut Commands)) -> Vec<Cmd> {
    let mut cmds = Commands::default();
    f(app, &mut cmds);
    app_step::finish(app, cmds)
}

// DOC-32, DOC-27: `i` on a large document starts write mode over its windows; a typed word shows in
// the document, and the edits hold the edited line only, not a copy of the file. Esc asks for the
// save of the draft off the loop, and read mode shows the edit.
#[test]
fn a_large_document_opens_in_write_mode() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "new ");
    assert!(
        shows(&mut app, "new line 000000"),
        "{:?}",
        &screen(&mut app)[..3]
    );
    let memory = app.docs.large_memory().expect("the draft");
    assert!(
        memory < 4096,
        "the edits hold the line, not the file: {memory}"
    );
    let (saved, _) = save_of(&key(&mut app, KeyCode::Esc), &text);
    assert_eq!(saved, format!("new {text}"));
    assert!(!write_large::writes(&app) && shows(&mut app, "new line 000000"));
}

// DOC-32: a new file that is already larger than the budget of its windows when its open
// answers (another program wrote it in the meantime) asks for write mode over its windows, as `i`
// on a large document does: before its scan the words say that write mode waits for its lines, and
// no editor of a new note starts over an empty text; once the lines show, `i` starts write mode and
// a typed word shows in the document.
#[test]
fn a_new_file_that_opens_large_writes_over_its_windows_once_its_lines_show() {
    let text = text(20_000);
    let mut app = tests::app();
    step(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
    );
    let path = PathBuf::from("/r/big.log");
    let made = path.clone();
    let out = run(&mut app, |app, cmds| {
        files_apply::file_made(app, cmds, made)
    });
    let (ticket, height) = out
        .iter()
        .find_map(|cmd| match cmd {
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
                ticket,
                visible,
                ..
            })) => Some((*ticket, visible.height)),
            _ => None,
        })
        .expect("the open");
    let scan = asks(&step(
        &mut app,
        Msg::docs(library_io::News::LargeOpened {
            ticket,
            path,
            budget: BUDGET,
            height,
        }),
    ));
    assert_eq!(
        flash(&app),
        "the file is still loading: write mode starts when its lines show"
    );
    assert!(!app.docs.writing(), "no editor of a new note");
    answer_all(&mut app, &text, scan);
    key(&mut app, KeyCode::Char('i'));
    assert!(write_large::writes(&app), "write mode over the windows");
    typed(&mut app, "new ");
    assert!(
        shows(&mut app, "new line 000000"),
        "{:?}",
        &screen(&mut app)[..3]
    );
}

// DOC-31, DOC-28: a save that wrote the file scans it again; the view keeps the saved lines while
// the windows of the new scan are read, with no "loading" row, and the draft starts over the new
// scan with no edit.
#[test]
fn a_written_save_scans_the_file_again_and_the_view_keeps_its_lines() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "ab");
    let (saved, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let scan: Vec<large_read::Cmd> = asks(&step(&mut app, to_docs(written)))
        .into_iter()
        .filter(|ask| !matches!(ask, large_read::Cmd::Forget { .. }))
        .collect();
    assert!(
        matches!(&scan[..], [large_read::Cmd::Index { .. }]),
        "a scan: {scan:?}"
    );
    let reads = asks(&step(&mut app, answer(&scan[0], &saved).unwrap()));
    assert!(!reads.is_empty(), "the new windows are read");
    assert!(
        shows(&mut app, "abline 000000") && !shows(&mut app, "loading"),
        "{:?}",
        &screen(&mut app)[..3]
    );
    answer_all(&mut app, &saved, reads);
    assert!(shows(&mut app, "abline 000000"));
    assert!(!app.docs.large_unsaved().unwrap() && !app.docs.large_saving());
}

// DOC-31: the edits made while a save runs stay over the file that it wrote: the draft over the new
// scan does them again, and the next save writes them.
#[test]
fn the_edits_during_a_save_stay_over_the_saved_file() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (saved, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Home);
    typed(&mut app, "b");
    let scan = asks(&step(&mut app, to_docs(written)));
    answer_all(&mut app, &saved, scan);
    assert!(shows(&mut app, "aline 000000") && shows(&mut app, "bline 000001"));
    let (again, _) = save_of(&key(&mut app, KeyCode::Esc), &saved);
    assert!(
        again.starts_with("aline 000000\nbline 000001\nline 000002\n"),
        "{}",
        &again[..40]
    );
}

// A6W-102, WRITE-18: a save that met a change of the file writes nothing and keeps the edits, not
// saved; the view shows the file on the disk, a key does not edit it, the first esc says why, and
// the second esc drops the edits.
#[test]
fn a_changed_file_makes_the_save_a_conflict_and_keeps_the_edits() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let (_, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let scan = asks(&step(&mut app, told(written, Saved::Changed)));
    assert!(
        flash(&app).contains("changed on the disk"),
        "{}",
        flash(&app)
    );
    let theirs = text.replacen("line 000000", "LINE 000000", 1);
    answer_all(&mut app, &theirs, scan);
    assert!(
        app.docs.large_conflict().unwrap() && app.docs.large_unsaved().unwrap(),
        "the edits stay, not saved"
    );
    assert!(
        shows(&mut app, "LINE 000000") && !shows(&mut app, "mine "),
        "the view shows the disk"
    );
    key(&mut app, KeyCode::Char('i'));
    typed(&mut app, "x");
    assert!(flash(&app).contains("changed on the disk") && !shows(&mut app, "xLINE"));
    assert!(
        asks(&key(&mut app, KeyCode::Esc)).is_empty(),
        "no save over the change"
    );
    assert!(write_large::writes(&app) && app.docs.large_warned().unwrap());
    key(&mut app, KeyCode::Esc);
    assert!(!write_large::writes(&app) && !app.docs.large_unsaved().unwrap());
}

// A6W-102, DOC-31: a new scan of other bytes while edits are not saved makes them a conflict, also
// with as many lines as before, and sends their save once; the file did not only grow, so the save
// meets the change, and the scan after it sends no other save. A scan that sees the bytes of their
// base again ends the conflict.
#[test]
fn a_new_scan_with_unsaved_edits_is_a_conflict() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let theirs = text.replacen("000001", "999999", 1);
    let scan = asks(&run(&mut app, tests::touched));
    let cmds = answer_all(&mut app, &theirs, scan);
    assert!(app.docs.large_conflict().unwrap());
    let (_, save) = save_of(&cmds, &text);
    let scan = asks(&step(&mut app, told(save, Saved::Changed)));
    let cmds = answer_all(&mut app, &theirs, scan);
    assert!(app.docs.large_conflict().unwrap() && !saves(&cmds));
    let scan = asks(&run(&mut app, tests::touched));
    answer_all(&mut app, &text, scan);
    assert!(!app.docs.large_conflict().unwrap() && shows(&mut app, "mine line 000000"));
}

// DOC-44, DOC-43, WRITE-18, WRITE-19, WRITE-34 (issue #72): another program appends a line to the file
// while the edits are not saved. The scan that sees it sends their save at once, before any key;
// the runtime keeps them in `name~~`, and the question of the two versions shows. The edits go from
// the draft, the view shows the file on the disk, and esc and the quit lose nothing: the quit does
// not stay.
#[test]
fn an_append_from_outside_keeps_the_edits_beside_the_file_and_asks() {
    use crate::core::shared::large_doc::{Sized, Waiting};
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    let scan = asks(&run(&mut app, tests::touched));
    let cmds = answer_all(&mut app, &grown, scan);
    let (saved, save) = save_of(&cmds, &text);
    assert!(
        saved.starts_with("mine line 000000\n"),
        "the draft of the edits"
    );
    let sized = |text: &str| {
        Some(Sized {
            len: text.len() as u64,
            hash: BaseHash::of(text),
        })
    };
    let waiting = Waiting {
        path: PathBuf::from("/r/big.log"),
        backup: PathBuf::from("/r/big.log~~"),
        file: sized(&grown),
        kept: sized(&saved),
    };
    let scan = asks(&step(&mut app, told(save, Saved::Kept(waiting))));
    let view = app.docs.conflicts_view();
    assert!(view.shows && view.name == "big.log", "{}", view.name);
    assert!(flash(&app).contains("big.log~~"), "{}", flash(&app));
    let cmds = answer_all(&mut app, &grown, scan);
    assert!(!saves(&cmds), "no other save");
    assert!(
        !app.docs.large_unsaved().unwrap() && !app.docs.large_conflict().unwrap(),
        "the edits are in name~~, not in the draft"
    );
    assert!(!shows(&mut app, "mine line"), "the view shows the disk");
    assert!(asks(&key(&mut app, KeyCode::Esc)).is_empty());
    run(&mut app, conflict::quit);
    assert!(app.quit, "the quit leaves at once");
}

// DOC-28: a line that is not read yet shows "loading" and is not edited; the key says why.
#[test]
fn a_line_not_read_cannot_be_edited() {
    let text = text(20_000);
    let mut app = writing(&text);
    key(&mut app, KeyCode::Esc);
    let reads = asks(
        &(0..30)
            .flat_map(|_| key(&mut app, KeyCode::PageDown))
            .collect::<Vec<_>>(),
    );
    assert!(
        !reads.is_empty() && shows(&mut app, "loading"),
        "a page far from the head waits for its read"
    );
    key(&mut app, KeyCode::Char('i'));
    typed(&mut app, "x");
    assert!(flash(&app).contains("still loading"), "{}", flash(&app));
    assert!(!app.docs.large_edited().unwrap());
}

// DOC-32: undo takes back the edits, and redo does them again.
#[test]
fn undo_and_redo_work_on_the_edits() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "ab");
    key(&mut app, KeyCode::Enter);
    assert!(shows(&mut app, "ab ") && shows(&mut app, "line 000000"));
    let undo = |app: &mut App| {
        step(
            app,
            Msg::Key(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL)),
        )
    };
    undo(&mut app);
    assert!(shows(&mut app, "abline 000000"), "the new line is undone");
    undo(&mut app);
    assert!(
        !shows(&mut app, "abline") && shows(&mut app, "line 000000"),
        "the typing is undone"
    );
    step(
        &mut app,
        Msg::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL)),
    );
    assert!(shows(&mut app, "abline 000000"));
}

// WRITE-26, A6W-110: a save that meets a backup that waits writes nothing; the question of the
// backup shows with the bytes of the two files, not their text.
#[test]
fn a_waiting_backup_asks_its_question_without_the_texts() {
    use crate::core::shared::large_doc::{Sized, Waiting};
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "x");
    let (_, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let sized = |len: u64| {
        Some(Sized {
            len,
            hash: BaseHash::of_bytes(&len.to_le_bytes()),
        })
    };
    let waiting = Waiting {
        path: PathBuf::from("/r/big.log"),
        backup: PathBuf::from("/r/big.log~~"),
        file: sized(240_000),
        kept: sized(239_000),
    };
    step(&mut app, told(written, Saved::Waits(waiting)));
    let view = app.docs.conflicts_view();
    let (shows, name, words) = (view.shows, view.name, view.words);
    assert!(
        shows && name == "big.log",
        "the question of /r/big.log shows: {name}"
    );
    assert!(words.contains("240000 bytes"), "{words}");
    assert!(app.docs.large_unsaved().unwrap(), "the edits stay");
}

// WRITE-7: the quit sends the save of the edits, and the exit waits for its answer; a save that
// met a change keeps zendo open once.
#[test]
fn the_quit_saves_the_edits_and_waits_for_the_save() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "x");
    let (_, written) = save_of(&run(&mut app, conflict::quit), &text);
    assert!(
        app.quit && !cli::writes_done(&app),
        "the exit waits for the save"
    );
    step(&mut app, told(written, Saved::Changed));
    assert!(
        !app.quit && flash(&app).contains("quit again"),
        "{}",
        flash(&app)
    );
    run(&mut app, conflict::quit);
    assert!(app.quit, "the second quit leaves");
}

// DOC-32: write mode of a large document shows no line numbers: each row starts with its text.
#[test]
fn write_mode_of_a_large_document_shows_no_line_numbers() {
    let mut app = writing(&text(20_000));
    let rows = screen(&mut app);
    let row = rows
        .iter()
        .find(|row| row.contains("line 000001"))
        .expect("the second line");
    assert!(
        row.trim_start().starts_with("line 000001") && !row.contains(" 2 "),
        "{row}"
    );
}

// WRITE-9, DOC-31: the edits of a large document are saved after a pause of the typing, once; the
// next save waits for the next change.
#[test]
fn the_autosave_saves_the_edits_after_a_pause() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "x");
    let edited = app.wakes.large_edited.expect("the time of the edit");
    assert!(
        wake::timers(&app)
            .iter()
            .any(|(name, at)| *name == "autosave" && at.is_some_and(|at| at > edited))
    );
    let later = times::at(edited + Duration::from_secs(2));
    let cmds = app_step::update(&mut app, Msg::Tick, later);
    let (saved, _) = save_of(&cmds, &text);
    assert_eq!(saved, format!("x{text}"));
    assert!(
        app_step::update(&mut app, Msg::Tick, later)
            .iter()
            .all(|cmd| !matches!(
                cmd,
                Cmd::Docs(docs::Cmd::Large(large_read::Cmd::Save { .. }))
            ))
    );
}

/// The commands of the open of the large document `/r/other.log` in the note pane.
fn open_other(app: &mut App) -> Vec<Cmd> {
    let mut cmds = run(app, |app, cmds| {
        files::open_file(app, cmds, PathBuf::from("/r/other.log"))
    });
    let (ticket, height) = cmds
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
                ticket,
                visible,
                ..
            })) = cmd
            {
                Some((*ticket, visible.height))
            } else {
                None
            }
        })
        .expect("the open");
    cmds.extend(step(
        app,
        Msg::docs(library_io::News::LargeOpened {
            ticket,
            path: PathBuf::from("/r/other.log"),
            budget: BUDGET,
            height,
        }),
    ));
    cmds
}

/// The document of the ask `ask`.
pub(super) fn doc_of(ask: &large_read::Cmd) -> u64 {
    match ask {
        large_read::Cmd::Index { doc, .. }
        | large_read::Cmd::Read { doc, .. }
        | large_read::Cmd::Save { doc, .. }
        | large_read::Cmd::Keep { doc, .. }
        | large_read::Cmd::Forget { doc, .. } => *doc,
    }
}

/// The asks among `asks` for the document `doc`.
fn of(doc: u64, asks: Vec<large_read::Cmd>) -> Vec<large_read::Cmd> {
    asks.into_iter().filter(|ask| doc_of(ask) == doc).collect()
}

/// Answers the scans and reads of the document `doc` among `asks`, and of their answers, with
/// `text`; the commands of the saves that they ask for.
fn answer_doc(app: &mut App, doc: u64, text: &str, asks_now: Vec<large_read::Cmd>) -> Vec<Cmd> {
    let (mut queue, mut saves) = (of(doc, asks_now), Vec::new());
    while let Some(ask) = queue.pop() {
        match answer(&ask, text) {
            Some(msg) => queue.extend(of(doc, asks(&step(app, msg)))),
            None => saves.push(Cmd::docs(ask)),
        }
    }
    saves
}

// A6W-130, WRITE-18: the open of another large document saves the edits of the one in write mode
// first: none is lost.
#[test]
fn another_large_document_saves_the_edits_first() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (saved, _) = save_of(&open_other(&mut app), &text);
    assert_eq!(saved, format!("a{text}"));
    assert!(app.docs.large_saving(), "the exit waits for the save");
}

// A6W-131, WRITE-18: keys typed while a save runs, and then the open of another document: the
// document stays until the save and the scan after it end, then the second save writes them; it
// closes when nothing waits.
#[test]
fn the_edits_typed_during_a_save_are_saved_after_the_document_closes() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (saved, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    assert!(
        of(doc, asks(&open_other(&mut app)))
            .iter()
            .all(|ask| !matches!(ask, large_read::Cmd::Save { .. })),
        "one save runs"
    );
    assert!(
        app.docs.large_kept(doc) && app.docs.large_saving(),
        "the document waits for its save"
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    let saves = answer_doc(&mut app, doc, &saved, scan);
    let (again, written) = save_of(&saves, &saved);
    assert!(again.starts_with("abline 000000\n"), "{}", &again[..20]);
    let scan = asks(&step(&mut app, to_docs(written)));
    let rest = answer_doc(&mut app, doc, &again, scan);
    assert!(
        rest.is_empty() && !app.docs.large_kept(doc) && !app.docs.large_saving(),
        "it closes when its saves end"
    );
}

// A6W-132, A6W-133, WRITE-18: the scan after a save that sees a change from outside makes the
// edits typed during the save a conflict, and the status line says so.
#[test]
fn a_change_after_the_write_is_a_conflict_with_its_message() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (saved, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    let scan = asks(&step(&mut app, to_docs(written)));
    answer_all(
        &mut app,
        &saved.replacen("line 000001", "THEIR 00001", 1),
        scan,
    );
    assert!(app.docs.large_conflict().unwrap());
    assert!(
        flash(&app).contains("changed on the disk"),
        "{}",
        flash(&app)
    );
}

/// Answers each scan of the document `doc` among `asks`, and among the asks of the answers, with
/// `failure`; the commands of the answers.
fn fail_scans(
    app: &mut App,
    doc: u64,
    failure: &Failure,
    asks_now: Vec<large_read::Cmd>,
) -> Vec<Cmd> {
    let (mut queue, mut all) = (of(doc, asks_now), Vec::new());
    while let Some(ask) = queue.pop() {
        let large_read::Cmd::Index { doc, ticket, .. } = ask else {
            continue;
        };
        let cmds = step(
            app,
            to_docs(large_read::News::Indexed {
                doc,
                ticket,
                answer: Err(failure.clone()),
                grown: false,
                more: false,
            }),
        );
        queue.extend(of(doc, asks(&cmds)));
        all.extend(cmds);
    }
    all
}

// A6W-150, WRITE-7: a document that the note pane left, whose scan after its save fails, closes:
// nothing scans it again, and the exit does not wait for it. The save wrote the file, so no edit
// is lost.
#[test]
fn a_left_document_whose_scan_fails_after_its_save_closes() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(&open_other(&mut app), &text);
    let scan = asks(&step(&mut app, to_docs(written)));
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    assert!(
        !app.docs.large_kept(doc) && !app.docs.large_saving(),
        "it closes"
    );
    assert!(!flash(&app).contains("dropped"), "{}", flash(&app));
}

// A6W-150, WRITE-18: a document left during its save, whose scan after the save sees a change at
// each try, closes after the tries; the keys typed during the save go, and the status line says so.
#[test]
fn a_left_document_whose_file_keeps_changing_after_its_save_closes() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    open_other(&mut app);
    let scan = asks(&step(&mut app, to_docs(written)));
    fail_scans(&mut app, doc, &Failure::Changed, scan);
    assert!(
        !app.docs.large_kept(doc) && !app.docs.large_saving(),
        "it closes"
    );
    assert!(flash(&app).contains("dropped"), "{}", flash(&app));
}

// A6W-170, WRITE-7, WRITE-18: the scan after a save fails while the document shows, and then the
// user leaves it: no request of it runs, so it closes at once; the exit does not wait for it, and
// the keys typed after the save go with the words that say so.
// (The keys go in before the scan fails: after it the document shows its failure.)
#[test]
fn a_document_left_after_its_scan_failed_closes() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    typed(&mut app, "b");
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    assert!(
        app.docs.large_waits_for_scan().unwrap() && !app.docs.large_saving(),
        "the draft waits for a scan that does not run"
    );
    open_other(&mut app);
    assert!(
        !app.docs.large_kept(doc) && !app.docs.large_saving(),
        "it closes"
    );
    assert!(flash(&app).contains("dropped"), "{}", flash(&app));
}

// A6W-180, WRITE-7, WRITE-34, FAIL-4: the scan after a save fails while the document shows, and
// the user quits: the exit does not wait for that scan. Keys typed during the save are in no file:
// the first quit stays and names the file, the second quit leaves.
#[test]
fn a_quit_after_the_scan_of_a_save_failed_names_the_edits_and_does_not_wait() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    typed(&mut app, "b");
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    assert!(
        !app.docs.large_saving() && cli::writes_done(&app),
        "the exit waits for no scan"
    );
    run(&mut app, conflict::quit);
    assert!(
        !app.quit && flash(&app).contains("big.log") && flash(&app).contains("quit again"),
        "{}",
        flash(&app)
    );
    // FAIL-4: the message is the warning, which stays while the edits are in no file: a minute
    // later the status bar still shows it, in the color of a warning.
    assert_eq!(info::warning(&app), Some(flash(&app)));
    let later = times::at(times::now().instant + Duration::from_secs(60));
    app_step::update(&mut app, Msg::Tick, later);
    assert_eq!(
        status_color(&mut app, later, "big.log"),
        Some(info::theme(&app).danger),
        "the warning stays, in the color of a warning"
    );
    run(&mut app, conflict::quit);
    assert!(app.quit, "the second quit leaves");
}

// A6W-180, WRITE-7: with no key typed during the save, the edits are in the file: a quit after the
// failed scan leaves at once and waits for nothing.
#[test]
fn a_quit_after_the_scan_of_a_save_failed_leaves_when_no_edit_is_lost() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    run(&mut app, conflict::quit);
    assert!(app.quit && cli::writes_done(&app));
}

// A6W-190, WRITE-34: the user quits while a save runs and keys typed during it wait; the save
// writes, and its scan fails: the keys are in no file, so the exit stops, names the file, and the
// second quit leaves.
#[test]
fn a_scan_that_fails_after_the_quit_keeps_zendo_open_once() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    run(&mut app, conflict::quit);
    assert!(
        app.quit && !cli::writes_done(&app),
        "the exit waits for the save"
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    assert!(
        !app.quit && flash(&app).contains("big.log") && flash(&app).contains("quit again"),
        "{}",
        flash(&app)
    );
    run(&mut app, conflict::quit);
    assert!(app.quit, "the second quit leaves");
}

// A6W-191, WRITE-7: a warning of a quit holds only while the edits are in no file: once a scan
// takes the edits over the saved file again, a key typed after it is saved by the quit.
#[test]
fn a_warning_of_a_quit_ends_when_the_edits_are_safe_again() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (saved, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    let scan = asks(&step(&mut app, to_docs(written)));
    typed(&mut app, "b");
    fail_scans(&mut app, doc, &Failure::Failed("no file".into()), scan);
    run(&mut app, conflict::quit);
    assert!(!app.quit, "the first quit stays");
    let scan = asks(&run(&mut app, tests::touched));
    answer_all(&mut app, &saved, scan);
    typed(&mut app, "c");
    let (again, _) = save_of(&run(&mut app, conflict::quit), &saved);
    assert!(
        again.starts_with("acbline 000000") || again.starts_with("abcline 000000"),
        "{}",
        &again[..20]
    );
    assert!(
        app.quit && !cli::writes_done(&app),
        "the exit waits for the save"
    );
}

// A6W-191, A6W-202, WRITE-7, WRITE-34: a warning of a quit names the keys before it only. A save
// that fails gets one more try at the quit; when it fails too, zendo stays and names the file. A
// key typed after that gets its own try at the next quit, and a quit right after a warning leaves.
#[test]
fn a_key_after_a_warning_is_named_by_the_next_quit() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (_, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let fail = |msg: large_read::News| {
        let large_read::News::Saved {
            doc, ticket, path, ..
        } = msg
        else {
            panic!("no save")
        };
        to_docs(large_read::News::Saved {
            doc,
            ticket,
            path,
            answer: Err("the disk is full".into()),
        })
    };
    step(&mut app, fail(written));
    let (_, again) = save_of(&run(&mut app, conflict::quit), &text);
    step(&mut app, fail(again));
    assert!(
        !app.quit && flash(&app).contains("quit again"),
        "{}",
        flash(&app)
    );
    key(&mut app, KeyCode::Char('i'));
    typed(&mut app, "b");
    let (saved, again) = save_of(&run(&mut app, conflict::quit), &text);
    assert!(
        app.quit && saved.starts_with("abline"),
        "the new key gets a try: {}",
        &saved[..12]
    );
    step(&mut app, fail(again));
    assert!(
        !app.quit && flash(&app).contains("big.log"),
        "the new key is named: {}",
        flash(&app)
    );
    run(&mut app, conflict::quit);
    assert!(app.quit, "the second quit leaves");
}

// A6W-202, WRITE-7: a save that failed gets one more try at the quit: the quit sends it, the exit
// waits for it, and a try that writes lets zendo quit with the edits in the file.
#[test]
fn the_quit_tries_a_failed_save_once_more() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (_, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let large_read::News::Saved {
        doc, ticket, path, ..
    } = written
    else {
        panic!("no save")
    };
    step(
        &mut app,
        to_docs(large_read::News::Saved {
            doc,
            ticket,
            path,
            answer: Err("the disk is full".into()),
        }),
    );
    let (saved, again) = save_of(&run(&mut app, conflict::quit), &text);
    assert!(app.quit && !cli::writes_done(&app) && saved.starts_with("aline 000000"));
    let scan = asks(&step(&mut app, to_docs(again)));
    answer_all(&mut app, &saved, scan);
    assert!(
        app.quit && cli::writes_done(&app),
        "the exit ends with the edits in the file"
    );
}

// COMP-3, COMP-7, TICKET-7: the root turns what the large documents tell through the docs group
// into its own commands and its status line: `i` before the scan ends says why write mode waits,
// and the scan of a document that the note pane leaves is cancelled by the task of its document.
#[test]
fn the_root_turns_what_the_large_documents_tell_into_its_commands() {
    let mut app = tests::app();
    step(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
    );
    let out = run(&mut app, |app, cmds| {
        files::open_file(app, cmds, PathBuf::from("/r/big.log"))
    });
    let (ticket, height) = out
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument {
                ticket,
                visible,
                ..
            })) = cmd
            {
                Some((*ticket, visible.height))
            } else {
                None
            }
        })
        .expect("the open");
    app.focus = Focus::Note;
    let scan = asks(&step(
        &mut app,
        Msg::docs(library_io::News::LargeOpened {
            ticket,
            path: PathBuf::from("/r/big.log"),
            budget: BUDGET,
            height,
        }),
    ));
    let [
        large_read::Cmd::Index {
            doc,
            ticket: scanning,
            ..
        },
    ] = scan[..]
    else {
        panic!("one scan: {scan:?}")
    };
    key(&mut app, KeyCode::Char('i'));
    assert!(flash(&app).contains("still loading"), "{}", flash(&app));
    let cmds = open_other(&mut app);
    let cancel = |cmd: &Cmd| matches!(cmd, Cmd::Safe(SafeCmd::Cancel(Task::Large(of, large_doc::Part::Index), t)) if *of == doc && *t == scanning);
    assert!(
        cmds.iter().any(cancel),
        "the scan of the document that the note pane left is cancelled: {cmds:?}"
    );
}

/// The asks of a copy of the base among `cmds` (DOC-37).
fn copy_asks(cmds: &[Cmd]) -> Vec<large_read::Cmd> {
    asks(cmds)
        .into_iter()
        .filter(|ask| matches!(ask, large_read::Cmd::Keep { .. }))
        .collect()
}

/// The backup that waits beside `/r/big.log` with the version from outside `theirs` and the text
/// of zendo `mine`.
fn waiting_beside(theirs: &str, mine: &str) -> large_doc::Waiting {
    let sized = |text: &str| {
        Some(large_doc::Sized {
            len: text.len() as u64,
            hash: BaseHash::of(text),
        })
    };
    large_doc::Waiting {
        path: PathBuf::from("/r/big.log"),
        backup: PathBuf::from("/r/big.log~~"),
        file: sized(theirs),
        kept: sized(mine),
    }
}

// DOC-39, DOC-37 (issue #72): the first edit over a base asks for its copy, off the loop; the keys
// after it are edits at once, with no wait for the answer, and no second copy is asked meanwhile.
#[test]
fn keys_do_not_wait_for_the_copy() {
    let text = text(20_000);
    let mut app = writing(&text);
    let asked = copy_asks(&typed(&mut app, "m"));
    assert!(
        matches!(&asked[..], [large_read::Cmd::Keep { path, .. }] if path == &PathBuf::from("/r/big.log")),
        "one copy of the file: {asked:?}"
    );
    assert!(copy_asks(&typed(&mut app, "ine ")).is_empty(), "one copy");
    assert!(shows(&mut app, "mine line 000000"), "the keys did not wait");
}

// DOC-40 (issue #72): a copy that fails, as on a full disk, keeps write mode and the edits; what it
// wrote goes, a warning names the file, no copy is asked at each key, and the next save asks again.
#[test]
fn a_copy_that_fails_keeps_the_edits_and_warns() {
    let text = text(20_000);
    let mut app = writing(&text);
    let Some(large_read::Cmd::Keep {
        doc,
        ticket,
        key: copy,
        ..
    }) = copy_asks(&typed(&mut app, "mine ")).pop()
    else {
        panic!("the copy")
    };
    let failed = large_read::News::Kept {
        doc,
        ticket,
        key: copy,
        answer: Err("No space left on device".into()),
    };
    let cmds = step(&mut app, to_docs(failed));
    assert!(
        flash(&app).contains("big.log") && flash(&app).contains("No space left"),
        "{}",
        flash(&app)
    );
    assert!(
        asks(&cmds)
            .iter()
            .any(|ask| matches!(ask, large_read::Cmd::Forget { key: gone, .. } if *gone == copy)),
        "what the copy wrote goes: {cmds:?}"
    );
    assert!(write_large::writes(&app) && app.docs.large_unsaved().unwrap());
    assert!(
        copy_asks(&typed(&mut app, "x")).is_empty(),
        "no ask at each key"
    );
    let cmds = key(&mut app, KeyCode::Esc);
    let asked = asks(&cmds);
    let again = asked
        .iter()
        .position(|ask| matches!(ask, large_read::Cmd::Keep { .. }));
    let save = asked.iter().position(|ask| {
        matches!(ask, large_read::Cmd::Save { copy: Some(c), .. } if Some(c.held) == copy_key(&asked))
    });
    assert!(
        again.is_some() && again < save,
        "the save asks for the copy again, before it, and names it: {cmds:?}"
    );
    let (saved, written) = save_of(&cmds, &text);
    let scan = asks(&step(&mut app, to_docs(written)));
    answer_all(&mut app, &saved, scan);
    key(&mut app, KeyCode::Char('i'));
    assert_eq!(
        copy_asks(&typed(&mut app, "y")).len(),
        1,
        "the copy is asked again"
    );
}

// WRITE-34 (issue #72): a save that finds the file changed and keeps the edits that it sent in
// `name~~` leaves the keys typed during it in no file: a quit does not leave without a word about
// them.
#[test]
fn a_kept_save_with_keys_typed_during_it_keeps_the_quit() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let (saved, save) = save_of(&key(&mut app, KeyCode::Esc), &text);
    key(&mut app, KeyCode::Char('i'));
    typed(&mut app, "more ");
    run(&mut app, conflict::quit);
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    step(
        &mut app,
        told(save, Saved::Kept(waiting_beside(&grown, &saved))),
    );
    assert!(
        app.docs.large_unsaved().unwrap(),
        "the keys typed during the save"
    );
    assert!(!app.quit, "the quit stays for them: {}", flash(&app));
}

/// The app whose save of a conflict, after an append from outside, met a backup that waits: the
/// edits are a conflict whose retry waits for the choice (WRITE-26).
fn retry_after_a_waiting_backup() -> App {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    let scan = asks(&run(&mut app, tests::touched));
    let (saved, save) = save_of(&answer_all(&mut app, &grown, scan), &text);
    step(
        &mut app,
        told(save, Saved::Waits(waiting_beside(&grown, &saved))),
    );
    assert!(app.docs.large_conflict().unwrap() && app.docs.large_unsaved().unwrap());
    app
}

// WRITE-7, WRITE-18, DOC-40 (issue #72): the quit gives a retry that met a backup that waits one
// more try, as for a failed save, and the exit waits for it.
#[test]
fn a_retry_after_a_waiting_backup_goes_at_the_quit() {
    let mut app = retry_after_a_waiting_backup();
    let cmds = run(&mut app, conflict::quit);
    assert!(saves(&cmds), "the quit tries again: {cmds:?}");
}

// WRITE-18, DOC-40 (issue #72): esc sends a retry that met a backup that waits to the save, in
// place of the words that the edits cannot be saved.
#[test]
fn a_retry_after_a_waiting_backup_goes_at_esc() {
    let mut app = retry_after_a_waiting_backup();
    // The first esc closes the question of the backup, which shows over the document.
    key(&mut app, KeyCode::Esc);
    assert!(!app.docs.conflicts_view().shows, "the question is closed");
    let cmds = key(&mut app, KeyCode::Esc);
    assert!(saves(&cmds), "esc saves: {cmds:?}");
}

// WRITE-26, WRITE-18 (issue #72): the choice of the backup of the file starts the retry that waited
// for it: the docs group tells the large document.
#[test]
fn the_choice_of_the_backup_starts_the_retry() {
    use crate::core::shared::backup::{Found, Side};
    use crate::core::shared::backup_io;
    let mut app = retry_after_a_waiting_backup();
    let chosen = backup_io::News::Found {
        path: PathBuf::from("/r/big.log"),
        found: Found::Chosen(Side::File),
    };
    let cmds = step(&mut app, Msg::docs(chosen));
    assert!(saves(&cmds), "the retry goes: {cmds:?}");
}

// DOC-40, DOC-44, A6W-102 (issue #72): while the save that the scan of a change started runs, esc
// does not say that the edits cannot be saved, nor drop them at a second esc: it goes to the save,
// and the answer of the running save decides; a key says that the save runs.
#[test]
fn esc_during_the_recovery_save_waits_for_its_answer() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    let scan = asks(&run(&mut app, tests::touched));
    let cmds = answer_all(&mut app, &grown, scan);
    assert!(saves(&cmds), "the scan starts the save");
    typed(&mut app, "x");
    assert!(!flash(&app).contains("esc twice"), "{}", flash(&app));
    key(&mut app, KeyCode::Esc);
    assert!(!flash(&app).contains("esc twice"), "{}", flash(&app));
    key(&mut app, KeyCode::Esc);
    assert!(app.docs.large_unsaved().unwrap(), "no esc drops the edits");
}

/// The key of the copy that `asks` ask for.
fn copy_key(asks: &[large_read::Cmd]) -> Option<u64> {
    asks.iter().find_map(|ask| match ask {
        large_read::Cmd::Keep { key, .. } => Some(*key),
        _ => None,
    })
}

// DOC-40 (issue #72): the save of a conflict does not ask again for a copy that met other bytes:
// the file is known to have changed, and a copy would read the whole file in the ordered lane for
// nothing.
#[test]
fn the_save_of_a_conflict_asks_no_copy_again() {
    let text = text(20_000);
    let mut app = writing(&text);
    let Some(large_read::Cmd::Keep {
        doc, ticket, key, ..
    }) = copy_asks(&typed(&mut app, "mine ")).pop()
    else {
        panic!("the copy")
    };
    let other = large_read::News::Kept {
        doc,
        ticket,
        key,
        answer: Ok(false),
    };
    step(&mut app, to_docs(other));
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    let scan = asks(&run(&mut app, tests::touched));
    let cmds = answer_all(&mut app, &grown, scan);
    assert!(saves(&cmds), "the scan starts the save of the conflict");
    assert!(copy_asks(&cmds).is_empty(), "no copy: {cmds:?}");
}

/// The answer `msg` of a save that wrote, told as a merge of the same bytes.
fn merged_of(msg: large_read::News) -> Msg {
    let large_read::News::Saved {
        answer: Ok(Saved::Written(written)),
        ..
    } = &msg
    else {
        panic!("a save that wrote")
    };
    let written = written.clone();
    told(msg, Saved::Merged(written))
}

// WRITE-7, WRITE-18 (issue #72): the quit gives the keys typed during a save that merged one more
// try at once, as esc does, in place of the words that a second quit drops them.
#[test]
fn a_quit_after_a_merge_with_keys_typed_during_it_saves_them() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (_, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    step(&mut app, merged_of(written));
    let cmds = run(&mut app, conflict::quit);
    assert!(
        saves(&cmds),
        "the quit saves the keys: {cmds:?} {}",
        flash(&app)
    );
}

// WRITE-19 (issue #72): the question of a backup that a save of a large document made with the text
// of zendo says so, as for a note; it does not call it the backup of a write that did not end.
#[test]
fn a_kept_save_asks_with_the_words_of_a_conflict() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    let scan = asks(&run(&mut app, tests::touched));
    let (saved, save) = save_of(&answer_all(&mut app, &grown, scan), &text);
    step(
        &mut app,
        told(save, Saved::Kept(waiting_beside(&grown, &saved))),
    );
    let words = app.docs.conflicts_view().words;
    assert!(
        words.contains("could not save over that change")
            && words.contains("big.log~~ keeps the text of zendo")
            && !words.contains("did not end"),
        "{words}"
    );
}

// A6W-131, WRITE-18 (issue #72): keys typed during a save that merged go again also when the
// document closed meanwhile: it stays until their save ends.
#[test]
fn keys_typed_during_a_merge_are_saved_after_the_document_closes() {
    let text = text(20_000);
    let mut app = writing(&text);
    let doc = app.docs.large_doc().expect("the view");
    typed(&mut app, "a");
    let (saved, written) = save_of(
        &run(&mut app, |app, cmds| super::send(app, cmds, Step::Save)),
        &text,
    );
    typed(&mut app, "b");
    open_other(&mut app);
    let scan = asks(&step(&mut app, merged_of(written)));
    assert!(
        app.docs.large_kept(doc),
        "the document waits for the save of the keys"
    );
    let saves = answer_doc(&mut app, doc, &saved, scan);
    assert!(
        of(doc, asks(&saves))
            .iter()
            .any(|ask| matches!(ask, large_read::Cmd::Save { .. })),
        "the keys go again: {saves:?}"
    );
}

// WRITE-18, WRITE-19 (issue #72): after the choice of the backup that a save kept while keys were
// typed, only those keys go again: the merge is over the text that the save kept.
#[test]
fn after_the_choice_only_the_keys_typed_during_a_kept_save_go_again() {
    use crate::core::shared::backup::{Found, Side};
    use crate::core::shared::backup_io;
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "mine ");
    let (saved, save) = save_of(&key(&mut app, KeyCode::Esc), &text);
    key(&mut app, KeyCode::Char('i'));
    typed(&mut app, "more ");
    let grown = text.clone() + "OUTSIDE-APPEND\n";
    step(
        &mut app,
        told(save, Saved::Kept(waiting_beside(&grown, &saved))),
    );
    let chosen = backup_io::News::Found {
        path: PathBuf::from("/r/big.log"),
        found: Found::Chosen(Side::File),
    };
    let cmds = step(&mut app, Msg::docs(chosen));
    let merged = asks(&cmds).into_iter().find_map(|ask| match ask {
        large_read::Cmd::Save { draft, .. } => Some(draft.merged().is_some()),
        _ => None,
    });
    assert_eq!(
        merged,
        Some(true),
        "the save goes over the kept text: {cmds:?}"
    );
}

// DOC-40 (issue #72): a save that wrote the file but could not renew the copy of the base says so,
// and names the file.
#[test]
fn a_failed_renewal_of_the_copy_warns() {
    let text = text(20_000);
    let mut app = writing(&text);
    typed(&mut app, "a");
    let (_, written) = save_of(&key(&mut app, KeyCode::Esc), &text);
    let large_read::News::Saved {
        answer: Ok(Saved::Written(wrote)),
        ..
    } = &written
    else {
        panic!("a save that wrote")
    };
    let mut wrote = wrote.clone();
    wrote.copy_failed = Some("No space left on device".into());
    step(&mut app, told(written, Saved::Written(wrote)));
    assert!(
        flash(&app).contains("big.log: saved, but no copy")
            && flash(&app).contains("No space left")
            && flash(&app).contains("the next edit"),
        "{}",
        flash(&app)
    );
}
