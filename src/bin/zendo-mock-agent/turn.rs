//! One turn of the mock agent: the scripted tasks, a blocked shell command, or an answer that
//! proposes one line for the note.
use super::{ContentBlock, Cx, Diff, Duration, NEXT, Ordering, PathBuf, PermissionOption, PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest, Result, SessionNotification, SessionUpdate, StopReason, ToolCall, ToolCallContent, ToolCallStatus, ToolCallUpdate, ToolCallUpdateFields, ToolKind, fix_structure, model_of, move_notes, prompt_text, propose, setting_of, stream};

pub(super) async fn turn(cx: Cx, p: PromptRequest) -> Result<StopReason> {
    let sid = p.session_id.clone();
    let text = prompt_text(&p);
    let file = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Note file: "))
        .map(|s| PathBuf::from(s.trim()));
    let question = text.rsplit("Question:").next().unwrap_or("").trim().to_string();
    if text.starts_with('/') {
        stream(&cx, &sid, &format!("ran the command: {text}")).await?;
        return Ok(StopReason::EndTurn);
    }
    if text.starts_with("Name this image") {
        let image = p.prompt.iter().any(|b| matches!(b, ContentBlock::Image(_)));
        stream(&cx, &sid, if image { "Red Button" } else { "no image" }).await?;
        return Ok(StopReason::EndTurn);
    }
    if question == "which settings" {
        let (model, effort) = (model_of(&sid.0).unwrap_or_else(|| "default".into()), setting_of(&sid.0, "reasoning_effort").unwrap_or_else(|| "medium".into()));
        stream(&cx, &sid, &format!("model {model}, effort {effort}")).await?;
        return Ok(StopReason::EndTurn);
    }
    if let Some(stop) = scripted(&cx, &sid, &text).await? {
        return Ok(stop);
    }
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    if let Some(path) = &file {
        let id = format!("read-{n}");
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::ToolCall(ToolCall::new(id, format!("Read {}", path.display())).kind(ToolKind::Read).status(ToolCallStatus::Completed)),
        ))?;
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    if question.to_lowercase().contains("shell") {
        return ask_shell(&cx, &sid, n).await;
    }
    if question == "ask me" {
        return ask_user(&cx, &sid).await;
    }
    if let Some(secs) = question.strip_prefix("background ") {
        background(&cx, &sid, n, secs).await?;
        return if question.contains("slow") { slow(&cx, &sid, n).await } else { Ok(StopReason::EndTurn) };
    }
    if question.contains("slow") {
        return slow(&cx, &sid, n).await;
    }
    answer(&cx, &sid, &p, &question).await?;
    let Some(path) = file else {
        stream(&cx, &sid, "No note file was in the prompt.").await?;
        return Ok(StopReason::EndTurn);
    };
    propose_edit(&cx, &sid, &path, n).await
}

/// The tasks of zendo that need no note: fix the structure, metadata, a session name, move notes,
/// a recap.
async fn scripted(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, text: &str) -> Result<Option<StopReason>> {
    if text.contains("You are fixing the project structure file") {
        return fix_structure(cx, sid, text).await.map(Some);
    }
    if text.contains("Write metadata for the markdown document") {
        let mut out = String::new();
        if text.contains("TITLE: <the title>") {
            out.push_str(&format!("TITLE: Mock title of {} lines\n", text_lines(text)));
        }
        if text.contains("FRONT MATTER:") {
            out.push_str("FRONT MATTER:\nstatus: draft\ndate: 2026-11-12\nlevel: what the mock agent can see\n");
        }
        out.push_str("END");
        stream(cx, sid, &out).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if text.starts_with("Name this conversation") {
        let light = model_of(&sid.0).as_deref() == Some("mock-light");
        stream(cx, sid, if light { "light, stub, fake" } else { "mock, stub, fake" }).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if text.contains("You are moving the notes") || text.contains("You are consolidating the notes") {
        return move_notes(cx, sid, text).await.map(Some);
    }
    if text.contains("that a reader will find confusing") {
        let line = text.lines().find(|l| l.contains("| ") && l.contains("soon")).and_then(|l| l.split('|').next()).map_or("1", str::trim).to_string();
        stream(cx, sid, &format!("SUMMARY: The mock agent read the file.\nLINE {line}: \"soon\" says no time.\nEND")).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if text.contains("Recap the changes of the worktree") {
        let n = text.lines().filter(|l| l.starts_with("diff --git ") || l.starts_with("--- new file ")).count();
        stream(cx, sid, &format!("- The worktree changes {n} file{}.", if n == 1 { "" } else { "s" })).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    if text.contains("Write a recap") {
        let title = text.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or("this note").trim().to_string();
        let commit = text.lines().skip_while(|l| !l.starts_with("--- no changes against git HEAD")).nth(1);
        let changed = match commit {
            _ if text.contains("--- changes against git HEAD") => "Changes against git HEAD: one new requirement.".to_string(),
            Some(c) => format!("Last commit: {}.", c.split_whitespace().skip(2).collect::<Vec<_>>().join(" ")),
            None => "The file is not in git yet.".to_string(),
        };
        stream(cx, sid, &format!("- Decides: {title}.\n- {changed}")).await?;
        return Ok(Some(StopReason::EndTurn));
    }
    Ok(None)
}

/// A slow question: one message, a tool call, and seconds of work before the end of the turn.
async fn slow(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, n: u64) -> Result<StopReason> {
    stream(cx, sid, "I start with the parser of the project. ").await?;
    cx.send_notification(SessionNotification::new(
        sid.clone(),
        SessionUpdate::ToolCall(ToolCall::new(format!("slow-{n}"), "Read src/parser.rs").kind(ToolKind::Read).status(ToolCallStatus::InProgress)),
    ))?;
    work().await;
    stream(cx, sid, "Done.").await?;
    Ok(StopReason::EndTurn)
}

/// The work of a slow turn: 8 s; with `ZENDO_MOCK_SLOW_UNTIL`, until that file is there, so that a
/// test ends the turn when it lets it. The wait also ends when the folder of the file is gone or
/// the process that started the agent ended, so that a failed test leaves no agent behind.
async fn work() {
    let Some(go) = std::env::var_os("ZENDO_MOCK_SLOW_UNTIL") else { return tokio::time::sleep(Duration::from_secs(8)).await };
    let (go, parent) = (std::path::PathBuf::from(go), std::os::unix::process::parent_id());
    let folder = go.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    while !go.exists() && folder.is_dir() && std::os::unix::process::parent_id() == parent {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// `background 6101 6102`: a step for each number starts `sleep <number>` in a shell, in a process group of
/// its own and leaves it running, as Claude Code does with a command in the background (BG-1).
async fn background(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, n: u64, secs: &str) -> Result<()> {
    use std::os::unix::process::CommandExt;
    for (i, s) in secs.split_whitespace().filter(|s| s.parse::<u32>().is_ok()).enumerate() {
        let _ = std::process::Command::new("sh").args(["-c", &format!("sleep {s}; :")]).process_group(0).stdout(std::process::Stdio::null()).spawn();
        let call = ToolCall::new(format!("bg-{n}-{i}"), format!("sleep {s}")).kind(ToolKind::Execute).status(ToolCallStatus::Completed);
        cx.send_notification(SessionNotification::new(sid.clone(), SessionUpdate::ToolCall(call)))?;
    }
    stream(cx, sid, "It runs in the background. ").await
}

/// `ask me`: the mock asks the user to choose `yes` or `no`, as the Claude adapter asks a question
/// of Claude (ACT-4), and says what came back.
async fn ask_user(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId) -> Result<StopReason> {
    use agent_client_protocol::v1::schema::{CreateElicitationRequest, ElicitationAction, ElicitationFormMode, ElicitationSessionScope};
    let schema = serde_json::from_value(serde_json::json!({
        "type": "object",
        "properties": {
            "question_0": {"type": "string", "oneOf": [{"const": "yes", "title": "Yes"}, {"const": "no", "title": "No"}]},
            "question_0_custom": {"type": "string", "title": "Other"}
        }
    }))
    .expect("a valid form");
    let form = ElicitationFormMode::new(ElicitationSessionScope::new(sid.clone()), schema);
    let r = cx.send_request(CreateElicitationRequest::new(form, "Shall I go on?")).block_task().await?;
    let said = match r.action {
        ElicitationAction::Accept(a) => serde_json::to_string(&a.content).unwrap_or_default(),
        other => format!("{other:?}"),
    };
    stream(cx, sid, &format!("You answered: {said}")).await?;
    Ok(StopReason::EndTurn)
}

/// A question about the shell: the mock asks to run a command, and zendo must reject it.
async fn ask_shell(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, n: u64) -> Result<StopReason> {
    stream(cx, sid, "I want to check the git log first. ").await?;
    let call = ToolCallUpdate::new(format!("bash-{n}"), ToolCallUpdateFields::new().title("git log --oneline -5".to_string()).kind(ToolKind::Execute));
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let r = cx.send_request(RequestPermissionRequest::new(sid.clone(), call, options)).block_task().await?;
    let allowed = matches!(&r.outcome, RequestPermissionOutcome::Selected(s) if s.option_id.0.as_ref() == "allow");
    stream(cx, sid, if allowed { "The command ran." } else { "The command was blocked, so I will answer from the note only." }).await?;
    Ok(StopReason::EndTurn)
}

/// The text of the answer: what came attached, then the scripted reply or the mock text.
async fn answer(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, p: &PromptRequest, question: &str) -> Result<()> {
    let attached: Vec<String> = p
        .prompt
        .iter()
        .filter_map(|b| match b {
            ContentBlock::Image(i) => Some(format!("an image ({}, {} bytes of base64)", i.mime_type, i.data.len())),
            ContentBlock::ResourceLink(r) => Some(format!("a file link ({})", r.uri)),
            _ => None,
        })
        .collect();
    if !attached.is_empty() {
        stream(cx, sid, &format!("I got {}. ", attached.join(", "))).await?;
    }
    // For demos: ZENDO_MOCK_REPLY is the scripted answer, in place of the mock text.
    match std::env::var("ZENDO_MOCK_REPLY") {
        Ok(reply) => {
            for chunk in reply.split_inclusive(' ') {
                stream(cx, sid, chunk).await?;
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        }
        Err(_) => stream(cx, sid, &format!("You asked: \"{question}\". I am the mock agent, so I cannot think, but I can show the flow. ")).await?,
    }
    Ok(())
}

/// Propose one line as an edit, and write it only when zendo allows it.
async fn propose_edit(cx: &Cx, sid: &agent_client_protocol::v1::schema::SessionId, path: &std::path::Path, n: u64) -> Result<StopReason> {
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let new = propose(&old);
    if std::env::var("ZENDO_MOCK_REPLY").is_err() {
        stream(cx, sid, "I propose one line for the note:").await?;
    }
    let id = format!("edit-{n}");
    let diff = ToolCallContent::Diff(Diff::new(path.to_path_buf(), new.clone()).old_text(old.clone()));
    let fields = ToolCallUpdateFields::new()
        .title(format!("Edit {}", path.file_name().unwrap_or_default().to_string_lossy()))
        .kind(ToolKind::Edit)
        .status(ToolCallStatus::Pending)
        .content(vec![diff]);
    let options = vec![
        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
        PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
    ];
    let r = cx
        .send_request(RequestPermissionRequest::new(sid.clone(), ToolCallUpdate::new(id.clone(), fields), options))
        .block_task()
        .await?;
    let allowed = matches!(&r.outcome, RequestPermissionOutcome::Selected(s) if s.option_id.0.as_ref() == "allow");
    if allowed {
        std::fs::write(path, &new).map_err(agent_client_protocol::Error::into_internal_error)?;
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(id, ToolCallUpdateFields::new().status(ToolCallStatus::Completed))),
        ))?;
        stream(cx, sid, "\n\nDone. The line is in the note now.").await?;
    } else {
        stream(cx, sid, "\n\nOK, I left the note as it is.").await?;
    }
    Ok(StopReason::EndTurn)
}

/// The lines of the document in a question for metadata that have text and are no title.
fn text_lines(text: &str) -> usize {
    let doc = text.split_once("\nDocument ").map_or("", |(_, d)| d);
    doc.lines().skip(1).filter(|l| !l.trim().is_empty() && !l.starts_with("# ")).count()
}
