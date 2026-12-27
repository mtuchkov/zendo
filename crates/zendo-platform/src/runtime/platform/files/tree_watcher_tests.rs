use super::{Heard, drops, heard_of};
use crate::runtime::platform::files::given_paths::Given;
use notify::event::{CreateKind, MetadataKind, ModifyKind, RemoveKind, RenameMode};
use notify::{Event, EventKind};
use std::fs;
use std::os::unix::fs::symlink;
use zendo_test_support::test_folder;

// FILES-101: an event of a path that went or moved away drops the watches of the path; a move to
// the path, the two ends of a move, and a change of the rights or the times do not.
#[test]
fn only_a_removal_or_a_move_away_drops_the_watches() {
    let cases = [
        (EventKind::Remove(RemoveKind::Folder), true),
        (EventKind::Modify(ModifyKind::Name(RenameMode::From)), true),
        (EventKind::Modify(ModifyKind::Name(RenameMode::Any)), true),
        (EventKind::Modify(ModifyKind::Name(RenameMode::To)), false),
        (EventKind::Modify(ModifyKind::Name(RenameMode::Both)), false),
        (
            EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any)),
            false,
        ),
    ];
    for (kind, dropped) in cases {
        assert_eq!(drops(&kind), dropped, "{kind:?}");
    }
}

// FILES-101 (#214): the event of a folder that the user gave through a link comes with the real
// path on macOS; the source gets the path in the form given, so that it finds its folder. The event
// is made by the test: inotify of Linux tells the given path.
#[test]
fn an_event_by_the_real_path_of_a_linked_folder_tells_the_given_path() {
    let base = test_folder::own(test_folder::temp("zendo-tree-watcher-linked"));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("real/src")).unwrap();
    symlink(base.join("real"), base.join("link")).unwrap();
    let real = base.join("real").canonicalize().unwrap();
    let given = Given::default();
    given.note(&base.join("link/src"));
    let event = Event::new(EventKind::Create(CreateKind::File)).add_path(real.join("src/new.rs"));
    let Some(Heard::Paths { paths, .. }) = heard_of(Ok(event), &given) else {
        panic!("a change of a path")
    };
    assert_eq!(paths, vec![base.join("link/src/new.rs")]);
}
