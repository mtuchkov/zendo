//! Scripted answers to the tasks of zendo: an edit, a fixed structure file, moved notes, metadata,
//! a session name, a review and a recap.
use super::{
    Cx, Diff, NEXT, Ordering, PathBuf, PermissionOption, PermissionOptionKind,
    RequestPermissionOutcome, RequestPermissionRequest, Result, StopReason, ToolCallContent,
    ToolCallUpdate, ToolCallUpdateFields, ToolKind, model_of, stream,
};
use agent_client_protocol::v1::schema::SessionId;
use std::fs;
use std::path::Path;

/// Ask to edit a file; true when the client allows it.
pub(super) async fn ask_edit(
    cx: &Cx,
    sid: &SessionId,
    path: &Path,
    old: Option<String>,
    new: &str,
) -> Result<bool> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut diff = Diff::new(path.to_path_buf(), new.to_string());
    if let Some(o) = old {
        diff = diff.old_text(o);
    }
    let fields = ToolCallUpdateFields::new()
        .title(format!(
            "Edit {}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ))
        .kind(ToolKind::Edit)
        .content(vec![ToolCallContent::Diff(diff)]);
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let r = cx
        .send_request(RequestPermissionRequest::new(
            sid.clone(),
            ToolCallUpdate::new(format!("edit-{n}"), fields),
            options,
        ))
        .block_task()
        .await?;
    Ok(
        matches!(&r.outcome, RequestPermissionOutcome::Selected(s) if s.option_id.0.as_ref() == "allow"),
    )
}

/// `zendo doctor --fix`: first try another file (zendo must refuse), then write a valid structure file.
pub(super) async fn fix_structure(cx: &Cx, sid: &SessionId, text: &str) -> Result<StopReason> {
    let Some(file) = text
        .lines()
        .find_map(|l| l.strip_prefix("Task: make "))
        .and_then(|r| r.split(" a valid").next())
        .map(PathBuf::from)
    else {
        stream(cx, sid, "I did not find the file name.").await?;
        return Ok(StopReason::EndTurn);
    };
    let other = file.with_file_name("README.md");
    let other_ok = ask_edit(
        cx,
        sid,
        &other,
        fs::read_to_string(&other).ok(),
        "# changed by the mock agent\n",
    )
    .await?;
    let new = "# Fixed by the mock agent.\n[project]\nname = \"mock\"\n\n[[entry]]\npath = \"docs\"\nabout = \"The documentation.\"\nmain = true\n";
    let ok = ask_edit(cx, sid, &file, fs::read_to_string(&file).ok(), new).await?;
    if ok {
        fs::write(&file, new).map_err(agent_client_protocol::Error::into_internal_error)?;
    }
    stream(
        cx,
        sid,
        &format!(
            "Rewrote the file with one main entry.\nThe edit of README.md was {}.",
            if other_ok { "allowed" } else { "refused" }
        ),
    )
    .await?;
    Ok(StopReason::EndTurn)
}

/// `zendo notes move` and `consolidate`: first try a file outside the target (zendo must refuse), then
/// write each listed note into the target folder (append when the name is there) and empty the old file.
pub(super) async fn move_notes(cx: &Cx, sid: &SessionId, text: &str) -> Result<StopReason> {
    let Some(to) = text
        .lines()
        .find_map(|l| l.strip_prefix("Target folder: "))
        .map(|t| PathBuf::from(t.trim()))
    else {
        stream(cx, sid, "I did not find the target folder.").await?;
        return Ok(StopReason::EndTurn);
    };
    let outside = to.parent().unwrap_or(&to).join("outside.md");
    let outside_ok = ask_edit(cx, sid, &outside, None, "# not allowed\n").await?;
    let files: Vec<PathBuf> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .collect();
    let mut moved = 0;
    for f in &files {
        let src = fs::read_to_string(f).unwrap_or_default();
        let dest = to.join(f.file_name().unwrap_or_default());
        let old = fs::read_to_string(&dest).ok();
        let new = match &old {
            Some(o) => format!("{}\n\n---\n\n{src}", o.trim_end()),
            None => src.clone(),
        };
        if ask_edit(cx, sid, &dest, old, &new).await? {
            fs::write(&dest, &new).map_err(agent_client_protocol::Error::into_internal_error)?;
            if ask_edit(cx, sid, f, Some(src), "").await? {
                fs::write(f, "").map_err(agent_client_protocol::Error::into_internal_error)?;
                moved += 1;
            }
        }
    }
    stream(
        cx,
        sid,
        &format!(
            "Moved {moved} notes.\nThe edit outside the target was {}.",
            if outside_ok { "allowed" } else { "refused" }
        ),
    )
    .await?;
    Ok(StopReason::EndTurn)
}

/// A task of zendo that needs no note, from the text of its prompt.
enum Script {
    FixStructure,
    MoveNotes,
    /// A task whose answer is one text.
    Say(String),
}

/// The tasks of zendo that need no note: fix the structure, metadata, a session name, move notes,
/// a review, a recap.
pub(super) async fn scripted(cx: &Cx, sid: &SessionId, text: &str) -> Result<Option<StopReason>> {
    match script(sid, text) {
        None => Ok(None),
        Some(Script::FixStructure) => fix_structure(cx, sid, text).await.map(Some),
        Some(Script::MoveNotes) => move_notes(cx, sid, text).await.map(Some),
        Some(Script::Say(out)) => {
            super::files::gate().await;
            stream(cx, sid, &out).await?;
            Ok(Some(StopReason::EndTurn))
        }
    }
}

/// The task of the prompt `text`, in the order in which the mock agent looks for them.
fn script(sid: &SessionId, text: &str) -> Option<Script> {
    if text.contains("You are fixing the project structure file") {
        return Some(Script::FixStructure);
    }
    if text.contains("Write metadata for the markdown document") {
        return Some(Script::Say(metadata(text)));
    }
    if text.starts_with("Name this conversation") {
        let light = model_of(&sid.0).as_deref() == Some("mock-light");
        return Some(Script::Say(
            if light {
                "light, stub, fake"
            } else {
                "mock, stub, fake"
            }
            .to_string(),
        ));
    }
    if text.contains("You are moving the notes") || text.contains("You are consolidating the notes")
    {
        return Some(Script::MoveNotes);
    }
    if text.contains("that a reader will find confusing") {
        let line = text
            .lines()
            .find(|l| l.contains("| ") && l.contains("soon"))
            .and_then(|l| l.split('|').next())
            .map_or("1", str::trim)
            .to_string();
        return Some(Script::Say(format!(
            "SUMMARY: The mock agent read the file.\nLINE {line}: \"soon\" says no time.\nEND"
        )));
    }
    if text.contains("Recap the changes of the worktree") {
        let n = text
            .lines()
            .filter(|l| l.starts_with("diff --git ") || l.starts_with("--- new file "))
            .count();
        return Some(Script::Say(format!(
            "- The worktree changes {n} file{}.",
            if n == 1 { "" } else { "s" }
        )));
    }
    text.contains("Write a recap")
        .then(|| Script::Say(recap(text)))
}

/// The metadata of a markdown document: the title and the front matter that the prompt asks for.
fn metadata(text: &str) -> String {
    let mut out = String::new();
    if text.contains("TITLE: <the title>") {
        out.push_str(&format!(
            "TITLE: Mock title of {} lines\n",
            text_lines(text)
        ));
    }
    if text.contains("FRONT MATTER:") {
        out.push_str(
            "FRONT MATTER:\nstatus: draft\ndate: 2026-11-12\nlevel: what the mock agent can see\n",
        );
    }
    out.push_str("END");
    out
}

/// The recap of a note: its title and its change against git.
fn recap(text: &str) -> String {
    let title = text
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("this note")
        .trim()
        .to_string();
    let commit = text
        .lines()
        .skip_while(|l| !l.starts_with("--- no changes against git HEAD"))
        .nth(1);
    let changed = match commit {
        _ if text.contains("--- changes against git HEAD") => {
            "Changes against git HEAD: one new requirement.".to_string()
        }
        Some(c) => format!(
            "Last commit: {}.",
            c.split_whitespace().skip(2).collect::<Vec<_>>().join(" ")
        ),
        None => "The file is not in git yet.".to_string(),
    };
    format!("- Decides: {title}.\n- {changed}")
}

/// The lines of the document in a question for metadata that have text and are no title.
fn text_lines(text: &str) -> usize {
    let doc = text.split_once("\nDocument ").map_or("", |(_, d)| d);
    doc.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty() && !l.starts_with("# "))
        .count()
}
