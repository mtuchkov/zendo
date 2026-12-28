//! The backups of the docs group: the reloads after a choice.
use super::{Docs, Out};
use crate::core::docs;
use crate::core::docs::Msg;
use crate::core::docs::held_texts::in_no_file;
use crate::core::docs::navigation::library;
use crate::core::docs::storage::{self, writes};
use crate::core::times;
use std::path::PathBuf;
use std::slice;

// WRITE-7 (S76-22): every load of the docs group looks at the files of failed writes: also the
// reload after a backup that went with no choice, and after a choice with no text.
#[test]
fn every_load_looks_at_the_files_of_failed_writes() {
    use crate::core::shared::backup::{Found, Side, Version, Versions};
    use crate::core::shared::backup_io::News;
    let mut d = Docs::default();
    let (a, b) = (
        PathBuf::from("/r/docs/notes/a.md"),
        PathBuf::from("/r/docs/notes/b.md"),
    );
    d.storage.update(
        storage::Msg::Writes(writes::Msg::Ask {
            path: a.clone(),
            text: "mine\n".into(),
            known: Some("old\n".into()),
        }),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Written {
                path: a.clone(),
                result: Err("no room".into()),
                request: 0,
            },
        ))),
        times::now(),
    );
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(
            writes::News::Ended {
                path: a.clone(),
                done: 0,
            },
        ))),
        times::now(),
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
    // The runtime tells that the backup of `b` went with no choice of this zendo, and that the
    // version that the user chose for it has no text.
    let found = |found| {
        let path = b.clone();
        Msg::News(News::Found { path, found }.into())
    };
    d.update(Msg::backup_look(b.clone()), times::now());
    assert_eq!(
        extra(d.update(found(Found::None), times::now())),
        slice::from_ref(&a),
        "the reload of a backup that went"
    );
    d.update(Msg::backup_look(b.clone()), times::now());
    let versions = Versions {
        file: Version::Missing,
        backup: Version::Text("zendo\n".into()),
    };
    d.update(found(Found::Both(versions)), times::now());
    assert_eq!(
        extra(d.update(found(Found::Chosen(Side::File)), times::now())),
        [a],
        "the reload after a choice with no text"
    );
}

// COMP-5, COMP-6, WRITE-7 (S74-26): the news of a command of the backups goes to the backups as
// their own message; a failed one is told to the root only for a text in no file that kept a quit
// once, which keeps the words of the quit.
#[test]
fn a_failed_command_of_a_backup_is_told_to_the_root_after_a_quit_stayed() {
    use crate::core::shared::backup::Found;
    use crate::core::shared::backup_io::News;
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let failed = || {
        Msg::News(
            News::Found {
                path: path.clone(),
                found: Found::Failed("no room".into()),
            }
            .into(),
        )
    };
    let outs = d.update(failed(), times::now());
    assert!(
        matches!(&outs[..], [Out::Library(library::Out::Flash(f))] if f.contains("no room")),
        "no quit stayed: {outs:?}"
    );
    in_no_file(&mut d, &path);
    let outs = d.update(Msg::Quit, times::now());
    assert!(outs.iter().any(|o| matches!(o, Out::Stays)), "{outs:?}");
    let outs = d.update(failed(), times::now());
    assert!(
        matches!(&outs[..], [Out::Library(library::Out::Flash(_)), Out::BackupFailed(p)] if *p == path),
        "{outs:?}"
    );
    let none = News::Found {
        path,
        found: Found::None,
    };
    let outs = d.update(Msg::News(none.into()), times::now());
    assert!(
        !outs.iter().any(|o| matches!(o, Out::BackupFailed(_))),
        "{outs:?}"
    );
}

/// The words of the question of the backup of `a.md` after the keep of the text of zendo, with
/// `chosen`, and the look of the two files.
fn keep_words(chosen: bool) -> String {
    use crate::core::shared::backup::{Found, Version, Versions};
    use crate::core::shared::backup_io::News;
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/a.md");
    let keep = Msg::backup_keep(path.clone(), "zendo\nmine\n".into(), chosen);
    d.update(keep, times::now());
    let versions = Versions {
        file: Version::Text("zendo\nother\n".into()),
        backup: Version::Text("zendo\nmine\n".into()),
    };
    let found = News::Found {
        path,
        found: Found::Both(versions),
    };
    d.update(Msg::News(found.into()), times::now());
    d.conflicts_view().words
}

// WRITE-19, S74-22: the keep of the root says whether the file holds the version that the user
// chose before: the question names that version only then.
#[test]
fn the_keep_tells_whether_the_file_holds_the_chosen_version() {
    let chosen = keep_words(true);
    assert!(chosen.contains("the version that you chose"), "{chosen}");
    let outside = keep_words(false);
    assert!(
        outside.contains("The file keeps the version from outside"),
        "{outside}"
    );
}
