use super::{ToolInfo, ToolState};

// ACT-1, ACT-8: a call that is done or failed has ended; one that waits or runs has not.
#[test]
fn a_done_or_failed_call_has_ended() {
    let ended = [
        ToolState::Pending,
        ToolState::Running,
        ToolState::Done,
        ToolState::Failed,
    ]
    .map(ToolState::ended);
    assert_eq!(ended, [false, false, true, true]);
}

// ACT-6, ACT-8: an update takes what it tells and leaves the rest; an empty output keeps the old one.
#[test]
fn an_update_keeps_what_it_leaves_out() {
    let mut info = ToolInfo {
        place: Some("a.rs".into()),
        line: Some(3),
        output: vec!["old".into()],
        ..ToolInfo::default()
    };
    info.merge(ToolInfo {
        error: Some("bad".into()),
        exit: Some(1),
        ..ToolInfo::default()
    });
    assert_eq!(
        (
            info.place.as_deref(),
            info.line,
            info.error.as_deref(),
            info.exit
        ),
        (Some("a.rs"), Some(3), Some("bad"), Some(1))
    );
    assert_eq!(info.output, ["old"]);
    info.merge(ToolInfo {
        output: vec!["new".into()],
        ..ToolInfo::default()
    });
    assert_eq!(info.output, ["new"]);
}
