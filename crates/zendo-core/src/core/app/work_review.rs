//! The review on request in the app: the parent saves the file, starts the agent and sends the
//! prompt of the reviews component (COMP-3, COMP-7).
use super::App;
use crate::core::agent::jobs;
use crate::core::agent::reviews::Msg as ReviewMsg;
pub use crate::core::agent::reviews::{REVIEW_CHORD, REVIEW_LINES, Review, Reviews, parse_review};
use crate::core::app::{Commands, docs_calls, events, files_apply, info};
use crate::core::docs::editor;
use crate::core::{agent, app, docs};
use crate::keys::Pane;
use std::path::PathBuf;

/// `ctrl-r`, or the review key of the keymap: the first press waits for the second; the
/// second asks for the review.
pub fn review_key(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Reviews(ReviewMsg::Key)),
    );
}

/// Ask Claude to review the open file now.
pub(in crate::core) fn review_now(app: &mut App, cmds: &mut Commands) {
    let Some(path) = info::active_doc(app, app::Pass::Front).cloned() else {
        return;
    };
    if app.cfg.offline {
        return info::flash(
            app,
            format!(
                "offline: start zendo without --offline to use {}",
                info::names(app).agent
            ),
        );
    }
    // The editor in front saves its typed text first.
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::SaveDirty));
    let rel = info::rel(app, &path);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Reviews(ReviewMsg::Ask(rel))),
    );
    info::flash(
        app,
        format!(
            "{} reads the file for confusing lines",
            info::names(app).agent
        ),
    );
}

/// The review of a file, while it is the open file.
pub fn review_of<'a>(app: &'a App, rel: &str) -> Option<&'a Review> {
    app.agent
        .jobs()
        .reviews()
        .shown()
        .as_ref()
        .filter(|r| r.rel == rel)
}

/// The user opened another file: the review goes.
pub fn drop_old_review(app: &mut App, cmds: &mut Commands) {
    let here = app
        .docs
        .library_view()
        .current
        .map(PathBuf::as_path)
        .map(|p| info::rel(app, p));
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Reviews(ReviewMsg::Here(here))),
    );
}

/// The first press of the review key: say that a second one asks.
pub(in crate::core) fn review_hint(app: &mut App) {
    let pane = if app.docs.writing() {
        Pane::Write
    } else {
        Pane::Read
    };
    if let Some(k) = app.keys.key(pane, "review") {
        info::flash(
            app,
            format!(
                "{k} again: {} marks the confusing lines",
                info::names(app).agent
            ),
        );
    }
}

/// The review of `rel` starts: the docs group tells the text of the model, and the jobs build the
/// review and its prompt; with the text gone, the review does not wait (WORK-13).
pub(in crate::core) fn start_review(app: &mut App, cmds: &mut Commands, rel: String) {
    // The text of the model: the review is of a document that was open in this run.
    let path = app.cfg.root.join(&rel);
    let outs = docs_calls::docs_update(app, cmds, docs::Msg::Text(path));
    let text = outs.into_iter().find_map(|o| match o {
        docs::Out::Text { text, .. } => Some(text),
        _ => None,
    });
    if let Some(text) = text {
        events::agent_msg(app, cmds, agent::Msg::Jobs(jobs::Msg::Review { rel, text }));
    }
}
