//! The title and front matter that the agent adds when a file has none, joined with the app: the
//! root gives the jobs of the agent the text of the file, and writes the text that they give back
//! (COMP-3, COMP-7). The jobs decide what the file lacks, ask and read the answer.
use super::App;
use crate::core::agent::{self, Agent};
use crate::core::app::{Commands, events, files, info, work};
use crate::core::docs;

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

/// After write mode: the jobs ask the agent in the background for what the file lacks.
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
    if app.cfg.offline {
        return;
    }
    let rel = info::rel(app, &path);
    let md = path.extension().is_some_and(|e| e == "md");
    let note = path.starts_with(app.docs.library_view().notes_dir);
    let lacks =
        (app.docs.body_of(&path).filter(|_| md)).is_some_and(|t| Agent::lacks_meta(t, note));
    events::agent_msg(app, cmds, agent::Msg::meta_ask(rel, lacks));
}

/// The agent can take the question of the file `rel`: the jobs get its text, and whether it is a
/// note, as the docs group gives them.
pub(in crate::core) fn ask_meta(app: &mut App, cmds: &mut Commands, rel: String) {
    let ask = docs::Ask::MetaStart(rel);
    if let Some(docs::Asked::MetaStart { rel, text, note }) = work::ask_docs(app, cmds, ask) {
        events::agent_msg(app, cmds, agent::Msg::meta_start(rel, text, note));
    }
}

/// The answer for the file `rel` came: the jobs get the text of the file now.
pub(in crate::core) fn meta_done(app: &mut App, cmds: &mut Commands, rel: String) {
    let ask = docs::Ask::MetaDone(rel);
    if let Some(docs::Asked::MetaDone { rel, text }) = work::ask_docs(app, cmds, ask) {
        events::agent_msg(app, cmds, agent::Msg::meta_done(rel, text));
    }
}
