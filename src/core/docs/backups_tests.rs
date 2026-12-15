//! The backups of the docs group: the reloads after a choice.
use super::{Docs, Out, PathBuf};
use crate::core::docs::Msg;
use crate::core::{docs, library, writes};
use crate::testing;
use std::slice;

// WRITE-7 (S76-22): every load of the docs group looks at the files of failed writes: also the
// reload after a backup that went with no choice, and after a choice with no text.
#[test]
fn every_load_looks_at_the_files_of_failed_writes() {
    let mut d = Docs::default();
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    d.writes.update(writes::Msg::Ask {
        path: a.clone(),
        text: "mine\n".into(),
        known: Some("old\n".into()),
    });
    d.update(
        Msg::Writes(writes::Msg::News(writes::News::Written {
            path: a.clone(),
            result: Err("no room".into()),
        })),
        testing::now(),
    );
    d.update(
        Msg::Writes(writes::Msg::News(writes::News::Ended {
            path: a.clone(),
            done: 0,
        })),
        testing::now(),
    );
    let extra = |outs: Vec<Out>| {
        outs.into_iter()
            .find_map(|o| {
                if let Out::Do(docs::Cmd::Library(library::Cmd::LoadNotes { extra, .. })) = o {
                    Some(extra)
                } else {
                    None
                }
            })
            .expect("a load")
    };
    assert_eq!(
        extra(d.went(b.clone(), testing::now())),
        slice::from_ref(&a),
        "the reload of a backup that went"
    );
    assert_eq!(
        extra(d.no_text_chosen(b, false, testing::now())),
        [a],
        "the reload after a choice with no text"
    );
}
