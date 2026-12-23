//! Recaps: when they run, and what they keep.
use super::{
    App, Cmd, Instant, Local, RECAP_PREFIX, Recap, RecapInput, RecapJob, delta, names, title,
};
use crate::core::agent;
use crate::core::agent::jobs;
use crate::core::agent::recaps::Msg as RecapsMsg;
use crate::core::app::{Commands, chat, cmd, events, info, work};
use crate::core::shared::TitleJob;
use crate::text::fnv;
use std::path::{Path, PathBuf};

const RECAP_PROMPT: &str = "Write a recap of this file, for me to read tomorrow morning.\n\
    Rules: at most 4 short markdown bullets, no preamble, no heading. Do not use tools and do not edit files.\n\
    1) What the file is about as a whole: what it decides, proposes or does.\n\
    2) What the changes below do and why they matter: the changes against git HEAD, or else the last commit of the file. Say which one.\n\
    No open questions.\n\n";
pub const GIT_CHANGES: &str = "--- changes against git HEAD, not committed ---";
pub const LAST_COMMIT: &str = "--- no changes against git HEAD; the last commit of the file ---";
/// The last commit goes to the agent up to this many chars.
/// Recap the note on screen now.
pub fn recap_now(app: &mut App, cmds: &mut Commands) {
    let Some(path) = app.docs.library_view().current.cloned() else {
        return;
    };
    let rel = info::rel(app, &path);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Recaps(RecapsMsg::Ask {
            rel,
            offline: app.cfg.offline,
        })),
    );
}

/// The recap of the file waits: the agent has to run, and the recap shows when it comes.
pub(crate) fn recap_asked(app: &mut App, cmds: &mut Commands) {
    chat::ensure_agent(app, cmds);
    app.state.show_recap = true;
    info::flash(app, "writing a recap");
}

/// The recaps ask for the files for an automatic recap.
pub(crate) fn recap_auto(app: &mut App, cmds: &mut Commands) {
    work::ask_counted_visit(app, cmds);
}

/// The work tells the document of the visit that counts, if any: the recaps ask for the files for
/// an automatic recap (WORK-10).
pub(crate) fn recap_auto_of(app: &mut App, cmds: &mut Commands, counted: Option<PathBuf>) {
    let candidates = auto_candidates(app, counted.as_deref());
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Recaps(RecapsMsg::Auto(candidates))),
    );
}

/// The files for an automatic recap, the last one worked on first: worked on in the last
/// week, each with the hash of the text that its recap is of. Any markdown file counts, also
/// files opened from the tree (WORK-10).
fn auto_candidates(app: &App, counted: Option<&Path>) -> Vec<(String, Option<String>)> {
    let week = chrono::Duration::days(7);
    let here = counted.map(|path| info::rel(app, path));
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

/// The time at which an automatic recap can start, while the agent is idle, as the agent group
/// knows, and a file was worked on in the last week.
pub(crate) fn recap_at(app: &App) -> Option<Instant> {
    let week = chrono::Duration::days(7);
    let worked = app
        .state
        .files
        .values()
        .any(|f| f.worked_at.is_some_and(|t| app.now.local - t < week));
    let ready = !app.cfg.offline && (worked || work::visit_counts(app));
    ready.then(|| app.agent.recap_at(app.now.instant)).flatten()
}

/// After a message: a title does not wait for the user, so the agent starts for it where no light
/// model answers (FLOAT-18, FLOAT-19, NAMES-16); then the agent group asks for a due title or name,
/// starts the next job of the agent and ticks its board, with what the root knows: the open float,
/// the agent sessions with no name, and whether zendo is offline (WORK-2, WORK-9, NAMES-1).
pub(crate) fn agent_settle(app: &mut App, cmds: &mut Commands) {
    if title::wants_title(app) {
        chat::ensure_agent_for_titles(app, cmds);
    }
    let settle = agent::Settle {
        float: app
            .docs
            .float_opened()
            .map(|opened| (opened, app.docs.edit_text())),
        unnamed: names::unnamed(app),
        offline: app.cfg.offline,
    };
    events::agent_msg(app, cmds, agent::Msg::Settle(settle));
}

/// Ask the agent for the recap of `input`.
pub(crate) fn start_recap(app: &mut App, cmds: &mut Commands, input: RecapInput, auto: bool) {
    let prompt = recap_prompt(&app.cfg.root.join(&input.rel), &input);
    let key = format!("{RECAP_PREFIX}{}", input.rel);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Start {
            key: key.clone(),
            job: Box::new(RecapJob {
                rel: input.rel,
                hash: fnv::hash(&input.text),
                text: input.text,
                auto,
                ..RecapJob::default()
            }),
        }),
    );
    events::to_agent(
        app,
        cmds,
        Cmd::Prompt {
            key,
            known: None,
            text: prompt,
            attach: vec![],
            reads: vec![],
        },
    );
}

/// Keep `text` as the recap of `rel`, of the text `of_text` with the hash `of_hash`, and say that
/// it is ready.
pub(crate) fn keep_recap(
    app: &mut App,
    cmds: &mut Commands,
    rel: String,
    text: String,
    of_hash: String,
    of_text: String,
    auto: bool,
) {
    let at = app.now.local;
    app.state.file(&rel).recap = Some(Recap {
        text,
        of_hash,
        of_text,
        at,
        auto,
    });
    cmd::save_state(app, cmds);
    let title = app
        .docs
        .titles()
        .into_iter()
        .find(|(path, _)| info::rel(app, path) == rel)
        .map_or(rel, |(_, title)| title);
    info::flash(app, format!("recap ready: {title}"));
}

/// The title of the float that a job asked for came, `answer`, or the error `failed` of its turn
/// (FLOAT-19).
pub(crate) fn title_job_answered(
    app: &mut App,
    cmds: &mut Commands,
    job: TitleJob,
    answer: &str,
    failed: Option<String>,
) {
    title::titled(app, cmds, job, answer, failed);
}

/// The recap prompt: the file, and its changes against git HEAD, or else its last commit (WORK-12).
fn recap_prompt(path: &Path, input: &RecapInput) -> String {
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
