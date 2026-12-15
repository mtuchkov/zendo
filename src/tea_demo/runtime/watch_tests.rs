use std::ffi::OsStr;
use std::path::PathBuf;

use notify::event::{AccessKind, Flag, ModifyKind};
use notify::{Event, EventKind};

use super::message;
use crate::tea_demo::core::store::Msg;

fn name() -> Option<&'static OsStr> {
    Some(OsStr::new("state.toml"))
}

fn event(kind: EventKind, file: &str) -> Event {
    Event::new(kind).add_path(PathBuf::from("/data").join(file))
}

const MODIFY: EventKind = EventKind::Modify(ModifyKind::Any);

#[test]
fn a_change_of_the_file_is_a_message() {
    // WRITE-16, WRITE-24: the file counts; its backup, a different file and a read do not.
    assert_eq!(
        message(Ok(event(MODIFY, "state.toml")), name()),
        Some(Msg::Changed)
    );
    assert_eq!(message(Ok(event(MODIFY, "state.toml~")), name()), None);
    assert_eq!(message(Ok(event(MODIFY, "telemetry.jsonl")), name()), None);
    assert_eq!(
        message(
            Ok(event(EventKind::Access(AccessKind::Any), "state.toml")),
            name()
        ),
        None
    );
}

#[test]
fn a_failure_of_the_running_watch_is_a_message() {
    // MSG-7, FAIL-1: the core learns that it does not see the changes from outside any more.
    let failed = message(
        Err(notify::Error::generic("the queue of the system is full")),
        name(),
    );
    assert_eq!(
        failed,
        Some(Msg::WatchFailed("the queue of the system is full".into()))
    );
}

#[test]
fn lost_events_read_the_file_again() {
    // MSG-7, WRITE-11: the watcher cannot say what changed, so the file may be the one.
    let rescan = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert_eq!(message(Ok(rescan), name()), Some(Msg::Changed));
    assert_eq!(
        message(Ok(Event::new(MODIFY)), name()),
        Some(Msg::Changed),
        "an event with no path"
    );
}
