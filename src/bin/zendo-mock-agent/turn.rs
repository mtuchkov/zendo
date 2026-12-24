//! One turn of the mock agent: the scripted tasks, a blocked shell command, or an answer that
//! proposes one line for the note.
use super::files;
use super::tasks::scripted;
use super::{
    ContentBlock, Cx, Diff, Duration, NEXT, Ordering, PathBuf, PermissionOption,
    PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
    Result, SessionNotification, SessionUpdate, StopReason, ToolCall, ToolCallContent,
    ToolCallStatus, ToolCallUpdate, ToolCallUpdateFields, ToolKind, model_of, prompt_text, propose,
    setting_of, stream,
};
use agent_client_protocol::v1::schema::SessionId;
use std::path::Path;
use std::process::Stdio;
use std::{env, fs, process as std_process, time as std_time};
use tokio::time as tokio_time;

pub(super) async fn turn(cx: Cx, p: PromptRequest) -> Result<StopReason> {
    let sid = p.session_id.clone();
    let text = prompt_text(&p);
    let file = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Note file: "))
        .map(|s| PathBuf::from(s.trim()));
    let question = text
        .rsplit("Question:")
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if let Some(stop) = quick(&cx, &sid, &p, &text, &question).await? {
        return Ok(stop);
    }
    if let Some(stop) = scripted(&cx, &sid, &text).await? {
        return Ok(stop);
    }
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    if let Some(path) = &file {
        let id = format!("read-{n}");
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::ToolCall(
                ToolCall::new(id, format!("Read {}", path.display()))
                    .kind(ToolKind::Read)
                    .status(ToolCallStatus::Completed),
            ),
        ))?;
        tokio_time::sleep(Duration::from_millis(150)).await;
    }
    if question.to_lowercase().contains("shell") {
        return ask_shell(&cx, &sid, n).await;
    }
    if question == "ask me" {
        return ask_user(&cx, &sid).await;
    }
    if let Some(secs) = question.strip_prefix("background ") {
        background(&cx, &sid, n, secs).await?;
        return if question.contains("slow") {
            slow(&cx, &sid, n).await
        } else {
            Ok(StopReason::EndTurn)
        };
    }
    if question.contains("slow") {
        return slow(&cx, &sid, n).await;
    }
    if let Some(stop) = files::change(&cx, &sid, file.as_deref(), &question, n).await? {
        return Ok(stop);
    }
    answer(&cx, &sid, &p, &question).await?;
    let Some(path) = file else {
        stream(&cx, &sid, "No note file was in the prompt.").await?;
        return Ok(StopReason::EndTurn);
    };
    propose_edit(&cx, &sid, &path, n).await
}

/// The answers of one line: a slash command, the name of an image, the settings of the session.
async fn quick(
    cx: &Cx,
    sid: &SessionId,
    p: &PromptRequest,
    text: &str,
    question: &str,
) -> Result<Option<StopReason>> {
    if text.starts_with('/') {
        stream(cx, sid, &format!("ran the command: {text}")).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if text.starts_with("Name this image") {
        let image = p.prompt.iter().any(|b| matches!(b, ContentBlock::Image(_)));
        stream(cx, sid, if image { "Red Button" } else { "no image" }).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if question == "which settings" {
        let (model, effort) = (
            model_of(&sid.0).unwrap_or_else(|| "default".into()),
            setting_of(&sid.0, "reasoning_effort").unwrap_or_else(|| "medium".into()),
        );
        stream(cx, sid, &format!("model {model}, effort {effort}")).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    Ok(None)
}

/// A slow question: one message, a tool call, and seconds of work before the end of the turn.
async fn slow(cx: &Cx, sid: &SessionId, n: u64) -> Result<StopReason> {
    stream(cx, sid, "I start with the parser of the project. ").await?;
    cx.send_notification(SessionNotification::new(
        sid.clone(),
        SessionUpdate::ToolCall(
            ToolCall::new(format!("slow-{n}"), "Read src/parser.rs")
                .kind(ToolKind::Read)
                .status(ToolCallStatus::InProgress),
        ),
    ))?;
    work().await;
    stream(cx, sid, "Done.").await?;
    Ok(StopReason::EndTurn)
}

/// The work of a slow turn: 8 s; with `ZENDO_MOCK_SLOW_UNTIL`, until that file is there, so that a
/// test ends the turn when it lets it.
async fn work() {
    if !files::until_file("ZENDO_MOCK_SLOW_UNTIL").await {
        tokio_time::sleep(Duration::from_secs(8)).await;
    }
}

/// `background 6101 6102`: a step for each number starts `sleep <number>` in a shell, in a process group of
/// its own and leaves it running, as Claude Code does with a command in the background (BG-1).
async fn background(cx: &Cx, sid: &SessionId, n: u64, secs: &str) -> Result<()> {
    use std::os::unix::process::CommandExt;
    for (i, s) in secs
        .split_whitespace()
        .filter(|s| s.parse::<u32>().is_ok())
        .enumerate()
    {
        let _ = std_process::Command::new("sh")
            .args(["-c", &format!("sleep {s}; :")])
            .process_group(0)
            .stdout(Stdio::null())
            .spawn();
        let call = ToolCall::new(format!("bg-{n}-{i}"), format!("sleep {s}"))
            .kind(ToolKind::Execute)
            .status(ToolCallStatus::Completed);
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::ToolCall(call),
        ))?;
    }
    stream(cx, sid, "It runs in the background. ").await
}

/// `ask me`: the mock asks the user to choose `yes` or `no`, as the Claude adapter asks a question
/// of Claude (ACT-4), and says what came back.
async fn ask_user(cx: &Cx, sid: &SessionId) -> Result<StopReason> {
    use agent_client_protocol::v1::schema::{
        CreateElicitationRequest, ElicitationAction, ElicitationFormMode, ElicitationSessionScope,
    };
    let schema = serde_json::from_value(serde_json::json!({
        "type": "object",
        "properties": {
            "question_0": {"type": "string", "oneOf": [{"const": "yes", "title": "Yes"}, {"const": "no", "title": "No"}]},
            "question_0_custom": {"type": "string", "title": "Other"}
        }
    }))
    .expect("a valid form");
    let form = ElicitationFormMode::new(ElicitationSessionScope::new(sid.clone()), schema);
    let r = cx
        .send_request(CreateElicitationRequest::new(form, "Shall I go on?"))
        .block_task()
        .await?;
    let said = match r.action {
        ElicitationAction::Accept(a) => serde_json::to_string(&a.content).unwrap_or_default(),
        other => format!("{other:?}"),
    };
    stream(cx, sid, &format!("You answered: {said}")).await?;
    Ok(StopReason::EndTurn)
}

/// A question about the shell: the mock asks to run a command, and zendo must reject it.
async fn ask_shell(cx: &Cx, sid: &SessionId, n: u64) -> Result<StopReason> {
    stream(cx, sid, "I want to check the git log first. ").await?;
    let call = ToolCallUpdate::new(
        format!("bash-{n}"),
        ToolCallUpdateFields::new()
            .title("git log --oneline -5".to_string())
            .kind(ToolKind::Execute),
    );
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let r = cx
        .send_request(RequestPermissionRequest::new(sid.clone(), call, options))
        .block_task()
        .await?;
    let allowed = matches!(&r.outcome, RequestPermissionOutcome::Selected(s) if s.option_id.0.as_ref() == "allow");
    stream(
        cx,
        sid,
        if allowed {
            "The command ran."
        } else {
            "The command was blocked, so I will answer from the note only."
        },
    )
    .await?;
    Ok(StopReason::EndTurn)
}

/// The text of the answer: what came attached, then the scripted reply or the mock text.
async fn answer(cx: &Cx, sid: &SessionId, p: &PromptRequest, question: &str) -> Result<()> {
    let attached: Vec<String> = p
        .prompt
        .iter()
        .filter_map(|b| match b {
            ContentBlock::Image(i) => Some(format!(
                "an image ({}, {} bytes of base64)",
                i.mime_type,
                i.data.len()
            )),
            ContentBlock::ResourceLink(r) => Some(format!("a file link ({})", r.uri)),
            _ => None,
        })
        .collect();
    if !attached.is_empty() {
        stream(cx, sid, &format!("I got {}. ", attached.join(", "))).await?;
    }
    // For demos: ZENDO_MOCK_REPLY is the scripted answer, in place of the mock text.
    match env::var("ZENDO_MOCK_REPLY") {
        Ok(reply) => {
            for chunk in reply.split_inclusive(' ') {
                stream(cx, sid, chunk).await?;
                tokio_time::sleep(std_time::Duration::from_millis(25)).await;
            }
        }
        Err(_) => stream(cx, sid, &format!("You asked: \"{question}\". I am the mock agent, so I cannot think, but I can show the flow. ")).await?,
    }
    Ok(())
}

/// Propose one line as an edit, and write it only when zendo allows it.
async fn propose_edit(cx: &Cx, sid: &SessionId, path: &Path, n: u64) -> Result<StopReason> {
    files::gate().await;
    let old = fs::read_to_string(path).unwrap_or_default();
    let new = propose(&old);
    if env::var("ZENDO_MOCK_REPLY").is_err() {
        stream(cx, sid, "I propose one line for the note:").await?;
    }
    let id = format!("edit-{n}");
    let diff =
        ToolCallContent::Diff(Diff::new(path.to_path_buf(), new.clone()).old_text(old.clone()));
    let fields = ToolCallUpdateFields::new()
        .title(format!(
            "Edit {}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ))
        .kind(ToolKind::Edit)
        .status(ToolCallStatus::Pending)
        .content(vec![diff]);
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let r = cx
        .send_request(RequestPermissionRequest::new(
            sid.clone(),
            ToolCallUpdate::new(id.clone(), fields),
            options,
        ))
        .block_task()
        .await?;
    let allowed = matches!(&r.outcome, RequestPermissionOutcome::Selected(s) if s.option_id.0.as_ref() == "allow");
    if allowed {
        fs::write(path, &new).map_err(agent_client_protocol::Error::into_internal_error)?;
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(
                id,
                ToolCallUpdateFields::new().status(ToolCallStatus::Completed),
            )),
        ))?;
        // With `ZENDO_MOCK_END_UNTIL`, the turn goes on after the edit until that file is there.
        files::until_file("ZENDO_MOCK_END_UNTIL").await;
        stream(cx, sid, "\n\nDone. The line is in the note now.").await?;
    } else {
        stream(cx, sid, "\n\nOK, I left the note as it is.").await?;
    }
    Ok(StopReason::EndTurn)
}
