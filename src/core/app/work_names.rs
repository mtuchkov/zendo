//! The names of the agent sessions, joined with the app: the parent of the names component
//! (`crate::core::names`) asks the agent or its API, and keeps the names in the state of the
//! repository (COMP-7, NAMES-3).
use super::{App, Cmd, Instant, RECAP_PREFIX, RecapJob, title};
use crate::agent::api::Question;
use crate::core::app::{SESSIONS, session_key};
use crate::core::names::{Msg as NamesMsg, NAME_PROMPT, Out as NamesOut, conversation, told};

/// The name of agent session `n`, if its Claude session has one (NAMES-3).
pub fn session_name(app: &App, n: usize) -> Option<String> {
    claude_session(app, n).and_then(|id| app.state.names.get(&id).cloned())
}

/// Called on every tick: take the answers of the API, and ask it for a title or a name that is
/// due. A question through the API waits neither for the agent nor for the recaps (ADR 0010).
pub(crate) fn api_tick(app: &mut App, cmds: &mut crate::core::app::Commands) {
    if app.agent.link().api().is_some() && !title::title_tick(app, cmds) {
        name_tick(app, cmds);
    }
}

/// The light model answered one question, or failed. An error of the names shows once
/// (NAMES-19).
pub(crate) fn api_answer(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    question: Question,
    answer: Result<String, String>,
) {
    if let Question::Lost(ticket) = question {
        return crate::core::app::conflict::explained(app, cmds, ticket, answer);
    }
    let (text, error) = match answer {
        Ok(text) => (text, None),
        Err(e) => (String::new(), Some(e)),
    };
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Answered {
            question: question.clone(),
            error,
        }),
    );
    match question {
        Question::Name { n, id } => named(app, cmds, n, id, &text),
        Question::Image(path) => crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Images(
                crate::core::images::Msg::Answer { path, answer: text },
            )),
        ),
        Question::Title { opened, old } => title::titled(
            app,
            cmds,
            crate::core::titles::TitleJob { opened, old },
            &text,
            None,
        ),
        Question::Keys(_) | Question::Lost(_) => {}
    }
}

/// Claude Code started a Claude session in agent session `n`. After `/clear` it is a new
/// conversation without a name; a resume keeps the name, also under a new session ID (NAMES-4,
/// NAMES-7). The agent session continues the new session ID afterwards.
pub(crate) fn claude_session_started(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    n: usize,
    id: String,
    clear: bool,
) {
    let key = session_key(n);
    let old = claude_session(app, n);
    if old.as_deref() == Some(id.as_str()) {
        return;
    }
    let name = old
        .and_then(|o| app.state.names.remove(&o))
        .filter(|_| !clear);
    if let Some(name) = name {
        app.state.names.insert(id.clone(), name);
    }
    app.state
        .set_session(&app.cfg.threads_key(), &key, id.clone());
    crate::core::app::cmd::save_state(app, cmds);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Started {
            key,
            id,
            clear,
        }),
    );
}

/// The session ID of the Claude session of agent session `n`.
fn claude_session(app: &App, n: usize) -> Option<String> {
    app.state.session(&app.cfg.threads_key(), &session_key(n))
}

/// The names of the other agent sessions (NAMES-2).
fn taken_names(app: &App, n: usize) -> Vec<String> {
    (0..SESSIONS)
        .filter(|m| *m != n)
        .filter_map(|m| session_name(app, m))
        .collect()
}

/// What the names tell the root: ask for a name, or keep it (COMP-3). True when it asked.
pub(crate) fn names_said(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    out: NamesOut,
) -> bool {
    match out {
        NamesOut::Ask { n, id } => {
            ask_name(app, cmds, n, id);
            true
        }
        NamesOut::Named { id, name } => {
            app.state.names.insert(id, name);
            crate::core::app::cmd::save_state(app, cmds);
            false
        }
    }
}

/// The time at which a running turn is long enough for the next question for a name
/// (NAMES-10); none when no turn of a session without a name runs, or the time is over.
pub(crate) fn name_at(app: &App) -> Option<Instant> {
    let at = |n: usize| {
        app.agent.names().next_at(
            &claude_session(app, n)?,
            app.agent.threads().get(&session_key(n))?.busy?,
        )
    };
    (0..SESSIONS)
        .filter(|n| session_name(app, *n).is_none())
        .filter_map(at)
        .filter(|at| *at > app.now.instant)
        .min()
}

/// Ask for the name of the first agent session that is due: it has none, and its conversation
/// has a question and an agent message (NAMES-1, NAMES-10, NAMES-17). True when it asked.
pub(super) fn name_tick(app: &mut App, cmds: &mut crate::core::app::Commands) -> bool {
    if app.agent.link().api_pending() || app.agent.link().naming_off() {
        return false;
    }
    let check = |n: usize| {
        let (id, t) = (
            claude_session(app, n)?,
            app.agent.threads().get(&session_key(n))?,
        );
        let size = told(&t.items, t.busy.is_some())?;
        Some(NamesMsg::Check {
            n,
            id,
            size,
            busy: t.busy,
            now: app.now.instant,
        })
    };
    let checks: Vec<NamesMsg> = (0..SESSIONS)
        .filter(|n| session_name(app, *n).is_none())
        .filter_map(check)
        .collect();
    checks
        .into_iter()
        .any(|msg| crate::core::app::agent_step(app, cmds, crate::core::agent::Msg::Names(msg)))
}

/// Ask for the name of agent session `n` now: through the API of the agent, else in a throwaway
/// session (NAMES-15, NAMES-16).
fn ask_name(app: &mut App, cmds: &mut crate::core::app::Commands, n: usize, id: String) {
    let Some(t) = app.agent.threads().get(&session_key(n)) else {
        return;
    };
    let messages = conversation(&t.items);
    let prompt = NAME_PROMPT
        .replace("{{TAKEN}}", &taken_names(app, n).join(", "))
        .replace("{{MESSAGES}}", &messages);
    if app.agent.link().api().is_some() {
        return crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::Link(crate::core::app::LinkMsg::AskApi {
                question: Question::Name { n, id },
                prompt,
                image: None,
            }),
        );
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
            name: Some((n, id)),
            ..RecapJob::default()
        }))),
    );
    let key = format!("{RECAP_PREFIX}name {}", n + 1);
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
}

/// The answer for the name of agent session `n`: its first free word names the session, while
/// its Claude session is still `id` and has no name yet (NAMES-2, NAMES-10, NAMES-17).
pub(super) fn named(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    n: usize,
    id: String,
    answer: &str,
) {
    let open = claude_session(app, n).as_ref() == Some(&id) && !app.state.names.contains_key(&id);
    let msg = NamesMsg::Answer {
        id,
        open,
        taken: taken_names(app, n),
        answer: answer.to_string(),
    };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Names(msg));
}
