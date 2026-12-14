//! The title and front matter that the agent adds when a file has none, joined with the app: the
//! parent of the metadata component (`crate::core::meta`) reads the file, asks the agent and
//! writes the text (COMP-7).
use super::{App, Cmd, RECAP_PREFIX, RecapJob, state};
use crate::core::meta::{Meta, Msg as MetaMsg, Out as MetaOut, needs, prompt};

/// What the metadata tell the root: ask the agent, or write the text (COMP-3). True when it took
/// a file that waited.
pub(crate) fn meta_said(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    out: MetaOut,
) -> bool {
    match out {
        MetaOut::Waits => crate::core::app::chat::ensure_agent(app, cmds),
        MetaOut::Ask(rel) => {
            ask_meta(app, cmds, rel);
            return true;
        }
        MetaOut::Write { rel, text, what } => {
            // The model has the text at once; a write that fails says so by itself (WRITE-3).
            crate::core::app::files::change_doc(app, cmds, app.cfg.root.join(&rel), text);
            crate::core::app::info::flash(app, format!("added {what} to {rel}"));
        }
        MetaOut::Flash(text) => crate::core::app::info::flash(app, text),
    }
    false
}

/// What a document needs from the agent: a title, front matter. Notes get no front matter. The
/// text is the one of the model: the document was open in this run.
fn meta_needs(app: &App, path: &std::path::Path) -> Option<Meta> {
    let md = path.extension().is_some_and(|e| e == "md");
    needs(
        app.docs.body_of(path).filter(|_| md)?,
        path.starts_with(app.docs.library_view().notes_dir),
    )
}

/// After write mode: ask the agent in the background for what the file lacks.
pub(crate) fn ask_for_meta(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let Some(path) = app
        .docs
        .library_view()
        .current
        .cloned()
        .or_else(|| app.docs.writer().path().cloned())
    else {
        return;
    };
    if app.cfg.offline || meta_needs(app, &path).is_none() {
        return;
    }
    let rel = crate::core::app::info::rel(app, &path);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Meta(MetaMsg::Ask(rel))),
    );
}

/// Ask the agent for what the file `rel` lacks, when it still lacks something.
fn ask_meta(app: &mut App, cmds: &mut crate::core::app::Commands, rel: String) {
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
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
            rel,
            hash: state::hash(&text),
            text,
            buf: String::new(),
            auto: true,
            failed: None,
            meta: Some(meta),
            review: false,
            name: None,
            title: None,
        }))),
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(Cmd::Prompt {
            key,
            known: None,
            text: text_of_prompt,
            attach: vec![],
            reads: vec![],
        })),
    );
}

/// The metadata turn ended: the answer goes into the file.
pub(super) fn meta_done(app: &mut App, cmds: &mut crate::core::app::Commands, job: RecapJob) {
    let Some(meta) = job.meta else { return };
    let Some(now) = app
        .docs
        .body_of(&app.cfg.root.join(&job.rel))
        .map(str::to_string)
    else {
        return;
    };
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Meta(MetaMsg::Done {
            rel: job.rel,
            meta,
            now,
            answer: job.buf,
            failed: job.failed,
        })),
    );
}
