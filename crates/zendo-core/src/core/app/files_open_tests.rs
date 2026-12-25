//! The command of an open: the core gives the runtime the screen and the margin that the open
//! renders.
use crate::core::app::new::tests;
use crate::core::app::sub::{self, Sub};
use crate::core::app::{App, Cmd, Commands, Config, Msg, files, step};
use crate::core::docs;
use crate::core::docs::{LibraryPlain, PlainMsg};
use crate::core::media::music;
use crate::core::shared::FileRequest;
use crate::core::shared::disk::Look;
use crate::core::shared::library_io;
use crate::core::shared::note::Note;
use crate::core::times;
use std::path::{Path, PathBuf};

// DOC-9, DOC-10: the command of an open carries the margin after the screen, a quarter of the
// screen, so that the runtime renders the screen and the margin with no call into the core.
#[test]
fn the_command_of_an_open_carries_its_margin() {
    let mut app = tests::app();
    step::update(
        &mut app,
        Msg::Resize {
            width: 100,
            height: 30,
        },
        times::now(),
    );
    let mut cmds = Commands::default();
    files::open_file(&mut app, &mut cmds, PathBuf::from("/r/a.md"));
    let visible = step::finish(&mut app, cmds)
        .into_iter()
        .find_map(|cmd| match cmd {
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::OpenDocument { visible, .. })) => {
                Some(visible)
            }
            _ => None,
        });
    let visible = visible.expect("the command of the open");
    assert!(visible.height >= 4, "a screen of rows: {visible:?}");
    assert_eq!(
        visible.margin,
        visible.height / 4,
        "a quarter of the screen: {visible:?}"
    );
}

/// A model under the root `/r` whose library has the notes `notes`.
fn with_notes(notes: &[&str]) -> App {
    let mut app = tests::app_of(Config {
        root: PathBuf::from("/r"),
        notes_dir: PathBuf::from("/r/docs/notes"),
        ..Config::default()
    });
    let reload = Msg::docs(PlainMsg::Library(LibraryPlain::Reload));
    let ticket = step::update(&mut app, reload, times::now())
        .into_iter()
        .find_map(|cmd| match cmd {
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { ticket, .. })) => {
                Some(ticket)
            }
            _ => None,
        })
        .expect("a load of the notes");
    let notes = notes
        .iter()
        .map(|path| Note::of(Path::new(path), "# A\n".to_string(), times::now().local))
        .collect();
    let loaded = library_io::News::Loaded {
        ticket,
        notes,
        gone: Vec::new(),
        busy: Vec::new(),
    };
    let _ = step::update(&mut app, Msg::docs(loaded), times::now());
    app
}

/// The message of the open of the note `path`.
fn open(path: &str) -> Msg {
    let request = FileRequest::OpenFile(PathBuf::from(path));
    Msg::docs(PlainMsg::Library(LibraryPlain::Request(request)))
}

/// The looks at the disk of the commands `cmds`.
fn looks(cmds: Vec<Cmd>) -> Vec<Look> {
    cmds.into_iter()
        .filter_map(|cmd| match cmd {
            Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LookAtDisk(look))) => Some(look),
            _ => None,
        })
        .collect()
}

/// The look of the source of the disk of `app`.
fn watched(app: &App) -> Look {
    sub::subscriptions(app)
        .into_iter()
        .find_map(|sub| match sub {
            Sub::Disk(look) => Some(look),
            _ => None,
        })
        .expect("the source of the disk")
}

/// The steps of a start that asks for the note a, draws the note and answers the question of the
/// music: the screen names the path of the open note.
fn start() -> Vec<Msg> {
    let resize = Msg::Resize {
        width: 100,
        height: 30,
    };
    let music = Msg::sound(music::Msg::Answer(false));
    vec![open(A), resize, Msg::Frame, music, Msg::Tick]
}

const A: &str = "/r/docs/notes/a.md";
const B: &str = "/r/docs/notes/b.md";

// SUB-3, TICKET-1: one number of a look names one question. The look that a new path on the
// screen asks for and the look of the source of the disk under the same number ask the same
// branches, so the source and the core get one answer for the number, not two different ones.
#[test]
fn a_look_and_the_source_ask_one_question_under_one_number() {
    let mut app = with_notes(&[A]);
    let asked: Vec<Look> = start()
        .into_iter()
        .flat_map(|msg| looks(step::update(&mut app, msg, times::now())))
        .collect();
    let watched = watched(&app);
    let asked: Vec<&Look> = asked
        .iter()
        .filter(|l| l.number == watched.number)
        .collect();
    assert!(!asked.is_empty(), "a look under the number of the source");
    assert!(
        asked.iter().all(|look| **look == watched),
        "one question under the number {}: {asked:?} and {watched:?}",
        watched.number
    );
}

/// The look of the last step of the core that asked one, after the step `msg`; under its number
/// the source of the disk asks the question of that look (TICKET-1).
fn step_checked(app: &mut App, last: Option<Look>, msg: Msg) -> Option<Look> {
    let last = looks(step::update(app, msg, times::now())).pop().or(last);
    let watched = watched(app);
    if let Some(asked) = last.as_ref().filter(|l| l.number == watched.number) {
        assert_eq!(*asked, watched, "one question under one number");
    }
    last
}

// SUB-3, TICKET-1: after each step the source of the disk asks under the number of the last look
// of the core the question of that look: the open of another note comes with a new number.
#[test]
fn the_question_of_a_number_does_not_change() {
    let mut app = with_notes(&[A, B]);
    let steps = start()
        .into_iter()
        .chain([open(B), Msg::Tick, open(A), Msg::Frame, Msg::Tick]);
    steps.fold(None, |last, msg| step_checked(&mut app, last, msg));
}
