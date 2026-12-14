//! Recaps: when they run, and what they keep.
use super::{
    App, Cmd, Instant, Local, RECAP_PREFIX, Recap, RecapInput, RecapJob, delta, meta, names, state,
    title,
};
use crate::core::recaps::{Msg as RecapsMsg, Out as RecapsOut};

const RECAP_PROMPT: &str = "Write a recap of this file, for me to read tomorrow morning.\n\
    Rules: at most 4 short markdown bullets, no preamble, no heading. Do not use tools and do not edit files.\n\
    1) What the file is about as a whole: what it decides, proposes or does.\n\
    2) What the changes below do and why they matter: the changes against git HEAD, or else the last commit of the file. Say which one.\n\
    No open questions.\n\n";
pub const GIT_CHANGES: &str = "--- changes against git HEAD, not committed ---";
pub const LAST_COMMIT: &str = "--- no changes against git HEAD; the last commit of the file ---";
/// The last commit goes to the agent up to this many chars.
/// Recap the note on screen now.
pub fn recap_now(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let Some(path) = app.docs.library_view().current.cloned() else {
        return;
    };
    let rel = crate::core::app::info::rel(app, &path);
    let in_work = app.agent.jobs().job().is_some_and(|j| j.rel == rel);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(RecapsMsg::Ask {
            rel,
            in_work,
            offline: app.cfg.offline,
        })),
    );
}

/// What the recaps tell the root: start the agent, find the files, read the input, ask the agent,
/// keep the recap (COMP-3).
pub(crate) fn recaps_said(app: &mut App, cmds: &mut crate::core::app::Commands, out: RecapsOut) {
    match out {
        RecapsOut::Asked => {
            crate::core::app::chat::ensure_agent(app, cmds);
            app.state.show_recap = true;
            crate::core::app::info::flash(app, "writing a recap");
        }
        RecapsOut::Auto => {
            let candidates = auto_candidates(app);
            crate::core::app::events::agent_msg(
                app,
                cmds,
                crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(RecapsMsg::Auto(
                    candidates,
                ))),
            );
        }
        // The runtime reads the file and git; the recap starts when the input comes.
        RecapsOut::Read { candidates, auto } => cmds.push(crate::core::app::Cmd::RecapInput {
            root: app.cfg.root.clone(),
            candidates,
            auto,
        }),
        RecapsOut::Start { input, auto } => start_recap(app, cmds, input, auto),
        RecapsOut::Keep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        } => keep_recap(
            app,
            cmds,
            rel,
            Recap {
                text,
                of_hash,
                of_text,
                at: app.now.local,
                auto,
            },
        ),
        RecapsOut::Flash(text) => {
            crate::core::app::info::flash(app, crate::core::app::info::names(app).fill(&text))
        }
    }
}

fn agent_idle(app: &App) -> bool {
    agent_free(app) && app.agent.threads().values().all(|t| t.busy.is_none())
}

/// The files for an automatic recap, the last one worked on first: worked on in the last
/// week, each with the hash of the text that its recap is of. Any markdown file counts, also
/// files opened from the tree (WORK-10).
fn auto_candidates(app: &App) -> Vec<(String, Option<String>)> {
    let week = chrono::Duration::days(7);
    let here = app
        .docs
        .work()
        .visit_path()
        .filter(|_| crate::core::app::work::visit_counts(app))
        .map(|path| crate::core::app::info::rel(app, path));
    let known = app.state.files.keys().cloned();
    let rels = known.chain(here.clone().filter(|h| !app.state.files.contains_key(h)));
    let mut candidates: Vec<(chrono::DateTime<Local>, String, Option<String>)> = rels
        .filter_map(|rel| {
            let file = app.state.files.get(&rel);
            let worked = file
                .and_then(|f| f.worked_at)
                .filter(|t| app.now.local - *t < week);
            let when = if here.as_deref() == Some(rel.as_str()) {
                Some(app.now.local)
            } else {
                worked
            }?;
            let of = file
                .and_then(|f| f.recap.as_ref())
                .map(|r| r.of_hash.clone());
            Some((when, rel, of))
        })
        .collect();
    candidates.sort_by(|a, b| (&b.0, &b.1).cmp(&(&a.0, &a.1)));
    candidates
        .into_iter()
        .map(|(_, rel, of)| (rel, of))
        .collect()
}

/// The time at which an automatic recap can start, while the agent is idle and a file was
/// worked on in the last week.
pub(crate) fn recap_at(app: &App) -> Option<Instant> {
    let week = chrono::Duration::days(7);
    let worked = app
        .state
        .files
        .values()
        .any(|f| f.worked_at.is_some_and(|t| app.now.local - t < week));
    let ready = !app.cfg.offline
        && agent_idle(app)
        && (worked || crate::core::app::work::visit_counts(app));
    ready
        .then(|| app.agent.jobs().recaps().auto_at(app.now.instant))
        .flatten()
}

/// Called on every tick: start a requested recap, or an automatic one when all is idle. A
/// question for a name does not wait for the turns of the chat (NAMES-1).
pub(crate) fn recap_tick(app: &mut App, cmds: &mut crate::core::app::Commands) {
    // A title does not wait for the user: the agent starts for it, where no API answers
    // (FLOAT-18, FLOAT-19, NAMES-16).
    let no_api = app.agent.link().api().is_none() && !app.agent.link().api_pending();
    if title::wants_title(app) && no_api && app.agent.link().down().is_none() {
        crate::core::app::chat::ensure_agent(app, cmds);
    }
    if !agent_free(app) {
        return;
    }
    let idle = agent_idle(app);
    if idle
        && (crate::core::app::agent_step(
            app,
            cmds,
            crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(
                crate::core::reviews::Msg::Next,
            )),
        ) || crate::core::app::agent_step(
            app,
            cmds,
            crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Meta(
                crate::core::meta::Msg::Next,
            )),
        ))
    {
        return;
    }
    if title::title_tick(app, cmds) || names::name_tick(app, cmds) || !idle {
        return;
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(RecapsMsg::Next(
            app.now.instant,
        ))),
    );
}

/// The input of a recap came: the recap starts, when the agent still has time for it.
pub(crate) fn recap_input(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    auto: bool,
    input: Option<RecapInput>,
) {
    // The input that comes ends the read: the agent is free when it runs and has no job.
    let free =
        app.agent.link().running() && app.agent.link().ready() && app.agent.jobs().job().is_none();
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(RecapsMsg::Read {
            auto,
            input,
            free,
            now: app.now.instant,
        })),
    );
}

/// Ask the agent for the recap of `input`.
fn start_recap(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    input: RecapInput,
    auto: bool,
) {
    let prompt = recap_prompt(&app.cfg.root.join(&input.rel), &input);
    let key = format!("{RECAP_PREFIX}{}", input.rel);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
            rel: input.rel,
            hash: state::hash(&input.text),
            text: input.text,
            auto,
            ..RecapJob::default()
        }))),
    );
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
}

/// Keep the recap of `rel`, and say that it is ready.
fn keep_recap(app: &mut App, cmds: &mut crate::core::app::Commands, rel: String, recap: Recap) {
    app.state.file(&rel).recap = Some(recap);
    crate::core::app::cmd::save_state(app, cmds);
    let title = app
        .docs
        .titles()
        .into_iter()
        .find(|(path, _)| crate::core::app::info::rel(app, path) == rel)
        .map_or(rel, |(_, title)| title);
    crate::core::app::info::flash(app, format!("recap ready: {title}"));
}

/// The turn of a job ended in the throwaway session `key`: the jobs give it back.
pub(crate) fn recap_done(app: &mut App, cmds: &mut crate::core::app::Commands, key: String) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Ended(key)),
    );
}

/// The job of a throwaway session ended: its answer goes to the part that asked.
pub(crate) fn job_ended(app: &mut App, cmds: &mut crate::core::app::Commands, job: RecapJob) {
    if job.meta.is_some() {
        return meta::meta_done(app, cmds, job);
    }
    if let Some(tj) = job.title {
        return title::titled(app, cmds, tj, &job.buf, job.failed);
    }
    if let Some((n, id)) = job.name {
        return names::named(app, cmds, n, id, &job.buf);
    }
    if job.review {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(
                crate::core::reviews::Msg::Done {
                    rel: job.rel,
                    buf: job.buf,
                    failed: job.failed,
                    at: app.now.local,
                },
            )),
        );
        return;
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(RecapsMsg::Done {
            rel: job.rel,
            answer: job.buf,
            failed: job.failed,
            of_hash: job.hash,
            of_text: job.text,
            auto: job.auto,
        })),
    );
}

/// The recap prompt: the file, and its changes against git HEAD, or else its last commit (WORK-12).
fn recap_prompt(path: &std::path::Path, input: &RecapInput) -> String {
    let mut prompt = String::from(RECAP_PROMPT);
    prompt.push_str(&format!(
        "File: {}\n--- file ---\n{}\n",
        path.display(),
        input.text
    ));
    let d = input
        .head
        .as_deref()
        .map(|h| delta::unified(h, &input.text, &input.rel))
        .unwrap_or_default();
    match (&input.head, &input.commit) {
        (Some(_), _) if !d.trim().is_empty() => prompt.push_str(&format!("{GIT_CHANGES}\n{d}\n")),
        (Some(_), Some(c)) => prompt.push_str(&format!("{LAST_COMMIT}\n{c}\n")),
        _ => prompt.push_str("--- the file is not in git yet ---\n"),
    }
    prompt
}

/// The agent runs and has no job in the background.
fn agent_free(app: &App) -> bool {
    app.agent.link().running() && app.agent.link().ready() && app.agent.jobs().free()
}
