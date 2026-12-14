//! The screen is a function of the model (chapter 5 of the zendo book): the view reads the model,
//! changes nothing, and builds the whole frame each time.

use crate::common;

use common::{app, key, repo};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use zendo::core::app::{Focus, Msg};

const A: &str = "docs/notes/2026-11-20-a.md";

/// A model with a document that is longer than the screen, the tree and the chat open, and the
/// cursor of the reader below the first screen.
fn long_document(name: &str) -> (std::path::PathBuf, zendo::runtime::Driver) {
    let body: String = (0..150)
        .map(|n| format!("line {n} of the document\n\n"))
        .collect();
    let root = repo(name, &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 140,
        height: 30,
    });
    a.toggle_tree();
    a.open_panel();
    a.focus_on(Focus::Note);
    (0..40).for_each(|_| key(&mut a, KeyCode::Down));
    // A thread that came back in one burst: the counts of the rows of most items are guesses,
    // which a count of the view would correct in the rows that the model holds.
    let (thread, at) = (
        zendo::core::app::info::key(&a),
        zendo::runtime::clock::now(),
    );
    let text = |i: usize| {
        (0..3 + i % 7)
            .map(|k| {
                format!(
                    "item {i} paragraph {k} {}",
                    "word ".repeat(10 + (i * 7 + k * 3) % 60)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    };
    (0..600).for_each(|i| {
        a.send_at(
            Msg::Agent(zendo::agent::Event::Replay {
                key: thread.clone(),
                user: i % 2 == 0,
                text: if i % 2 == 0 {
                    format!("question {i}")
                } else {
                    text(i)
                },
            }),
            at,
        )
    });
    // One fit after the burst, and no key after it: each fit counts a part of the items, and
    // the draws of the tests find the counts of most items still guesses.
    a.send_at(Msg::Tick, at);
    (root, a)
}

/// One frame of the view of `app` on `terminal`.
fn frame(terminal: &mut Terminal<TestBackend>, app: &zendo::core::app::App) -> Vec<String> {
    terminal
        .draw(|f| {
            drop(zendo::core::ui::draw(
                f,
                app,
                app.now,
                zendo::core::editor::Pass::Screen,
                zendo::text::decor::Decor::none(),
            ))
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let width = usize::from(buffer.area.width);
    buffer
        .content()
        .chunks(width)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}

/// The number of the rows of the transcript that the model holds, and its cursor.
type InTranscript = (usize, (usize, usize));

/// What the keys and the mouse changed in the model, and a draw must not change.
fn places(app: &zendo::core::app::App) -> (usize, usize, usize, usize, usize, Focus, InTranscript) {
    // The rows of the transcript that the model holds, and its cursor: the view reads them.
    let transcript = app.agent.view().transcript();
    (
        app.docs.writer().view().scroll(),
        app.docs.writer().view().row(),
        app.docs.writer().view().col(),
        app.docs.tree_view().sel,
        app.docs.tree_view().scroll,
        app.focus,
        (
            app.agent.view().rows(app.agent.threads()).len(),
            transcript.cursor(),
        ),
    )
}

// VIEW-1: the view takes the model by shared reference, so the compiler checks that it changes
// no cursor, no scroll and no flag. Two draws leave each place of the model as it was, and the
// model asks for no command after them.
#[tokio::test]
async fn the_view_does_not_change_the_model() {
    let (root, mut a) = long_document("view-pure");
    let before = places(&a);
    assert!(before.0 > 0, "the reader is scrolled: {before:?}");
    assert!(
        before.6.0 > 600,
        "the transcript has the rows of its thread: {before:?}"
    );
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let first = frame(&mut terminal, &a);
    let second = frame(&mut terminal, &a);
    assert_eq!(places(&a), before, "the draws changed no place");
    assert_eq!(first, second);
    assert!(a.asks_now().is_empty(), "the draws asked for no command");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-2, VIEW-3: the view builds the whole frame from the model: a terminal that showed a
// different screen and a new terminal show the same lines after one draw.
#[tokio::test]
async fn the_same_model_gives_the_same_screen() {
    let (root, a) = long_document("view-same");
    let mut new = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let mut used = Terminal::new(TestBackend::new(140, 30)).unwrap();
    used.draw(|f| {
        let area = f.area();
        f.buffer_mut().set_style(
            area,
            ratatui::style::Style::new().bg(ratatui::style::Color::Red),
        );
        for at in area.positions() {
            f.buffer_mut()[at].set_symbol("X");
        }
    })
    .unwrap();
    let (on_new, on_used) = (frame(&mut new, &a), frame(&mut used, &a));
    assert!(
        on_new.iter().any(|row| row.contains("line ")),
        "the document shows: {on_new:#?}"
    );
    assert_eq!(
        on_new, on_used,
        "no cell of the screen before shows through"
    );
    assert_eq!(
        new.backend().buffer(),
        used.backend().buffer(),
        "the styles are the same too"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// One frame of `app` at the time `at`: its cells, and the elements that it names for the mouse.
fn frame_at(
    app: &mut zendo::runtime::Driver,
    at: std::time::Instant,
) -> (
    ratatui::buffer::Buffer,
    Vec<(ratatui::layout::Rect, zendo::core::app::Target)>,
) {
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|f| hits = app.draw_alone(f, zendo::runtime::clock::at(at)))
        .unwrap();
    (terminal.backend().buffer().clone(), hits)
}

// VIEW-5, VIEW-8: the button of a session that started to blink at T0 changes only its style
// with the time. The frames at T0, at T0 + 100 ms and at T0 + 500 ms have the same symbols in
// the same cells and the same elements for the mouse; only the style differs.
#[tokio::test]
async fn an_animation_changes_only_the_style() {
    use std::time::{Duration, Instant};
    let (root, mut a) = long_document("view-blink");
    let start = Instant::now();
    a.attention_msg(zendo::core::attention::Msg::Blink { slot: 1, at: start });
    let frames: Vec<_> = [0, 100, 500]
        .map(|ms| frame_at(&mut a, start + Duration::from_millis(ms)))
        .into();
    let symbols = |buffer: &ratatui::buffer::Buffer| {
        buffer
            .content()
            .iter()
            .map(|cell| cell.symbol().to_string())
            .collect::<Vec<_>>()
    };
    assert!(
        symbols(&frames[0].0).concat().contains("F7"),
        "the button of the blinking session shows"
    );
    for (buffer, hits) in &frames[1..] {
        assert_eq!(
            symbols(buffer),
            symbols(&frames[0].0),
            "each symbol stays in its cell"
        );
        assert_eq!(
            hits, &frames[0].1,
            "the elements for the mouse are the same"
        );
    }
    assert!(
        frames[0].0 != frames[1].0 && frames[1].0 != frames[2].0 && frames[0].0 != frames[2].0,
        "the style follows the time"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-1, MSG-3: the draw of the runtime takes the time of the frame and writes nothing into the
// model: the time of the model is the time of its last message.
#[tokio::test]
async fn the_draw_does_not_change_the_time_of_the_model() {
    use std::time::Duration;
    let (root, a) = long_document("view-time");
    let before = a.now;
    let later = zendo::runtime::clock::at(before.instant + Duration::from_secs(90_000));
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    terminal.draw(|f| drop(a.draw_alone(f, later))).unwrap();
    assert_eq!(
        a.now, before,
        "the draw left the time of the model as it was"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A first model for a repository that is not on the disk, at the time `at`, and the ticket of
/// its first load of the notes.
fn first_model(
    root: &std::path::Path,
    at: zendo::core::app::At,
) -> (zendo::core::app::App, zendo::core::app::Ticket) {
    let config = zendo::core::app::Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: "no-such-agent".into(),
        user_config: root.join("config.toml"),
        ..Default::default()
    };
    let (core, first) = zendo::core::app::new::init(
        config,
        &zendo::setup::config::UserConfig::default(),
        zendo::core::app::Machine::default(),
        at,
        zendo::runtime::app_identity(),
        false,
    );
    let ticket = first
        .into_iter()
        .find_map(|c| {
            if let zendo::core::app::Cmd::Docs(zendo::core::docs::Cmd::Library(
                zendo::core::library::Cmd::LoadNotes { ticket, .. },
            )) = c
            {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("the first load");
    (core, ticket)
}

/// A visit, played on `core` from its first model with message times after `at`: the notes come
/// and the newest opens, the user opens the chat and goes back to the note, selects two of its
/// lines when `select` says so, and the agent answers in the chat.
fn visit(
    core: &mut zendo::core::app::App,
    root: &std::path::Path,
    (at, ticket): (zendo::core::app::At, zendo::core::app::Ticket),
    select: bool,
) {
    let after = |ms: u64| zendo::core::app::At {
        instant: at.instant + std::time::Duration::from_millis(ms),
        local: at.local + chrono::Duration::milliseconds(ms as i64),
    };
    let key = |code| {
        Msg::Key(ratatui::crossterm::event::KeyEvent::new(
            code,
            ratatui::crossterm::event::KeyModifiers::NONE,
        ))
    };
    let note = zendo::docs::notes::Note::of(
        &root.join("docs/notes/2026-11-20-a.md"),
        "# A\n\nfirst line\n\nsecond line\n\nthird line\n".to_string(),
        at.local,
    );
    let mut log = vec![
        (
            Msg::Resize {
                width: 140,
                height: 30,
            },
            after(1),
        ),
        (
            Msg::Docs(zendo::core::docs::News::Library(
                zendo::core::library::News::Loaded {
                    ticket,
                    notes: vec![note],
                    gone: Vec::new(),
                    busy: Vec::new(),
                },
            )),
            after(2),
        ),
    ];
    // `c` opens the chat, two `tab` go back to the note, `v` starts a selection.
    let keys = [
        KeyCode::Char('c'),
        KeyCode::Tab,
        KeyCode::Tab,
        KeyCode::Char('j'),
        KeyCode::Char(if select { 'v' } else { 'j' }),
        KeyCode::Char('j'),
    ];
    log.extend(
        keys.into_iter()
            .enumerate()
            .map(|(i, code)| (key(code), after(100 + 50 * i as u64))),
    );
    for (msg, at) in log {
        zendo::core::app::step::update(core, msg, at);
    }
    let thread = zendo::core::app::info::key(core);
    zendo::core::app::step::update(
        core,
        Msg::Agent(zendo::agent::Event::Text {
            key: thread,
            text: "an answer of the agent".into(),
        }),
        after(500),
    );
    zendo::core::app::step::update(core, Msg::Tick, after(3000));
}

/// The model at the end of a visit, built from the first model and the messages alone.
fn visited(
    root: &std::path::Path,
    at: zendo::core::app::At,
    select: bool,
) -> zendo::core::app::App {
    let (mut core, ticket) = first_model(root, at);
    visit(&mut core, root, (at, ticket), select);
    core
}

/// The screen of `core` at the time `at`, with no cache.
fn screen_at(core: &zendo::core::app::App, at: zendo::core::app::At) -> ratatui::buffer::Buffer {
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    terminal
        .draw(|f| {
            drop(zendo::core::app::fit::draw(
                core,
                f,
                at,
                zendo::text::decor::Decor::none(),
            ))
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

// MODEL-1: the model holds all the state that the screen shows. A copy of the model at the end of
// a visit with an open note, a selection and a chat, built from the same first model and the same
// messages (`App` has no `Clone`), drawn with the same cache at the same time, gives the same
// screen as the model of the visit. A state outside the model would show in a screen drawn after
// another visit: the visit with no selection, built first and built again after the others, and
// the first model, drawn again after them, give their first screens.
#[test]
fn a_copy_of_the_model_gives_the_same_screen() {
    let root = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-view-copy-{}",
        zendo::runtime::test_folder::tag()
    )));
    let at = zendo::runtime::clock::now();
    let end = zendo::core::app::At {
        instant: at.instant + std::time::Duration::from_secs(5),
        local: at.local + chrono::Duration::seconds(5),
    };
    let plain = screen_at(&visited(&root, at, false), end);
    let model = visited(&root, at, true);
    let screen = screen_at(&model, end);
    let text: String = screen.content().iter().map(|cell| cell.symbol()).collect();
    assert!(
        text.contains("second line") && text.contains("an answer of the agent"),
        "the note and the chat show: {text}"
    );
    assert_ne!(screen, plain, "the selection shows");
    assert_eq!(
        screen_at(&visited(&root, at, false), end),
        plain,
        "the visit with no selection gives its screen also after the other visit"
    );
    assert_eq!(
        screen_at(&model, end),
        screen,
        "the model gives its screen also after another visit"
    );
    let copy = visited(&root, at, true);
    assert_eq!(
        screen_at(&copy, end),
        screen,
        "the copy gives the same screen"
    );
}
