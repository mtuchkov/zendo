//! Recaps: when they run, and what they keep.
use super::*;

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
        if self.work.recap_waits(&rel) {
            self.flash("the recap is on its way");
            return;
        }
        if self.cfg.offline {
            self.flash("offline: start zendo without --offline to use Claude");
            return;
        }
        self.ensure_agent();
        self.work.ask_recap(rel);
        self.state.show_recap = true;
        self.flash("writing a recap");
    }

    pub(super) fn agent_idle(&self) -> bool {
        agent_free(self) && self.threads.values().all(|t| t.busy.is_none())
    }

    /// The files for an automatic recap, the last one worked on first: worked on in the last
    /// week, each with the hash of the text that its recap is of. Any markdown file counts, also
    /// files opened from the tree (WORK-10).
    pub(super) fn auto_candidates(&self) -> Vec<(String, Option<String>)> {
        let week = chrono::Duration::days(7);
        let here = self.work.visit().filter(|_| self.visit_counts()).map(|v| self.rel(&v.path));
        let known = self.state.files.keys().cloned();
        let rels = known.chain(here.clone().filter(|h| !self.state.files.contains_key(h)));
        let mut candidates: Vec<(chrono::DateTime<Local>, String, Option<String>)> = rels
            .filter_map(|rel| {
                let file = self.state.files.get(&rel);
                let worked = file.and_then(|f| f.worked_at).filter(|t| self.now.local - *t < week);
                let when = if here.as_deref() == Some(rel.as_str()) { Some(self.now.local) } else { worked }?;
                let of = file.and_then(|f| f.recap.as_ref()).map(|r| r.of_hash.clone());
                Some((when, rel, of))
            })
            .collect();
        candidates.sort_by(|a, b| (&b.0, &b.1).cmp(&(&a.0, &a.1)));
        candidates.into_iter().map(|(_, rel, of)| (rel, of)).collect()
    }

    /// The time at which an automatic recap can start, while the agent is idle and a file was
    /// worked on in the last week.
    pub(crate) fn recap_at(&self) -> Option<Instant> {
        let week = chrono::Duration::days(7);
        let worked = self.state.files.values().any(|f| f.worked_at.is_some_and(|t| self.now.local - t < week));
        let ready = !self.cfg.offline && self.agent_idle() && (worked || self.visit_counts());
        ready.then(|| self.work.auto_at(self.now.instant))
    }

    /// Called on every tick: start a requested recap, or an automatic one when all is idle. A
    /// question for a name does not wait for the turns of the chat (NAMES-1).
    pub fn recap_tick(&mut self) {
        // A title does not wait for the user: the agent starts for it, where no API answers
        // (FLOAT-18, FLOAT-19, NAMES-16).
        let no_api = self.link.api().is_none() && !self.link.api_pending();
        if title::wants_title(self) && no_api && self.link.down().is_none() {
            self.ensure_agent();
        }
        if !agent_free(self) {
            return;
        }
        let idle = self.agent_idle();
        if idle && (self.review_msg(crate::core::reviews::Msg::Next) || self.meta_msg(crate::core::meta::Msg::Next)) {
            return;
        }
        if title::title_tick(self) || names::name_tick(self) || !idle {
            return;
        }
        // The runtime reads the file and git; the recap starts when the input comes.
        let asked = self.work.next_recap();
        let candidates = match &asked {
            Some(rel) => vec![(rel.clone(), None)],
            None if self.work.auto_allowed(self.now.instant) => self.auto_candidates(),
            None => return,
        };
        if candidates.is_empty() {
            return;
        }
        let auto = asked.is_none();
        self.work.read_input(asked);
        self.out.push(crate::app::Cmd::RecapInput { root: self.cfg.root.clone(), candidates, auto });
    }

    /// The input of a recap came: the recap starts, when the agent still has time for it.
    pub(crate) fn recap_input(&mut self, auto: bool, input: Option<RecapInput>) {
        let asked = self.work.input_read();
        let Some(input) = input else {
            if auto {
                self.work.rest(self.now.instant);
            }
            return;
        };
        if !agent_free(self) {
            // The recap that the user asked for waits; an automatic one comes again by itself.
            asked.into_iter().for_each(|rel| self.work.recap_first(rel));
            return;
        }
        if auto {
            self.work.count_auto(self.now.instant);
        }
        let prompt = recap_prompt(&self.cfg.root.join(&input.rel), &input);
        let key = format!("{RECAP_PREFIX}{}", input.rel);
        self.work.start(RecapJob { rel: input.rel, hash: state::hash(&input.text), text: input.text, auto, ..RecapJob::default() });
        self.link.send(Cmd::Prompt { key, known: None, text: prompt, attach: vec![] });
    }

    /// The recap turn ended: keep the text, drop the throwaway session.
    pub fn recap_done(&mut self, key: String) {
        let Some(job) = self.work.take_job() else { return };
        self.link.send(Cmd::Forget { key });
        if job.meta.is_some() {
            return meta::meta_done(self, job);
        }
        if let Some(tj) = job.title {
            return title::titled(self, tj, &job.buf, job.failed);
        }
        if let Some((n, id)) = job.name {
            return names::named(self, n, id, &job.buf);
        }
        if job.review {
            self.review_msg(crate::core::reviews::Msg::Done { rel: job.rel, buf: job.buf, failed: job.failed, at: self.now.local });
            return;
        }
        let text = job.buf.trim().to_string();
        if let Some(e) = job.failed.filter(|_| text.is_empty()) {
            self.flash(format!("recap failed: {}", e.lines().next().unwrap_or("")));
            return;
        }
        if text.is_empty() {
            return;
        }
        let rel = job.rel.clone();
        self.state.file(&rel).recap = Some(Recap { text, of_hash: job.hash, of_text: job.text, at: self.now.local, auto: job.auto });
        self.save_state();
        let title = self.files.notes().iter().find(|n| self.rel(&n.path) == rel).map(|n| n.title.clone()).unwrap_or(rel);
        self.flash(format!("recap ready: {title}"));
    }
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
    app.link.running() && app.link.ready() && app.work.free()
}
