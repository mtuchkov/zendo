//! The title of a new note in the float, joined with the app: the parent of the titles component
//! (`crate::core::titles`) asks the agent or its API, and writes the title into the float or the
//! file (COMP-7, docs/zendo/float-title.md).
use super::*;
use crate::agent::api::Question;
use crate::core::titles::{Msg as TitlesMsg, Out as TitlesOut, TitleJob, body_of, ripe, title_of, with_title};
use crate::docs::notes;
use chrono::DateTime;
use std::path::{Path, PathBuf};

/// The name of the throwaway session that writes titles.
const TITLE_KEY: &str = "title";

impl App {
    /// A message of the titles: the parent asks for a title, or writes it (COMP-3). True when it
    /// asked, or the question that it took had no float any more.
    pub(crate) fn titles_msg(&mut self, msg: TitlesMsg) -> bool {
        let mut asked = false;
        for out in self.titles.update(msg) {
            match out {
                TitlesOut::Waits if self.link.api().is_none() => self.ensure_agent(),
                TitlesOut::Waits => {}
                TitlesOut::Ask { job, path } => asked |= ask_for_file(self, job, &path),
                TitlesOut::Gone => asked = true,
                TitlesOut::IntoFloat { title, old } => title_into_float(self, &title, old.as_deref()),
                TitlesOut::IntoFile { path, title, old, rename } => title_into_file(self, &path, &title, old.as_deref(), rename),
                TitlesOut::Flash(text) => self.flash(text),
            }
        }
        asked
    }
}

/// The float waits for a title, or a closed float does: the agent has to run.
pub(super) fn wants_title(app: &App) -> bool {
    app.titles.waits() || live_title(app).is_some()
}

/// Ask the name model for the title of the float, or of a closed float. True when it asked.
pub(super) fn title_tick(app: &mut App) -> bool {
    let Some(opened) = live_title(app) else { return app.titles_msg(TitlesMsg::Next) };
    if let Some(fl) = app.writer.float_mut() {
        fl.title.asked = true;
    }
    let rel = app.writer.path().map_or_else(|| "new note".to_string(), |p| app.rel(p));
    let text = app.writer.editor().text();
    send_title(app, TitleJob { opened, old: None }, rel, text)
}

/// The float closes with its note in `path`: the titles decide whether a title is asked
/// (FLOAT-19, FLOAT-21). A question that runs for this float puts its title into the file.
pub(crate) fn title_on_close(app: &mut App, path: PathBuf) {
    let Some(fl) = app.writer.float() else { return };
    let (opened, agent) = (fl.opened, fl.title.agent.clone());
    let quiet = app.cfg.offline || title_runs(app, opened);
    app.titles_msg(TitlesMsg::Closed { opened, path, text: app.writer.editor().text(), agent, quiet });
}

/// The answer for a title: the title goes into the float, or into the file of the closed float.
pub(crate) fn titled(app: &mut App, job: TitleJob, answer: &str, failed: Option<String>) {
    let in_float = app.writer.float().is_some_and(|f| f.opened == job.opened);
    app.titles_msg(TitlesMsg::Answer { job, title: parse_meta(answer).0, failed, in_float });
}

/// The float with a body of three lines and no title, not asked yet (FLOAT-18, FLOAT-23).
fn live_title(app: &App) -> Option<DateTime<Local>> {
    let fl = app.writer.float().filter(|f| !f.title.asked)?;
    let text = app.writer.editor().text();
    (title_of(&text).is_none() && ripe(&text)).then_some(fl.opened)
}

/// The question for the title of the note of a closed float in `path`.
fn ask_for_file(app: &mut App, job: TitleJob, path: &Path) -> bool {
    let Some(text) = app.files.body_of(path).map(str::to_string) else { return true };
    let rel = app.rel(path);
    send_title(app, job, rel, text)
}

/// The question for a title: through the API of the agent, else in a throwaway session of the
/// name model (FLOAT-18, NAMES-15, NAMES-16).
fn send_title(app: &mut App, job: TitleJob, rel: String, text: String) -> bool {
    let prompt = META_PROMPT
        .replace("{{PARTS}}", "TITLE: <the title>\n")
        .replace("{{TODAY}}", &app.now.local.format("%Y-%m-%d").to_string())
        .replace("{{FILE}}", &rel)
        .replace("{{TEXT}}", &text);
    if app.link.api().is_some() {
        app.link.ask_api(Question::Title { opened: job.opened, old: job.old }, prompt, None);
        return true;
    }
    let key = format!("{RECAP_PREFIX}{TITLE_KEY}");
    app.work.start(RecapJob { rel, hash: state::hash(&text), text, title: Some(job), ..RecapJob::default() });
    if let Some(model) = app.link.name_model() {
        app.link.send(Cmd::Model { key: key.clone(), model });
    }
    app.link.send(Cmd::Prompt { key, known: None, text: prompt, attach: vec![] });
    true
}

/// A question for the title of the float that opened at `opened` runs.
fn title_runs(app: &App, opened: DateTime<Local>) -> bool {
    let in_api = app.link.api_asks().iter().any(|q| matches!(q, Question::Title { opened: o, .. } if *o == opened));
    in_api || app.work.job().and_then(|j| j.title.as_ref()).is_some_and(|j| j.opened == opened)
}

/// The title as the first line of the note in the float; the cursor stays on its char
/// (FLOAT-18, FLOAT-20).
fn title_into_float(app: &mut App, title: &str, old: Option<&str>) {
    let text = app.writer.editor().text();
    let Some(new) = with_title(&text, title, old) else { return };
    let shift = new.split('\n').count().saturating_sub(text.split('\n').count());
    let e = app.writer.editor_mut();
    let (row, col, anchor) = (e.row + shift, e.col, e.anchor.map(|(r, c)| (r + shift, c)));
    // The loglet stays: the title goes into the file with the next save (UNDO-16).
    e.set_text(&new);
    e.row = row.min(e.lines.len() - 1);
    e.col = col.min(e.lines[e.row].chars().count());
    e.anchor = anchor;
    e.dirty = true;
    if let Some(fl) = app.writer.float_mut() {
        fl.title.agent = Some((title.trim().to_string(), body_of(&new).to_string()));
    }
    app.save();
    if let Some(target) = app.writer.path().cloned().and_then(|p| name_by_title(app, &p, title)) {
        app.writer.saved(target, app.now.local);
    }
}

/// The title into the file of a closed float (FLOAT-19, FLOAT-20). A note that went to spec
/// keeps the name of its file, and nothing but the note changes: an editor that holds the note
/// takes the title as a change from outside (SPEC-7).
fn title_into_file(app: &mut App, path: &Path, title: &str, old: Option<&str>, rename: bool) {
    let Some(now) = app.files.body_of(path).map(str::to_string) else { return };
    let Some(new) = with_title(&now, title, old) else { return };
    // The model has the text at once; a write that fails says so by itself (WRITE-3).
    app.change_doc(path.to_path_buf(), new);
    let target = if rename { name_by_title(app, path, title) } else { None };
    if let Some(t) = &target {
        app.titles_msg(TitlesMsg::Moved { old: path.to_path_buf(), new: t.clone() });
    }
    app.flash(format!("added a title to {}", app.rel(target.as_deref().unwrap_or(path))));
}

/// Rename a note to its date and a short form of its title (FLOAT-20, NOTE-7). The new path,
/// when the name changed.
fn name_by_title(app: &mut App, path: &Path, title: &str) -> Option<PathBuf> {
    let dir = path.parent()?.to_path_buf();
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let date = stem.get(..10).and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()).unwrap_or_else(|| app.now.today());
    let slug = Some(notes::slug(title)).filter(|s| !s.is_empty()).unwrap_or_else(|| "note".to_string());
    if dir.join(format!("{}-{slug}.md", date.format("%Y-%m-%d"))) == path {
        return None;
    }
    let target = app.files.free_path(&dir, title, date, |path| app.name_known(path));
    app.move_file(path, &target);
    Some(target)
}
