//! Read mode of a large document with the answers of a fake runtime: the scan and the reads of a
//! text in memory, in blocks of 1 KiB.
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::read::large as read_large;
use crate::core::app::{
    App, Cmd, Commands, Focus, Msg, files, info, note_tabs, read as app_read, step as app_step,
    write_large,
};
use crate::core::app::{PointerMsg, selection};
use crate::core::screen::pointer;
use crate::core::shared::large_doc;
use crate::core::shared::large_read;
use crate::core::shared::large_read::{Scan, Stamp};
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::{docs, shared, ui};
use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
use crate::text::decor::Decor;
use crate::text::select::{Region, Selection};
use crate::text::windows;
use crate::text::windows::LineIndex;
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};
use zendo_test_support::testing;
use zendo_test_support::testing::screen::test_terminal;

/// The budget of the windows in these tests: a head and a tail of 8 KiB, a ring of 48 KiB.
const BUDGET: u64 = 64 << 10;

/// The message of the root that gives the answer `news` to the large documents, through the docs
/// group (COMP-6).
fn told(news: large_read::News) -> Msg {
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

/// The scans and the reads among `cmds`, without the ones that a cancel among them ends.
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

/// The answer of the runtime to `ask` for the file that holds `text`.
fn answer(ask: &large_read::Cmd, text: &str) -> Msg {
    told(match ask.clone() {
        large_read::Cmd::Index { doc, ticket, .. } => {
            let mut index = LineIndex::new(1024);
            index.push(text.as_bytes());
            let sums = (0..(text.len() as u64).div_ceil(1024)).collect();
            let scan = Scan {
                index,
                sums,
                stamp: Stamp {
                    len: text.len() as u64,
                    ..Stamp::default()
                },
            };
            large_read::News::Indexed {
                doc,
                ticket,
                answer: Ok(Box::new(scan)),
                grown: false,
                more: false,
            }
        }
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
        large_read::Cmd::Save { .. } => panic!("no save in read mode"),
    })
}

/// Answers each of `asks`, and each ask of the answers, until none is left.
fn answer_all(app: &mut App, text: &str, mut asks_now: Vec<large_read::Cmd>) {
    while let Some(ask) = asks_now.pop() {
        let more = step(app, answer(&ask, text));
        asks_now.extend(asks(&more));
    }
}

/// The app on a screen of 100 by 30 with the large document `/r/big.log` open, before the answer
/// of its scan: the commands of the open.
fn opened(app: &mut App) -> Vec<Cmd> {
    opened_in(app, BUDGET)
}

/// `opened` with windows of `budget` bytes.
fn opened_in(app: &mut App, budget: u64) -> Vec<Cmd> {
    opened_by(app, budget, files::open_file)
}

/// `opened_in` with the open of `open`, which may set the place of the open.
fn opened_by(
    app: &mut App,
    budget: u64,
    open: impl FnOnce(&mut App, &mut Commands, PathBuf),
) -> Vec<Cmd> {
    step(
        app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
    );
    let mut cmds = Commands::default();
    let path = PathBuf::from("/r/big.log");
    open(app, &mut cmds, path.clone());
    let out = app_step::finish(app, cmds);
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
    step(
        app,
        Msg::docs(library_io::News::LargeOpened {
            ticket,
            path,
            budget,
            height,
        }),
    )
}

/// The rows of the note pane, one string for each row of the screen.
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

/// The screen shows the line `n` of the text.
fn shows(app: &mut App, n: usize) -> bool {
    screen(app)
        .iter()
        .any(|row| row.contains(&format!("line {n:06}")))
}

fn loading(app: &mut App) -> bool {
    screen(app).iter().any(|row| row.contains("loading…"))
}

// DOC-27, DOC-28 (A6b stage 3a): a file larger than the budget of its windows opens from them, not read
// whole: until its scan ends the view is loading; then the head shows when its read ends.
#[test]
fn a_large_document_shows_loading_rows_then_its_text() {
    let mut app = tests::app();
    let text = text(20_000);
    let scan = asks(&opened(&mut app));
    assert!(
        matches!(&scan[..], [large_read::Cmd::Index { known: None, .. }]),
        "one scan: {scan:?}"
    );
    assert!(info::note_facts(&app).is_none(), "no note holds the text");
    assert!(loading(&mut app) && !shows(&mut app, 0));
    let reads = asks(&step(&mut app, answer(&scan[0], &text)));
    assert!(loading(&mut app), "the reads wait");
    answer_all(&mut app, &text, reads);
    assert!(
        shows(&mut app, 0) && !loading(&mut app),
        "{:?}",
        screen(&mut app)
    );
}

/// The app with the large document of `text` open, its scan and its first reads answered.
fn read(text: &str) -> App {
    let mut app = tests::app();
    let scan = asks(&opened(&mut app));
    answer_all(&mut app, text, scan);
    app
}

// DOC-27 (A6b stage 3a): End shows the last lines from the tail window, with no read; Home the
// first lines from the head.
#[test]
fn end_shows_the_tail_with_no_read() {
    let text = text(20_000);
    let mut app = read(&text);
    assert!(
        asks(&key(&mut app, KeyCode::End)).is_empty(),
        "the tail holds the end"
    );
    assert!(shows(&mut app, 19_999) && !shows(&mut app, 0) && !loading(&mut app));
    assert!(asks(&key(&mut app, KeyCode::Home)).is_empty());
    assert!(shows(&mut app, 0) && !shows(&mut app, 19_999));
}

// DOC-28 (A6b stage 3a): a page down far from the head and the tail asks for a read of the place:
// the view is loading until the read ends, then shows its lines. The key does not wait for it.
#[test]
fn a_page_down_reads_the_place_and_shows_loading_then_text() {
    let text = text(20_000);
    let mut app = read(&text);
    for _ in 0..40 {
        let reads = asks(&key(&mut app, KeyCode::PageDown));
        if reads.is_empty() {
            continue;
        }
        assert!(
            matches!(&reads[..], [large_read::Cmd::Read { .. }]),
            "one read: {reads:?}"
        );
        assert!(
            loading(&mut app),
            "the lines wait for the read: {:?}",
            screen(&mut app)
        );
        answer_all(&mut app, &text, reads);
        assert!(!loading(&mut app));
        let top = app.docs.large_place().expect("the view").0;
        assert!(shows(&mut app, top) && shows(&mut app, top + 25));
        return;
    }
    panic!("no page down left the head");
}

// DOC-32 (A6b stage 5b): write mode on a large document starts; an action that needs the whole text
// is refused with a line that says why.
#[test]
fn write_mode_starts_and_a_whole_text_action_is_refused_with_its_line() {
    let mut app = read(&text(20_000));
    key(&mut app, KeyCode::Char('i'));
    assert!(write_large::writes(&app), "write mode is on");
    key(&mut app, KeyCode::Esc);
    assert!(!write_large::writes(&app));
    key(&mut app, KeyCode::Char('v'));
    let flash = app.status.view().said.unwrap_or_default();
    assert!(
        flash.starts_with("select does not work here") && flash.contains("larger than 64 KB"),
        "{flash}"
    );
}

/// The work of `keys` after the open of a document of `lines` lines: the bytes of the windows that
/// the keys and the draws looked at, the commands, and the bytes that the reads asked for.
fn work_of_keys(lines: usize, keys: &[KeyCode]) -> (u64, usize, u64) {
    let text = text(lines);
    let mut app = read(&text);
    key(&mut app, KeyCode::End);
    screen(&mut app);
    let looked = windows::looked();
    let (mut cmds, mut bytes) = (0, 0);
    for code in keys {
        let asked = asks(&key(&mut app, *code));
        screen(&mut app);
        cmds += asked.len();
        bytes += asked
            .iter()
            .map(|ask| {
                if let large_read::Cmd::Read { read, .. } = ask {
                    read.bytes.end - read.bytes.start
                } else {
                    0
                }
            })
            .sum::<u64>();
        answer_all(&mut app, &text, asked);
        screen(&mut app);
    }
    (windows::looked() - looked, cmds, bytes)
}

// A6b stage 3a, BUDGET-1: the keys that move in a large document do the same work in a
// document ten times as long: the lines of the screen, not of the file.
#[test]
fn a_key_does_no_work_in_the_size_of_the_file() {
    // Past the tail window, one read of the place; then the cursor, the head and the tail.
    let mut keys = vec![KeyCode::PageUp; 30];
    keys.extend([
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::PageDown,
        KeyCode::Home,
        KeyCode::PageDown,
        KeyCode::End,
    ]);
    // Lengths of whole blocks of 256 lines: the lines lie in the blocks the same way at the end.
    let (short, long) = (work_of_keys(20_480, &keys), work_of_keys(204_800, &keys));
    assert!(
        short.1 > 0 && short.2 < BUDGET,
        "a read of the place: {short:?}"
    );
    assert!(
        short.0 > 0 && short.0 < 1 << 20,
        "the bytes of the screens: {short:?}"
    );
    assert_eq!(short, long, "the same work in a file ten times as long");
}

// A6b stage 3a: the wheel over the note pane moves the view of a large document.
#[test]
fn the_wheel_moves_the_view() {
    let mut app = read(&text(20_000));
    let mut cmds = Commands::default();
    app_read::wheel(&mut app, &mut cmds, false, 5);
    assert!(
        app_step::finish(&mut app, cmds)
            .iter()
            .all(|cmd| !matches!(cmd, Cmd::Docs(docs::Cmd::Large(_)))),
        "the head holds the view"
    );
    assert_eq!(app.docs.large_place(), Some((5, 8)));
    assert!(shows(&mut app, 5) && !shows(&mut app, 4));
}

/// `lines` lines of `width` bytes with their newline: `line 000000 ` and then `x`.
fn long_text(lines: usize, width: usize) -> String {
    (0..lines)
        .map(|n| format!("line {n:06} {}\n", "x".repeat(width - 13)))
        .collect()
}

/// Answers each of `asks`, and each ask of the answers, until none is left or `most` asks were
/// answered: the asks answered.
fn answer_some(
    app: &mut App,
    text: &str,
    mut asks_now: Vec<large_read::Cmd>,
    most: usize,
) -> usize {
    let mut answered = 0;
    while let Some(ask) = asks_now.pop().filter(|_| answered < most) {
        answered += 1;
        let more = step(app, answer(&ask, text));
        asks_now.extend(asks(&more));
    }
    answered
}

// DOC-28 (A6b read off the loop), A6W-90: a view whose lines the ring cannot hold whole settles in a
// bounded number of reads, at the open and after each move: no read is asked again without an end,
// and each line of the screen shows its text or its start, none stays loading. A line longer than
// the ring shows its start.
#[test]
fn a_view_of_long_lines_settles() {
    for (budget, width) in [
        (BUDGET, 1_800),
        (2 * BUDGET, 4_000),
        (2 * BUDGET, 20_000),
        (2 * BUDGET, 120_000),
    ] {
        let text = long_text((3 << 20) / width + 100, width);
        let mut app = tests::app();
        let scan = asks(&opened_in(&mut app, budget));
        let mut answered = vec![answer_some(&mut app, &text, scan, 300)];
        for code in [
            KeyCode::PageDown,
            KeyCode::PageDown,
            KeyCode::End,
            KeyCode::PageUp,
        ] {
            let reads = asks(&key(&mut app, code));
            answered.push(answer_some(&mut app, &text, reads, 300));
            assert!(
                answered.iter().all(|n| *n < 60),
                "lines of {width} bytes: the asks of the opens and the keys {answered:?}"
            );
            let view = app.docs.large_window().expect("the view");
            let rows = screen(&mut app);
            assert!(!loading(&mut app), "lines of {width} bytes: {rows:?}");
            assert!(
                view.clone()
                    .all(|n| rows.iter().any(|row| row.contains(&format!("line {n:06}")))),
                "lines of {width} bytes, {view:?}: {rows:?}"
            );
        }
    }
}

/// The app with the large document of `text` open by `open`, its scan and its reads answered.
fn read_by(text: &str, open: impl FnOnce(&mut App, &mut Commands, PathBuf)) -> App {
    let mut app = tests::app();
    let scan = asks(&opened_by(&mut app, BUDGET, open));
    answer_all(&mut app, text, scan);
    app
}

/// An open at `place`, as find, the file of a step and the place of a session set it after the
/// open.
fn at(place: shared::Place) -> impl FnOnce(&mut App, &mut Commands, PathBuf) {
    move |app, cmds, path| {
        files::open_file(app, cmds, path);
        files::when_open(app, cmds, place);
    }
}

/// The view of `app` has its top at `top` and its cursor at `row`, and the screen shows that line.
fn shows_at(mut app: App, (top, row): (usize, usize), what: &str) {
    assert_eq!(app.docs.large_place(), Some((top, row)), "{what}");
    assert!(
        shows(&mut app, row) && !loading(&mut app),
        "{what}: {:?}",
        screen(&mut app)
    );
}

// DOC-28 (A6b), A6W-92: the place of an open goes to the view of a large document once its scan counted
// its lines, and the owner reads that place: a hit of find, the line of a link and of a step at
// their line near the top of the screen, the place of a session with its top.
#[test]
fn a_large_document_opens_at_the_place_of_the_open() {
    use crate::core::shared::Place;
    let text = text(20_000);
    shows_at(
        read_by(&text, at(Place::Line(5_000))),
        (4_997, 5_000),
        "a hit of find",
    );
    let link = |app: &mut App, cmds: &mut Commands, path| {
        note_tabs::open_in_tab(app, cmds, path, Some(12_001))
    };
    shows_at(read_by(&text, link), (11_997, 12_000), "a link");
    shows_at(
        read_by(
            &text,
            at(Place::Step {
                line: 15_000,
                output: None,
            }),
        ),
        (14_997, 15_000),
        "the line of a step",
    );
    let session = Place::At {
        scroll: 9_990,
        row: 3,
        col: 0,
        text: Some((10_000, 0)),
        anchor: None,
    };
    shows_at(
        read_by(&text, at(session)),
        (9_990, 10_000),
        "the place of a session",
    );
}

// DOC-28, INTER-15 (A6b), A6W-92: the line of a step past the end of a large document opens at its last
// line, and the status line says so.
#[test]
fn a_line_past_the_end_of_a_large_document_says_so() {
    let app = read_by(
        &text(20_000),
        at(shared::Place::Step {
            line: 30_000,
            output: None,
        }),
    );
    let flash = app.status.view().said.unwrap_or_default();
    assert!(flash.contains("the file has no line 30001"), "{flash}");
    let top = app.docs.large_place().expect("the view").0;
    shows_at(app, (top, 19_999), "the last line");
}

/// The words of the status line, if any.
fn said(app: &App) -> String {
    app.status.view().said.unwrap_or_default()
}

/// The large document of `app` opens again by `open`: the scans and the reads that the open and
/// its answer ask.
fn reopen(
    app: &mut App,
    open: impl FnOnce(&mut App, &mut Commands, PathBuf),
) -> Vec<large_read::Cmd> {
    let mut cmds = Commands::default();
    let path = PathBuf::from("/r/big.log");
    open(app, &mut cmds, path.clone());
    let out = app_step::finish(app, cmds);
    let mut asks_now = asks(&out);
    if let Some((ticket, height)) = out.iter().find_map(|cmd| {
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
    }) {
        asks_now.extend(asks(&step(
            app,
            Msg::docs(library_io::News::LargeOpened {
                ticket,
                path,
                budget: BUDGET,
                height,
            }),
        )));
    }
    asks_now
}

/// The scans and the reads that a look at the disk asks for the large document of `app`.
fn look(app: &mut App) -> Vec<large_read::Cmd> {
    let mut cmds = Commands::default();
    tests::touched(app, &mut cmds);
    asks(&app_step::finish(app, cmds))
}

// DOC-28, INTER-15 (A6b), A6W-120: a large document that grew after its last scan opens again at a
// line of its new part: the place waits for the scan that starts at that open, not for the scan
// before it, which still ran at the open and counted the file as it was, and lands on its line with
// no word that the file has no such line.
#[test]
fn an_open_of_a_grown_large_document_waits_for_its_new_scan() {
    let mut app = read_by(&text(20_000), files::open_file);
    let before = look(&mut app);
    let mut later = reopen(
        &mut app,
        at(shared::Place::Step {
            line: 25_000,
            output: None,
        }),
    );
    for ask in before {
        later.extend(asks(&step(&mut app, answer(&ask, &text(20_000)))));
    }
    assert!(
        !said(&app).contains("no line"),
        "the scan before the open: {}",
        said(&app)
    );
    answer_all(&mut app, &text(30_000), later);
    assert!(!said(&app).contains("no line"), "{}", said(&app));
    shows_at(app, (24_997, 25_000), "the line in the new part");
}

// DOC-28, INTER-15 (A6b), A6W-120: a line past the end of the scan of the open is said to be past
// the end; when a later scan of the grown file counts it, the view goes to that line and the words
// go.
#[test]
fn a_line_that_a_later_scan_counts_takes_the_view_there() {
    let mut app = read_by(
        &text(20_000),
        at(shared::Place::Step {
            line: 25_000,
            output: None,
        }),
    );
    assert!(
        said(&app).contains("the file has no line 25001"),
        "{}",
        said(&app)
    );
    let scan = look(&mut app);
    answer_all(&mut app, &text(30_000), scan);
    assert!(!said(&app).contains("no line"), "{}", said(&app));
    shows_at(
        app,
        (24_997, 25_000),
        "the line that the later scan counted",
    );
}

/// The commands of `f` on the app.
fn run(app: &mut App, f: impl FnOnce(&mut App, &mut Commands)) -> Vec<Cmd> {
    let mut cmds = Commands::default();
    f(app, &mut cmds);
    app_step::finish(app, cmds)
}

// DOC-28, DOC-32, INTER-15 (A6b), A6W-140: a move or an edit of the user while the place of an open
// of the large document that shows waits for its scan drops that place: the scan leaves the view
// where the user put it. Write mode starts during the scan once it was on before. The place of an
// open of another document stays for that document.
#[test]
fn a_move_while_the_place_of_an_open_waits_drops_the_place() {
    type Way = fn(&mut App) -> Vec<Cmd>;
    let ways: [(&str, Way); 4] = [
        ("End", |app| key(app, KeyCode::End)),
        ("the wheel", |app| {
            run(app, |app, cmds| {
                assert!(read_large::wheel(app, cmds, false, 100))
            })
        }),
        ("a line down in write mode", |app| {
            [KeyCode::Char('i'), KeyCode::Down]
                .into_iter()
                .flat_map(|code| key(app, code))
                .collect()
        }),
        ("a letter in write mode", |app| {
            [KeyCode::Char('i'), KeyCode::Char('x')]
                .into_iter()
                .flat_map(|code| key(app, code))
                .collect()
        }),
    ];
    let text = text(20_000);
    for (what, way) in ways {
        let mut app = read_by(&text, files::open_file);
        if what.contains("write mode") {
            key(&mut app, KeyCode::Char('i'));
            key(&mut app, KeyCode::Esc);
        }
        let mut later = reopen(&mut app, at(shared::Place::Line(5_000)));
        later.extend(asks(&way(&mut app)));
        let writes = write_large::writes(&app);
        assert_eq!(writes, what.contains("write mode"), "{what}");
        let put = app.docs.large_place();
        answer_all(&mut app, &text, later);
        assert_eq!(app.docs.large_place(), put, "{what}");
    }
    let mut app = read_by(&text, files::open_file);
    run(&mut app, |app, cmds| {
        at(shared::Place::Line(7))(app, cmds, PathBuf::from("/r/other.md"))
    });
    key(&mut app, KeyCode::End);
    assert_eq!(
        app.docs.library_view().place,
        Some(&shared::Place::Line(7)),
        "the place of the other document"
    );
}

// DOC-28, COMP-6: an answer of the runtime goes from `step` through the news of the docs group to
// the owner of its document, which asks for its first reads.
#[test]
fn an_answer_goes_through_the_step_to_its_owner() {
    let mut app = tests::app();
    let open = opened(&mut app);
    let scan = asks(&open)
        .into_iter()
        .find(|ask| matches!(ask, large_read::Cmd::Index { .. }))
        .expect("the scan");
    let cmds = step(&mut app, answer(&scan, &text(7)));
    assert!(
        asks(&cmds).iter().any(|ask| matches!(
            ask,
            large_read::Cmd::Read {
                part: large_doc::Part::Head,
                ..
            }
        )),
        "{cmds:?}"
    );
}

// PANES-70, DOC-27: the read view of a large document keeps no rows in the model: a drag of the
// mouse there copies the cells of the screen, as before, and not the empty text of no rows.
#[test]
fn a_drag_in_a_large_document_reads_the_cells_of_the_screen() {
    let mut app = read(&text(20_000));
    let start = Selection::start(Region::Note, Rect::new(0, 0, 80, 20), 2, 3);
    app.pointer.update(PointerMsg::Press(Some(start)));
    let mut cmds = Commands::default();
    selection::released(&mut app, &mut cmds, start, false);
    assert_eq!(cmds.clip, None, "no copy of no rows");
    let cmds = app_step::finish(&mut app, cmds);
    assert!(
        cmds.iter()
            .any(|c| matches!(c, Cmd::Pointer(pointer::Cmd::ReadScreen(s)) if *s == start)),
        "{cmds:?}"
    );
}

/// The app on a screen of 100 by 30 with the small document `/r/small.md` open in the note pane:
/// its tab names it (TABS-5).
fn on_small(app: &mut App) {
    app.cfg.root = PathBuf::from("/r");
    step(
        app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
    );
    let small = PathBuf::from("/r/small.md");
    let ticket = open_ticket(app, &small);
    app.focus = Focus::Note;
    let note = Note::of(&small, "# small\n\ntext\n".to_string(), testing::clock().1);
    step(
        app,
        Msg::docs(library_io::News::Opened {
            ticket,
            path: small,
            read: Some(Box::new(note)),
            kept: None,
            refused: None,
        }),
    );
    step(app, Msg::Tick);
    assert_eq!(shown_tab_name(app), Some("small.md".to_string()));
}

/// The ticket of the open of `path`, as the user opens it.
fn open_ticket(app: &mut App, path: &Path) -> u64 {
    let mut cmds = Commands::default();
    files::open_file(app, &mut cmds, path.to_path_buf());
    app_step::finish(app, cmds)
        .iter()
        .find_map(|cmd| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { ticket, .. })) = cmd
            {
                Some(*ticket)
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("the open of {}", path.display()))
}

/// The name of the active tab in the tab row of the screen.
fn shown_tab_name(app: &App) -> Option<String> {
    let (paths, active) = note_tabs::tab_paths(app, read_place::Pass::Front);
    paths.get(active).cloned()
}

// TABS-5, TABS-24 (acceptance finding AT8, issue #85): a large file that opens after a small one shows
// its own name in the tab row, not the name of the small one, and its tab holds it.
#[test]
fn a_large_file_names_its_tab() {
    let mut app = tests::app();
    on_small(&mut app);
    let scan = asks(&opened(&mut app));
    answer_all(&mut app, &text(20_000), scan);
    step(&mut app, Msg::Tick);
    assert_eq!(
        app.docs.library_view().current,
        Some(&PathBuf::from("/r/big.log")),
        "the note pane shows big.log"
    );
    let held = note_tabs::active_tab(&app).map(|d| d.path.clone());
    assert_eq!(
        (shown_tab_name(&app), held),
        (Some("big.log".to_string()), Some("big.log".to_string()))
    );
}

// TABS-5, TABS-24 (acceptance finding AT8, issue #85): a file that cannot be read as text shows its own
// name in the tab row, not the name of the document before it.
#[test]
fn an_unreadable_file_names_its_tab() {
    let mut app = tests::app();
    on_small(&mut app);
    let bin = PathBuf::from("/r/data.bin");
    let ticket = open_ticket(&mut app, &bin);
    step(
        &mut app,
        Msg::docs(library_io::News::Opened {
            ticket,
            path: bin.clone(),
            read: None,
            kept: None,
            refused: Some("stream did not contain valid UTF-8".to_string()),
        }),
    );
    step(&mut app, Msg::Tick);
    assert_eq!(
        app.docs.library_view().current,
        Some(&bin),
        "the note pane shows data.bin"
    );
    assert_eq!(shown_tab_name(&app), Some("data.bin".to_string()));
}
