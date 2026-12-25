//! The title and front matter that the agent adds when a file has none, joined with the app: the
//! parent of the metadata component (`meta`) reads the file, asks the agent and
//! writes the text (COMP-7).
use super::{App, Cmd, RECAP_PREFIX, RecapJob};
use crate::core::agent;
use crate::core::agent::JobsMsg;
use crate::core::agent::MetaMsg;
use crate::core::agent::{Meta, meta_needs as needs, meta_prompt as prompt};
use crate::core::app::{Commands, events, files, info};
use crate::text::fnv;
use std::path::Path;

/// Write `text`, which the agent gave, into the file `rel`: `what` went in. The model has the
/// text at once; a write that fails says so by itself (WRITE-3).
pub(in crate::core) fn meta_write(
    app: &mut App,
    cmds: &mut Commands,
    rel: String,
    text: String,
    what: &str,
) {
    files::change_doc(app, cmds, app.cfg.root.join(&rel), text);
    info::flash(app, format!("added {what} to {rel}"));
}

/// What a document needs from the agent: a title, front matter. Notes get no front matter. The
/// text is the one of the model: the document was open in this run.
fn meta_needs(app: &App, path: &Path) -> Option<Meta> {
    let md = path.extension().is_some_and(|e| e == "md");
    needs(
        app.docs.body_of(path).filter(|_| md)?,
        path.starts_with(app.docs.library_view().notes_dir),
    )
}

/// After write mode: ask the agent in the background for what the file lacks.
pub(in crate::core) fn ask_for_meta(app: &mut App, cmds: &mut Commands) {
    let Some(path) = app
        .docs
        .library_view()
        .current
        .cloned()
        .or_else(|| app.docs.edit_path().cloned())
    else {
        return;
    };
    if app.cfg.offline || meta_needs(app, &path).is_none() {
        return;
    }
    let rel = info::rel(app, &path);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(JobsMsg::Meta(MetaMsg::Ask(rel))),
    );
}

/// Ask the agent for what the file `rel` lacks, when it still lacks something.
pub(in crate::core) fn ask_meta(app: &mut App, cmds: &mut Commands, rel: String) {
    let path = app.cfg.root.join(&rel);
    let Some(meta) = meta_needs(app, &path) else {
        return;
    };
    let Some(text) = app.docs.body_of(&path).map(str::to_string) else {
        return;
    };
    let parts = [
        (meta.title, "TITLE: <the title>\n"),
        (meta.front, "FRONT MATTER:\n<the YAML lines>\n"),
    ];
    let parts: String = parts
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, part)| *part)
        .collect();
    let text_of_prompt = prompt(
        &parts,
        &app.now.local.format("%Y-%m-%d").to_string(),
        &rel,
        &text,
    );
    let key = format!("{RECAP_PREFIX}meta {rel}");
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(JobsMsg::Start {
            key: key.clone(),
            job: Box::new(RecapJob {
                rel,
                hash: fnv::hash(&text),
                text,
                buf: String::new(),
                auto: true,
                failed: None,
                meta: Some(meta),
                review: false,
                name: None,
                title: None,
            }),
        }),
    );
    events::to_agent(
        app,
        cmds,
        Cmd::Prompt {
            key,
            known: None,
            text: text_of_prompt,
            attach: vec![],
            reads: vec![],
        },
    );
}

/// The metadata turn of the file `rel` ended with `answer`, or the error `failed`: the answer goes
/// into the file.
pub(in crate::core) fn meta_done(
    app: &mut App,
    cmds: &mut Commands,
    rel: String,
    meta: Meta,
    answer: String,
    failed: Option<String>,
) {
    let Some(now) = app
        .docs
        .body_of(&app.cfg.root.join(&rel))
        .map(str::to_string)
    else {
        return;
    };
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(JobsMsg::Meta(MetaMsg::Done {
            rel,
            meta,
            now,
            answer,
            failed,
        })),
    );
}
