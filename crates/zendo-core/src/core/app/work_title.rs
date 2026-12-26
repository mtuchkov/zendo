//! The title of a new note in the float, joined with the app: the parent of the titles component
//! (`titles`) asks the agent or its API, and writes the title into the float or
//! the file (COMP-7, docs/zendo/float-title.md).
use super::{App, Local};
use crate::core::app::{Commands, chat, events, files, files_apply, info, version, work};
use crate::core::shared::TitleJob;
use crate::core::shared::agent::TitlesOut;
use crate::core::shared::note_title::with_title;
use crate::core::{agent, docs};
use crate::text::note_names;
use chrono::DateTime;
use std::path::{Path, PathBuf};

/// What the titles tell the root: ask for a title, or write it (COMP-3). The question of a float
/// that is gone needs nothing more.
pub(in crate::core) fn titles_said(app: &mut App, cmds: &mut Commands, out: TitlesOut) {
    match out {
        TitlesOut::Waits => chat::ensure_agent_without_api(app, cmds),
        TitlesOut::AskFloat(job) => ask_for_float(app, cmds, job),
        TitlesOut::Ask { job, path } => ask_for_file(app, cmds, job, &path),
        TitlesOut::Gone => {}
        TitlesOut::IntoFloat { title, text } => title_into_float(app, cmds, &title, &text),
        TitlesOut::IntoFile {
            path,
            title,
            old,
            rename,
        } => title_into_file(app, cmds, &path, &title, old.as_deref(), rename),
        TitlesOut::Flash(text) => info::flash(app, text),
    }
}

/// The float waits for a title, or a closed float does: the agent has to run. `float` is the
/// open float as the docs group gives it: when it opened and its text.
pub(super) fn wants_title(app: &App, float: Option<&(DateTime<Local>, String)>) -> bool {
    app.agent.titles_wait()
        || float.is_some_and(|(opened, text)| app.agent.title_live(*opened, text))
}

/// The open float, when it opened and its text, as the docs group gives it (D-R1-1).
pub(super) fn float(app: &mut App, cmds: &mut Commands) -> Option<(DateTime<Local>, String)> {
    match work::ask_docs(app, cmds, docs::Ask::Float) {
        Some(docs::Asked::Float(float)) => float,
        _ => None,
    }
}

/// The float closes with its note in `path`: the titles decide whether a title is asked
/// (FLOAT-19, FLOAT-21). A question that runs for this float puts its title into the file.
pub(in crate::core) fn title_on_close(app: &mut App, cmds: &mut Commands, path: PathBuf) {
    // The docs group gives the float, and the agent group decides whether the question is quiet
    // (D-R1-1).
    let Some((opened, text)) = float(app, cmds) else {
        return;
    };
    let offline = app.cfg.offline;
    let closed = agent::Wish::TitleClosed {
        opened,
        path,
        text,
        offline,
    };
    events::agent_msg(app, cmds, agent::Msg::Wish(closed));
}

/// The answer of the light model for the title of the float that opened at `opened`, whose title
/// of the agent was `old`; empty after an error (FLOAT-19).
pub(in crate::core) fn title_answered(
    app: &mut App,
    cmds: &mut Commands,
    opened: DateTime<Local>,
    old: Option<String>,
    answer: &str,
) {
    titled(app, cmds, TitleJob { opened, old }, answer, None);
}

/// The answer for a title: the title goes into the float, or into the file of the closed float.
pub(super) fn titled(
    app: &mut App,
    cmds: &mut Commands,
    job: TitleJob,
    answer: &str,
    failed: Option<String>,
) {
    let float = float(app, cmds).filter(|(opened, _)| *opened == job.opened);
    let float = float.map(|(_, text)| text);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::title_answer(job, answer, failed, float),
    );
}

/// The question for the title of the note of the open float, whose name and text the docs group
/// gives (FLOAT-18).
fn ask_for_float(app: &mut App, cmds: &mut Commands, job: TitleJob) {
    ask_title(app, cmds, docs::Ask::TitleFloat(job));
}

/// The question for the title of the note of a closed float in `path`, with its text as the docs
/// group has it; none when it is gone.
fn ask_for_file(app: &mut App, cmds: &mut Commands, job: TitleJob, path: &Path) {
    let path = path.to_path_buf();
    ask_title(app, cmds, docs::Ask::TitleFile { job, path });
}

/// The question for a title, with the note that the docs group gives the ask.
fn ask_title(app: &mut App, cmds: &mut Commands, ask: docs::Ask) {
    if let Some(docs::Asked::Title { job, rel, text }) = work::ask_docs(app, cmds, ask) {
        send_title(app, cmds, job, &rel, &text);
    }
}

/// The question for a title: the link asks the light model while one answers, else the agent group
/// asks in a throwaway session of the name model (FLOAT-18, NAMES-15, NAMES-16).
fn send_title(app: &mut App, cmds: &mut Commands, job: TitleJob, rel: &str, text: &str) {
    let today = app.now.local.format("%Y-%m-%d").to_string();
    events::agent_msg(
        app,
        cmds,
        agent::Msg::title_question(job, &today, rel, text),
    );
}

/// The title as the first line of the note in the float; the cursor stays on its char
/// (FLOAT-18, FLOAT-20).
fn title_into_float(app: &mut App, cmds: &mut Commands, title: &str, new: &str) {
    // The loglet stays: the title goes into the file with the next save (UNDO-16).
    files_apply::docs_msg(app, cmds, docs::Msg::editor_retitle(new.to_string()));
    files::save(app, cmds);
    if let Some(target) = app
        .docs
        .edit_path()
        .cloned()
        .and_then(|p| name_by_title(app, cmds, &p, title))
    {
        files_apply::docs_msg(app, cmds, docs::Msg::editor_saved(target));
    }
}

/// The title into the file of a closed float (FLOAT-19, FLOAT-20). A note that went to spec
/// keeps the name of its file, and nothing but the note changes: an editor that holds the note
/// takes the title as a change from outside (SPEC-7).
fn title_into_file(
    app: &mut App,
    cmds: &mut Commands,
    path: &Path,
    title: &str,
    old: Option<&str>,
    rename: bool,
) {
    let Some(now) = app.docs.body_of(path).map(str::to_string) else {
        return;
    };
    let Some(new) = with_title(&now, title, old) else {
        return;
    };
    // The model has the text at once; a write that fails says so by itself (WRITE-3).
    files::change_doc(app, cmds, path.to_path_buf(), new);
    let target = if rename {
        name_by_title(app, cmds, path, title)
    } else {
        None
    };
    if let Some(t) = &target {
        events::agent_msg(
            app,
            cmds,
            agent::Msg::title_moved(path.to_path_buf(), t.clone()),
        );
    }
    info::flash(
        app,
        format!(
            "added a title to {}",
            info::rel(app, target.as_deref().unwrap_or(path))
        ),
    );
}

/// Rename a note to its date and a short form of its title (FLOAT-20, NOTE-7). The new path,
/// when the name changed.
fn name_by_title(app: &mut App, cmds: &mut Commands, path: &Path, title: &str) -> Option<PathBuf> {
    let dir = path.parent()?.to_path_buf();
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let date = stem
        .get(..10)
        .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .unwrap_or_else(|| app.now.today());
    let slug = Some(note_names::slug(title))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "note".to_string());
    if dir.join(format!("{}-{slug}.md", date.format("%Y-%m-%d"))) == path {
        return None;
    }
    let target = app
        .docs
        .free_path(&dir, title, date, |path| version::name_known(app, path));
    files_apply::move_file(app, cmds, path, &target);
    Some(target)
}
