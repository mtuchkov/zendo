//! The asks of the jobs of the agent that the docs group answers with the facts of its documents
//! (D-R1-1; COMP-4): a model and an ask, and what the group gives it.
use super::{Ask, Asked};
use crate::core::docs::navigation::{self, library};
use crate::core::docs::{Docs, Msg, Out, Wish};
use crate::core::shared::TitleJob;
use crate::core::shared::note::Note;
use crate::core::times;
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

/// The group of the repository `/r`.
fn group() -> Docs {
    Docs::of("/r".into(), "/r/docs/notes".into(), times::now())
}

/// The group whose library loaded the note `/r/docs/notes/a.md`, its open document.
fn with_note() -> Docs {
    use crate::core::docs::Cmd;
    let mut d = group();
    let reload = Msg::Navigation(navigation::Msg::Library(library::Msg::Reload));
    let ticket = d
        .update(reload, times::now())
        .into_iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) => Some(ticket),
            _ => None,
        });
    let note = Note::of(
        Path::new("/r/docs/notes/a.md"),
        "# A\nbody\n".to_string(),
        testing::clock().1,
    );
    let loaded = library::Msg::Loaded {
        ticket: ticket.expect("a load"),
        notes: vec![note],
        gone: vec![],
        waiting: vec![],
        busy: vec![],
        held: None,
    };
    d.update(
        Msg::Navigation(navigation::Msg::Library(loaded)),
        times::now(),
    );
    d
}

/// What the group gives the ask `ask`.
fn ask(d: &mut Docs, ask: Ask) -> Option<Asked> {
    let outs = d.update(Msg::Wish(Wish::Ask(ask)), times::now());
    outs.into_iter().find_map(|o| match o {
        Out::Asked(asked) => Some(asked),
        _ => None,
    })
}

/// A job of a title for the float that opened at the start of the day of the tests.
fn job() -> TitleJob {
    TitleJob {
        opened: chrono::DateTime::UNIX_EPOCH.with_timezone(&chrono::Local),
        old: None,
    }
}

// NOTE-22, NOTE-23: a question that starts and its answer get the text of the file as the group
// has it now, none for a file that it does not have.
#[test]
fn a_question_of_a_file_gets_its_text_now() {
    let mut d = with_note();
    let start = ask(&mut d, Ask::MetaStart("docs/notes/a.md".into()));
    let text = Some("# A\nbody\n".to_string());
    let rel = "docs/notes/a.md".to_string();
    let (r, t, note) = (rel.clone(), text.clone(), true);
    assert_eq!(
        start,
        Some(Asked::MetaStart {
            rel: r,
            text: t,
            note
        })
    );
    let done = ask(&mut d, Ask::MetaDone("docs/notes/a.md".into()));
    assert_eq!(done, Some(Asked::MetaDone { rel, text }));
    let other = ask(&mut d, Ask::MetaStart("x.md".into()));
    let none = Asked::MetaStart {
        rel: "x.md".into(),
        text: None,
        note: false,
    };
    assert_eq!(other, Some(none));
}

// FLOAT-18, FLOAT-19: the question for a title names the note of the float by its file, a new note
// by "new note", and a closed float by the file that holds its text; a file that is gone asks
// nothing.
#[test]
fn the_question_for_a_title_gets_the_note() {
    let mut d = group();
    let float = ask(&mut d, Ask::TitleFloat(job()));
    let new = Asked::Title {
        job: job(),
        rel: "new note".into(),
        text: String::new(),
    };
    assert_eq!(float, Some(new));
    let mut d = with_note();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let file = ask(&mut d, Ask::TitleFile { job: job(), path });
    let title = Asked::Title {
        job: job(),
        rel: "docs/notes/a.md".into(),
        text: "# A\nbody\n".into(),
    };
    assert_eq!(file, Some(title));
    let gone = PathBuf::from("/r/docs/notes/gone.md");
    assert_eq!(
        ask(
            &mut d,
            Ask::TitleFile {
                job: job(),
                path: gone
            }
        ),
        None
    );
}

// WORK-12: the recap of the note on screen names the open document; with none, nothing is asked.
#[test]
fn a_recap_names_the_note_on_screen() {
    assert_eq!(ask(&mut group(), Ask::Recap), None);
    let asked = ask(&mut with_note(), Ask::Recap);
    assert_eq!(asked, Some(Asked::Recap("docs/notes/a.md".into())));
}

// FLOAT-18, FLOAT-19: the open float, when it opened and its text; none with no float.
#[test]
fn the_float_is_given_with_its_text() {
    let mut d = group();
    assert_eq!(ask(&mut d, Ask::Float), Some(Asked::Float(None)));
    d.update(Msg::editor_open_float(None), times::now());
    let (opened, text) = (d.float_opened().expect("a float"), d.edit_text());
    assert_eq!(
        ask(&mut d, Ask::Float),
        Some(Asked::Float(Some((opened, text))))
    );
}

// WORK-12: a recap that is ready is named by the title of its document, else by its file.
#[test]
fn a_ready_recap_is_named_by_its_title() {
    let mut d = with_note();
    let flash = |d: &mut Docs, rel: &str| {
        let outs = d.update(Msg::Wish(Wish::RecapReady(rel.into())), times::now());
        outs.into_iter().find_map(|o| match o {
            Out::Flash(words) => Some(words),
            _ => None,
        })
    };
    let a = flash(&mut d, "docs/notes/a.md");
    assert_eq!(a.as_deref(), Some("recap ready: A"));
    let x = flash(&mut d, "x.md");
    assert_eq!(x.as_deref(), Some("recap ready: x.md"));
}
