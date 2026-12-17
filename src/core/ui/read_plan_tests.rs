//! The key of the rows of the read view in the model (DOC-2), and the head of a note before the
//! fit of a change.
use super::{App, read_area, read_key};
use crate::core::app::new::tests;
use crate::core::app::new::tests::state_in;
use crate::core::app::query;
use crate::core::app::{Cmd, Focus, Msg, fit, info, step};
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::core::editor::Msg as EditorMsg;
use crate::core::shared::FileRequest;
use crate::core::shared::note::Note;
use crate::core::shared::state::Recap;
use crate::core::{docs, editor, library, pointer, ui, work};
use crate::testing;
use crate::text::decor::Decor;
use crate::text::markdown;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::path::PathBuf;

fn note(body: &str) -> Note {
    Note::new(
        "/r/docs/notes/2026-11-20-a.md".into(),
        "A".into(),
        None,
        chrono::Local::now(),
        body.to_string(),
    )
}

// DOC-2, DOC-7: each change of the text or of the head gives another key, also one that keeps
// the length: a task that is checked, a recap with another word of the same length.
#[test]
fn each_change_of_the_text_or_the_head_gives_another_key() {
    let mut app = tests::app();
    let (open, done) = (note("# A\n\n- [ ] tea\n"), note("# A\n\n- [x] tea\n"));
    let key = |app: &App, n: &Note| read_key(app, editor::Pass::Front, &n.facts(), 60).0;
    assert_ne!(key(&app, &open), key(&app, &done), "a checked task");
    let recap = |text: &str| Recap {
        text: text.into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    state_in(&mut app).show_recap = true;
    let rel = info::rel(&app, &open.path);
    // The model lays the rows of each recap before a fit takes the head (S81-121).
    let lay = |app: &mut App, text: &str| {
        let now = query::now(app);
        drop(tests::docs_in(app).update(
            docs::Msg::Work(work::Msg::LayRecap {
                text: text.into(),
                width: 60,
            }),
            now,
        ))
    };
    state_in(&mut app).file(&rel).recap = Some(recap("- Decides: the hall."));
    lay(&mut app, "- Decides: the hall.");
    let first = key(&app, &open);
    state_in(&mut app).file(&rel).recap = Some(recap("- Decides: the room."));
    lay(&mut app, "- Decides: the room.");
    assert_ne!(key(&app, &open), first, "a recap of the same length");
    assert_eq!(
        key(&app, &open),
        key(&app, &open),
        "the same model gives the same key"
    );
}

/// The note of the tests of a change before its fit.
pub(crate) const A: &str = "/r/docs/notes/2026-11-20-a.md";

/// The app on a screen of `width` by `height`, with the note `path` of `body` open in read mode
/// and the note pane in focus: the open is answered as the runtime answers it, with the blocks of
/// the rows that the screen shows (DOC-9).
pub(crate) fn opened(path: &str, body: &str, (width, height): (u16, u16)) -> App {
    let mut app = tests::app();
    let open = PlainMsg::Library(LibraryPlain::Request(FileRequest::OpenFile(path.into())));
    let focus = Msg::Mouse(pointer::Msg::Focus(Focus::Note));
    let msgs = [Msg::Resize { width, height }, Msg::docs(open), focus];
    let mut cmds: Vec<Cmd> = msgs
        .into_iter()
        .flat_map(|msg| step::update(&mut app, msg, testing::now()))
        .collect();
    while let Some(cmd) = cmds.pop() {
        if let Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument {
            ticket,
            path,
            text,
            wrap,
            visible,
        })) = cmd
        {
            let body = text.unwrap_or_else(|| body.to_string());
            // The blocks of the open, as the runtime makes them (`perform_files::open_document`).
            let around = (visible.height, visible.lead, visible.margin);
            let size = (wrap.code(), wrap.width(&body));
            let kept = markdown::Kept::opened(&path, &body, size, visible.line, around);
            let read = Note::of(&path, body, chrono::Local::now());
            let news = library::News::Opened {
                ticket,
                path,
                read: Some(Box::new(read)),
                kept: Some(Box::new(kept)),
                refused: None,
            };
            cmds.extend(step::update(&mut app, Msg::docs(news), testing::now()));
        }
    }
    app
}

/// A key of the user with no modifier.
pub(crate) fn key(app: &mut App, code: KeyCode) {
    let key = KeyEvent::from(code);
    drop(step::update(app, Msg::Key(key), testing::now()));
}

/// The fit of a change that went into the model with no message, as the runtime corrected it
/// before its next draw: the fit, and the end of a step.
pub(crate) fn fit_now(app: &mut App) {
    drop(step::run(app, fit::fit));
}

/// The rows of the screen of `app` of `width` by `height`, drawn after a message, as the loop
/// draws it (MSG-8).
pub(crate) fn screen(app: &mut App, (width, height): (u16, u16)) -> Vec<String> {
    drop(step::update(app, Msg::Frame, testing::now()));
    let mut term = Terminal::new(TestBackend::new(width, height)).expect("a test terminal");
    term.draw(|f| drop(fit::draw(app, f, testing::now(), Decor::none())))
        .expect("a draw");
    let buf = term.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

/// The head of the read view of the note that shows, as the fit of the model asks for it.
fn head_now(app: &App) -> String {
    let note = info::note_facts(app).expect("the note");
    let area = ui::layout(app, editor::Pass::Front)
        .note_area()
        .expect("the note pane");
    let width = usize::from(read_area(app, area).1.width);
    read_key(app, editor::Pass::Front, &note, width)
        .1
        .join("\n")
}

// DOC-2, BUDGET-1 (D21-4): the head takes the tags of the model only while the model is of the
// text that the note pane holds: a new text of the note pane, from outside, has the tags of the new
// text in its head and in its key before the model takes it.
#[test]
fn the_head_has_the_tags_of_a_new_text_before_the_model_takes_it() {
    let mut app = opened(A, "# Idea\n\nAAAA #alpha\n", (80, 30));
    let shown = screen(&mut app, (80, 30)).join("\n");
    assert!(shown.contains("#alpha"), "{shown}");
    // The head as the fit of the model asks for it, after the new text and before the model.
    let hold = EditorMsg::Hold {
        path: PathBuf::from(A),
        text: "# Idea\n\nBBBB #bravo".into(),
    };
    let now = query::now(&app);
    drop(tests::docs_in(&mut app).update(docs::Msg::Editor(hold), now));
    let head = head_now(&app);
    assert!(
        head.contains("#bravo") && !head.contains("#alpha"),
        "the head of the new text: {head}"
    );
}

// VIEW-6, DOC-2 (D21-3): while the model is of an earlier version of the text of write mode, the
// head scans the tags of the text under the app and the version: two apps in one thread with
// different texts of one note at the same version each have the tags of their own text.
#[test]
fn two_apps_have_the_tags_of_their_own_text_before_the_model_takes_it() {
    let write = |line: &str| {
        let mut app = opened(A, "# Idea\n\nthe body\n", (80, 30));
        key(&mut app, KeyCode::Char('i'));
        assert_eq!(
            query::docs(&app).writer().mode(),
            editor::Mode::Write,
            "write mode"
        );
        screen(&mut app, (80, 30));
        // The head as the fit of the model asks for it, after the edit and before the model.
        let edit = EditorMsg::Line {
            row: 2,
            text: line.to_string(),
        };
        let now = query::now(&app);
        drop(tests::docs_in(&mut app).update(docs::Msg::Editor(edit), now));
        let head = head_now(&app);
        (app, head)
    };
    let (first, head) = write("AAAA #alpha");
    assert!(head.contains("#alpha"), "{head}");
    let (second, head) = write("BBBB #bravo");
    assert_eq!(
        query::docs(&second).writer().editor().version(),
        query::docs(&first).writer().editor().version(),
        "the same version"
    );
    assert!(
        head.contains("#bravo") && !head.contains("#alpha"),
        "the tags of its own text: {head}"
    );
}
