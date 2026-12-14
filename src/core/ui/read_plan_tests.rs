//! The key of the rows of the read view in the model (DOC-2).
use super::{App, Note, read_key};
use crate::core::app::info;
use crate::core::app::new::tests;
use crate::core::{docs, editor, work};
use crate::setup::state::Recap;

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
    let key = |app: &App, n: &Note| read_key(app, editor::Pass::Front, n, 60).0;
    assert_ne!(key(&app, &open), key(&app, &done), "a checked task");
    let recap = |text: &str| Recap {
        text: text.into(),
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    app.state.show_recap = true;
    let rel = info::rel(&app, &open.path);
    // The model lays the rows of each recap before a fit takes the head (S81-121).
    let lay = |app: &mut App, text: &str| {
        drop(app.docs.update(
            docs::Msg::Work(work::Msg::LayRecap {
                text: text.into(),
                width: 60,
            }),
            app.now,
        ))
    };
    app.state.file(&rel).recap = Some(recap("- Decides: the hall."));
    lay(&mut app, "- Decides: the hall.");
    let first = key(&app, &open);
    app.state.file(&rel).recap = Some(recap("- Decides: the room."));
    lay(&mut app, "- Decides: the room.");
    assert_ne!(key(&app, &open), first, "a recap of the same length");
    assert_eq!(
        key(&app, &open),
        key(&app, &open),
        "the same model gives the same key"
    );
}
