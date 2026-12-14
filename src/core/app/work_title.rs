//! The title of a new note in the float, joined with the app: the parent of the titles component
//! (`crate::core::titles`) asks the agent or its API, and writes the title into the float or the
//! file (COMP-7, docs/zendo/float-title.md).
use super::{App, Cmd, Local, RECAP_PREFIX, RecapJob, state};
use crate::agent::api::Question;
use crate::core::titles::{Msg as TitlesMsg, Out as TitlesOut, TitleJob, with_title};
use crate::docs::notes;
use chrono::DateTime;
use std::path::{Path, PathBuf};

/// The name of the throwaway session that writes titles.
const TITLE_KEY: &str = "title";

/// What the titles tell the root: ask for a title, or write it (COMP-3). True when it asked, or
/// the question that it took had no float any more.
pub(crate) fn titles_said(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    out: TitlesOut,
) -> bool {
    match out {
        TitlesOut::Waits if app.agent.link().api().is_none() => {
            crate::core::app::chat::ensure_agent(app, cmds)
        }
        TitlesOut::Waits => {}
        TitlesOut::AskFloat(job) => return ask_for_float(app, cmds, job),
        TitlesOut::Ask { job, path } => return ask_for_file(app, cmds, job, &path),
        TitlesOut::Gone => return true,
        TitlesOut::IntoFloat { title, text } => title_into_float(app, cmds, &title, &text),
        TitlesOut::IntoFile {
            path,
            title,
            old,
            rename,
        } => title_into_file(app, cmds, &path, &title, old.as_deref(), rename),
        TitlesOut::Flash(text) => crate::core::app::info::flash(app, text),
    }
    false
}

/// The float waits for a title, or a closed float does: the agent has to run.
pub(super) fn wants_title(app: &App) -> bool {
    app.agent.titles().waits()
        || app.docs.writer().float().is_some_and(|fl| {
            app.agent
                .titles()
                .live(fl.opened, &app.docs.writer().editor().text())
        })
}

/// Ask the name model for the title of the float, or of a closed float. True when it asked.
pub(super) fn title_tick(app: &mut App, cmds: &mut crate::core::app::Commands) -> bool {
    // PROFILE-14: with the naming off, no title is asked.
    if app.agent.link().naming_off() {
        return false;
    }
    let typed = app.docs.writer().float().map(|fl| TitlesMsg::Typed {
        opened: fl.opened,
        text: app.docs.writer().editor().text(),
    });
    typed.is_some_and(|msg| {
        crate::core::app::agent_step(app, cmds, crate::core::agent::Msg::Titles(msg))
    }) || crate::core::app::agent_step(app, cmds, crate::core::agent::Msg::Titles(TitlesMsg::Next))
}

/// The float closes with its note in `path`: the titles decide whether a title is asked
/// (FLOAT-19, FLOAT-21). A question that runs for this float puts its title into the file.
pub(crate) fn title_on_close(app: &mut App, cmds: &mut crate::core::app::Commands, path: PathBuf) {
    let Some(opened) = app.docs.writer().float().map(|fl| fl.opened) else {
        return;
    };
    let quiet = app.cfg.offline || title_runs(app, opened);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Titles(TitlesMsg::Closed {
            opened,
            path,
            text: app.docs.writer().editor().text(),
            quiet,
        }),
    );
}

/// The answer for a title: the title goes into the float, or into the file of the closed float.
pub(crate) fn titled(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    job: TitleJob,
    answer: &str,
    failed: Option<String>,
) {
    let float = app
        .docs
        .writer()
        .float()
        .filter(|f| f.opened == job.opened)
        .map(|_| app.docs.writer().editor().text());
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Titles(TitlesMsg::Answer {
            job,
            title: crate::core::meta::parse_meta(answer).0,
            failed,
            float,
        }),
    );
}

/// The question for the title of the note of the open float (FLOAT-18).
fn ask_for_float(app: &mut App, cmds: &mut crate::core::app::Commands, job: TitleJob) -> bool {
    let rel = app.docs.writer().path().map_or_else(
        || "new note".to_string(),
        |p| crate::core::app::info::rel(app, p),
    );
    let text = app.docs.writer().editor().text();
    send_title(app, cmds, job, rel, text)
}

/// The question for the title of the note of a closed float in `path`.
fn ask_for_file(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    job: TitleJob,
    path: &Path,
) -> bool {
    let Some(text) = app.docs.body_of(path).map(str::to_string) else {
        return true;
    };
    let rel = crate::core::app::info::rel(app, path);
    send_title(app, cmds, job, rel, text)
}

/// The question for a title: through the API of the agent, else in a throwaway session of the
/// name model (FLOAT-18, NAMES-15, NAMES-16).
fn send_title(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    job: TitleJob,
    rel: String,
    text: String,
) -> bool {
    let prompt = crate::core::meta::prompt(
        "TITLE: <the title>\n",
        &app.now.local.format("%Y-%m-%d").to_string(),
        &rel,
        &text,
    );
    if app.agent.link().api().is_some() {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Link(crate::core::app::LinkMsg::AskApi {
                question: Question::Title {
                    opened: job.opened,
                    old: job.old,
                },
                prompt,
                image: None,
            }),
        );
        return true;
    }
    let key = format!("{RECAP_PREFIX}{TITLE_KEY}");
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
            rel,
            hash: state::hash(&text),
            text,
            title: Some(job),
            ..RecapJob::default()
        }))),
    );
    if let Some(model) = app.agent.link().name_model() {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(Cmd::Model {
                key: key.clone(),
                model,
            })),
        );
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(Cmd::Prompt {
            key,
            known: None,
            text: prompt,
            attach: vec![],
            reads: vec![],
        })),
    );
    true
}

/// A question for the title of the float that opened at `opened` runs.
fn title_runs(app: &App, opened: DateTime<Local>) -> bool {
    let in_api = app
        .agent
        .link()
        .api_asks()
        .iter()
        .any(|q| matches!(q, Question::Title { opened: o, .. } if *o == opened));
    in_api
        || app
            .agent
            .jobs()
            .job()
            .and_then(|j| j.title.as_ref())
            .is_some_and(|j| j.opened == opened)
}

/// The title as the first line of the note in the float; the cursor stays on its char
/// (FLOAT-18, FLOAT-20).
fn title_into_float(app: &mut App, cmds: &mut crate::core::app::Commands, title: &str, new: &str) {
    // The loglet stays: the title goes into the file with the next save (UNDO-16).
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::Retitle(new.to_string())),
    );
    crate::core::app::files::save(app, cmds);
    if let Some(target) = app
        .docs
        .writer()
        .path()
        .cloned()
        .and_then(|p| name_by_title(app, cmds, &p, title))
    {
        crate::core::app::files_apply::docs_msg(
            app,
            cmds,
            crate::core::docs::Msg::Editor(crate::core::editor::Msg::Saved {
                path: target,
                at: app.now.local,
            }),
        );
    }
}

/// The title into the file of a closed float (FLOAT-19, FLOAT-20). A note that went to spec
/// keeps the name of its file, and nothing but the note changes: an editor that holds the note
/// takes the title as a change from outside (SPEC-7).
fn title_into_file(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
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
    crate::core::app::files::change_doc(app, cmds, path.to_path_buf(), new);
    let target = if rename {
        name_by_title(app, cmds, path, title)
    } else {
        None
    };
    if let Some(t) = &target {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Titles(TitlesMsg::Moved {
                old: path.to_path_buf(),
                new: t.clone(),
            }),
        );
    }
    crate::core::app::info::flash(
        app,
        format!(
            "added a title to {}",
            crate::core::app::info::rel(app, target.as_deref().unwrap_or(path))
        ),
    );
}

/// Rename a note to its date and a short form of its title (FLOAT-20, NOTE-7). The new path,
/// when the name changed.
fn name_by_title(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    path: &Path,
    title: &str,
) -> Option<PathBuf> {
    let dir = path.parent()?.to_path_buf();
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let date = stem
        .get(..10)
        .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .unwrap_or_else(|| app.now.today());
    let slug = Some(notes::slug(title))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "note".to_string());
    if dir.join(format!("{}-{slug}.md", date.format("%Y-%m-%d"))) == path {
        return None;
    }
    let target = app.docs.free_path(&dir, title, date, |path| {
        crate::core::app::version::name_known(app, path)
    });
    crate::core::app::files_apply::move_file(app, cmds, path, &target);
    Some(target)
}
