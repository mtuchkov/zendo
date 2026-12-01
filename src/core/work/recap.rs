//! Recaps: when they run, and what they keep.
use super::*;
use crate::core::recaps::{Msg as RecapsMsg, Out as RecapsOut};

const RECAP_PROMPT: &str = "Write a recap of this file, for me to read tomorrow morning.\n\
    Rules: at most 4 short markdown bullets, no preamble, no heading. Do not use tools and do not edit files.\n\
    1) What the file is about as a whole: what it decides, proposes or does.\n\
    2) What the changes below do and why they matter: the changes against git HEAD, or else the last commit of the file. Say which one.\n\
    No open questions.\n\n";
pub const GIT_CHANGES: &str = "--- changes against git HEAD, not committed ---";
pub const LAST_COMMIT: &str = "--- no changes against git HEAD; the last commit of the file ---";
/// The last commit goes to the agent up to this many chars.
impl App {
    /// Recap the note on screen now.
    pub fn recap_now(&mut self) {
        let Some(path) = self.files.current().cloned() else { return };
        let rel = self.rel(&path);
        let in_work = self.work.job().is_some_and(|j| j.rel == rel);
        self.recaps_msg(RecapsMsg::Ask { rel, in_work, offline: self.cfg.offline });
    }

    /// A message of the recaps: the parent reads the input, asks the agent and keeps the recap
    /// (COMP-3).
    pub fn recaps_msg(&mut self, msg: RecapsMsg) {
        for out in self.work.recaps_msg(msg) {
            match out {
                RecapsOut::Asked => {
                    self.ensure_agent();
                    self.state.show_recap = true;
                    self.flash("writing a recap");
                }
                RecapsOut::Auto => {
                    let candidates = auto_candidates(self);
                    self.recaps_msg(RecapsMsg::Auto(candidates));
                }
                // The runtime reads the file and git; the recap starts when the input comes.
                RecapsOut::Read { candidates, auto } => self.out.push(crate::app::Cmd::RecapInput { root: self.cfg.root.clone(), candidates, auto }),
                RecapsOut::Start { input, auto } => start_recap(self, input, auto),
                RecapsOut::Keep { rel, text, of_hash, of_text, auto } => keep_recap(self, rel, Recap { text, of_hash, of_text, at: self.now.local, auto }),
                RecapsOut::Flash(text) => self.flash(text),
            }
        }
    }
}

fn agent_idle(app: &App) -> bool {
    agent_free(app) && app.agent.threads.values().all(|t| t.busy.is_none())
}

/// The files for an automatic recap, the last one worked on first: worked on in the last
/// week, each with the hash of the text that its recap is of. Any markdown file counts, also
/// files opened from the tree (WORK-10).
fn auto_candidates(app: &App) -> Vec<(String, Option<String>)> {
    let week = chrono::Duration::days(7);
    let here = app.work.visit().filter(|_| app.visit_counts()).map(|v| app.rel(&v.path));
    let known = app.state.files.keys().cloned();
    let rels = known.chain(here.clone().filter(|h| !app.state.files.contains_key(h)));
    let mut candidates: Vec<(chrono::DateTime<Local>, String, Option<String>)> = rels
        .filter_map(|rel| {
            let file = app.state.files.get(&rel);
            let worked = file.and_then(|f| f.worked_at).filter(|t| app.now.local - *t < week);
            let when = if here.as_deref() == Some(rel.as_str()) { Some(app.now.local) } else { worked }?;
            let of = file.and_then(|f| f.recap.as_ref()).map(|r| r.of_hash.clone());
            Some((when, rel, of))
        })
        .collect();
    candidates.sort_by(|a, b| (&b.0, &b.1).cmp(&(&a.0, &a.1)));
    candidates.into_iter().map(|(_, rel, of)| (rel, of)).collect()
}

/// The time at which an automatic recap can start, while the agent is idle and a file was
/// worked on in the last week.
pub(crate) fn recap_at(app: &App) -> Option<Instant> {
    let week = chrono::Duration::days(7);
    let worked = app.state.files.values().any(|f| f.worked_at.is_some_and(|t| app.now.local - t < week));
    let ready = !app.cfg.offline && agent_idle(app) && (worked || app.visit_counts());
    ready.then(|| app.work.recaps().auto_at(app.now.instant))
}

/// Called on every tick: start a requested recap, or an automatic one when all is idle. A
/// question for a name does not wait for the turns of the chat (NAMES-1).
pub(crate) fn recap_tick(app: &mut App) {
    // A title does not wait for the user: the agent starts for it, where no API answers
    // (FLOAT-18, FLOAT-19, NAMES-16).
    let no_api = app.agent.link.api().is_none() && !app.agent.link.api_pending();
    if title::wants_title(app) && no_api && app.agent.link.down().is_none() {
        app.ensure_agent();
    }
    if !agent_free(app) {
        return;
    }
    let idle = agent_idle(app);
    if idle && (app.review_msg(crate::core::reviews::Msg::Next) || app.meta_msg(crate::core::meta::Msg::Next)) {
        return;
    }
    if title::title_tick(app) || names::name_tick(app) || !idle {
        return;
    }
    app.recaps_msg(RecapsMsg::Next(app.now.instant));
}

/// The input of a recap came: the recap starts, when the agent still has time for it.
pub(crate) fn recap_input(app: &mut App, auto: bool, input: Option<RecapInput>) {
    // The input that comes ends the read: the agent is free when it runs and has no job.
    let free = app.agent.link.running() && app.agent.link.ready() && app.work.job().is_none();
    app.recaps_msg(RecapsMsg::Read { auto, input, free, now: app.now.instant });
}

/// Ask the agent for the recap of `input`.
fn start_recap(app: &mut App, input: RecapInput, auto: bool) {
    let prompt = recap_prompt(&app.cfg.root.join(&input.rel), &input);
    let key = format!("{RECAP_PREFIX}{}", input.rel);
    app.work.start(RecapJob { rel: input.rel, hash: state::hash(&input.text), text: input.text, auto, ..RecapJob::default() });
    app.agent_msg(crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(Cmd::Prompt { key, known: None, text: prompt, attach: vec![] })));
}

/// Keep the recap of `rel`, and say that it is ready.
fn keep_recap(app: &mut App, rel: String, recap: Recap) {
    app.state.file(&rel).recap = Some(recap);
    app.save_state();
    let title = app.files.notes().iter().find(|n| app.rel(&n.path) == rel).map(|n| n.title.clone()).unwrap_or(rel);
    app.flash(format!("recap ready: {title}"));
}

/// The turn of a job ended: its answer goes to the part that asked; the throwaway session goes.
pub(crate) fn recap_done(app: &mut App, key: String) {
    let Some(job) = app.work.take_job() else { return };
    app.agent_msg(crate::core::agent::Msg::Link(crate::app::LinkMsg::Send(Cmd::Forget { key })));
    if job.meta.is_some() {
        return meta::meta_done(app, job);
    }
    if let Some(tj) = job.title {
        return title::titled(app, tj, &job.buf, job.failed);
    }
    if let Some((n, id)) = job.name {
        return names::named(app, n, id, &job.buf);
    }
    if job.review {
        app.review_msg(crate::core::reviews::Msg::Done { rel: job.rel, buf: job.buf, failed: job.failed, at: app.now.local });
        return;
    }
    app.recaps_msg(RecapsMsg::Done { rel: job.rel, answer: job.buf, failed: job.failed, of_hash: job.hash, of_text: job.text, auto: job.auto });
}

/// The recap prompt: the file, and its changes against git HEAD, or else its last commit (WORK-12).
fn recap_prompt(path: &std::path::Path, input: &RecapInput) -> String {
    let mut prompt = String::from(RECAP_PROMPT);
    prompt.push_str(&format!("File: {}\n--- file ---\n{}\n", path.display(), input.text));
    let d = input.head.as_deref().map(|h| delta::unified(h, &input.text, &input.rel)).unwrap_or_default();
    match (&input.head, &input.commit) {
        (Some(_), _) if !d.trim().is_empty() => prompt.push_str(&format!("{GIT_CHANGES}\n{d}\n")),
        (Some(_), Some(c)) => prompt.push_str(&format!("{LAST_COMMIT}\n{c}\n")),
        _ => prompt.push_str("--- the file is not in git yet ---\n"),
    }
    prompt
}

/// The agent runs and has no job in the background.
fn agent_free(app: &App) -> bool {
    app.agent.link.running() && app.agent.link.ready() && app.work.free()
}
