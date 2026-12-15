use super::drops;
use notify::EventKind;
use notify::event::{MetadataKind, ModifyKind, RemoveKind, RenameMode};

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
        (EventKind::Modify(ModifyKind::Metadata(MetadataKind::Any)), false),
    ];
    for (kind, dropped) in cases {
        assert_eq!(drops(&kind), dropped, "{kind:?}");
    }
}
