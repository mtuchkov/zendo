//! The backups of the docs group: the reloads after a choice.
use super::{Docs, Out, PathBuf};
use crate::core::docs;
use crate::core::docs::Msg;
use crate::core::docs::{library, writes};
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

// COMP-5, COMP-6, WRITE-7 (S74-26): the news of a command of the backups goes to the backups as
// their own message; a failed one is told to the root too, which keeps the words of a quit.
#[test]
fn a_failed_command_of_a_backup_is_told_to_the_root() {
    use crate::core::docs::conflicts::{Found, News};
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let failed = News::Found {
        path: path.clone(),
        found: Found::Failed("no room".into()),
    };
    let outs = d.update(Msg::News(failed.into()), testing::now());
    assert!(
        matches!(&outs[..], [Out::Library(library::Out::Flash(f)), Out::BackupFailed(p)] if f.contains("no room") && *p == path),
        "{outs:?}"
    );
    let none = News::Found {
        path,
        found: Found::None,
    };
    let outs = d.update(Msg::News(none.into()), testing::now());
    assert!(
        !outs.iter().any(|o| matches!(o, Out::BackupFailed(_))),
        "{outs:?}"
    );
}
