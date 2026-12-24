//! The changes of the mock agent to the note of the prompt that ask the user nothing: a delete or
//! a rename, as the agent does them with a command, and a quiet change, a line that no tool call
//! tells; and the gate of each change, which waits until the test lets it go, so that the test
//! changes the open document first.
use super::{
    Cx, Result, SessionNotification, SessionUpdate, StopReason, ToolCall, ToolCallStatus, ToolKind,
    stream,
};
use agent_client_protocol::v1::schema::SessionId;
use std::os::unix::process as unix_process;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};
use tokio::time as tokio_time;

/// Wait until the file that the variable `var` names is there; false at once when `var` is not
/// set. The wait also ends when the folder of the file is gone or the process that started the
/// agent ended, so that a failed test leaves no agent behind.
pub(super) async fn until_file(var: &str) -> bool {
    let Some(go) = env::var_os(var) else {
        return false;
    };
    let (go, parent) = (PathBuf::from(go), unix_process::parent_id());
    let folder = go.parent().map(Path::to_path_buf).unwrap_or_default();
    while !go.exists() && folder.is_dir() && unix_process::parent_id() == parent {
        tokio_time::sleep(Duration::from_millis(20)).await;
    }
    true
}

/// With `ZENDO_MOCK_EDIT_UNTIL`, a change of the note and a scripted answer, such as a title,
/// wait until that file is there.
pub(super) async fn gate() {
    until_file("ZENDO_MOCK_EDIT_UNTIL").await;
}

/// `delete the note` and `rename the note`: the mock deletes the note of the prompt, or renames
/// it to `<name>-renamed.md`, with no question, and says so as a tool call that ended. `change the
/// note quietly`: the mock puts its line into the note and tells no tool call, as a command of the
/// agent that changes a file in the background.
pub(super) async fn change(
    cx: &Cx,
    sid: &SessionId,
    file: Option<&Path>,
    question: &str,
    n: u64,
) -> Result<Option<StopReason>> {
    let Some(path) = file else {
        return Ok(None);
    };
    if question == "change the note quietly" {
        gate().await;
        fs::read_to_string(path)
            .and_then(|old| fs::write(path, super::propose(&old)))
            .map_err(agent_client_protocol::Error::into_internal_error)?;
        stream(cx, sid, "Done.").await?;
        return Ok(Some(StopReason::EndTurn));
    }
    let to = match question {
        "delete the note" => None,
        "rename the note" => {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            Some(path.with_file_name(format!("{stem}-renamed.md")))
        }
        _ => return Ok(None),
    };
    gate().await;
    let (kind, title) = match &to {
        Some(to) => (
            ToolKind::Move,
            format!("mv {} {}", path.display(), to.display()),
        ),
        None => (ToolKind::Delete, format!("rm {}", path.display())),
    };
    // A rename writes the text under the new name and deletes the old file, not by `fs::rename`
    // (`src/bin/` writes no file by a rename,
    // crates/zendo-checks/tests/governance/user_data_writes.rs): the watch of zendo takes both as a
    // change of the folder, as it takes the rename event of `mv`, which no test of the mock gives.
    to.map_or(Ok(()), |to| {
        fs::read(path).and_then(|text| fs::write(to, text))
    })
    .and_then(|()| fs::remove_file(path))
    .map_err(agent_client_protocol::Error::into_internal_error)?;
    cx.send_notification(SessionNotification::new(
        sid.clone(),
        SessionUpdate::ToolCall(
            ToolCall::new(format!("file-{n}"), title)
                .kind(kind)
                .status(ToolCallStatus::Completed),
        ),
    ))?;
    stream(cx, sid, "Done.").await?;
    Ok(Some(StopReason::EndTurn))
}
