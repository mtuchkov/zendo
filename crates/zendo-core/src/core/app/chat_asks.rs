//! The questions of the chat: each goes to the transcript, which sends it to the agent.
use super::prompt::prompt_text;
use super::{ensure_agent, saved_for_question, take_attach, without_session};
use crate::core::agent;
use crate::core::app::{
    App, Attachment, Commands, Outgoing, PathBuf, Question, cli, events, forks, fresh, info,
    side_chat, side_info,
};
use crate::core::shared::agent::{Way, is_tab, strip_fork, strip_side};

/// Open the session of the chat before the first question: the last session shows its
/// messages, and the agent sends its slash commands.
pub(in crate::core) fn open_session(app: &mut App, cmds: &mut Commands) {
    // A side chat gets its session from a fork at its first question (ASIDE-1).
    let key = side_info::thread_key(app);
    events::agent_msg(app, cmds, agent::Msg::thread_open(key));
}

/// Ask in the one chat thread. `scope` is what the question is about: a file key, the new
/// note, or all notes.
pub fn ask(app: &mut App, cmds: &mut Commands, question: String, scope: String) {
    ask_question(
        app,
        cmds,
        Question {
            shown: question.clone(),
            text: question,
            ..Question::default()
        },
        scope,
    );
}

/// Ask about the file `doc`, where it is: not about the open document or its version in the
/// checkout of the session (SPEC-1).
pub(in crate::core) fn ask_about(
    app: &mut App,
    cmds: &mut Commands,
    question: String,
    scope: String,
    doc: PathBuf,
) {
    ask_question(
        app,
        cmds,
        Question {
            shown: question.clone(),
            text: question,
            doc: Some(doc),
            with_doc: false,
        },
        scope,
    );
}

/// A question as the transcript shows it and as it goes to the agent (CLAUDE-59, CLAUDE-62);
/// while the agent answers, it waits for the end of the turn (CLAUDE-66, SPEC-5).
pub(in crate::core) fn ask_question(
    app: &mut App,
    cmds: &mut Commands,
    q: Question,
    scope: String,
) {
    ask_question_by(app, cmds, q, scope, Way::Later);
}

/// A question that the user sent the way `way` (CLAUDE-72).
pub(in crate::core) fn ask_question_by(
    app: &mut App,
    cmds: &mut Commands,
    q: Question,
    scope: String,
    way: Way,
) {
    let (shown, question) = (q.shown.trim().to_string(), q.text.trim().to_string());
    // `/side`, `/btw` and `/fork` are commands of zendo: a tab of the second row (ASIDE-7, FORK-6).
    if strip_side(&question).or(strip_fork(&question)).is_some() {
        return forks::open_tab(
            app,
            cmds,
            Question {
                shown,
                text: question,
                ..q
            },
            scope,
        );
    }
    // `/new` is a command of zendo: a new thread, then the text (HISTORY-8, ADR 0027). The
    // queue keeps the command as the user typed it; the new thread shows the text (CLAUDE-34).
    let text_of_new = fresh::strip_new(&question).map(str::to_string);
    let is_new = text_of_new.is_some();
    if !side_chat::may_start_thread(
        app,
        cmds,
        &Question {
            shown: shown.clone(),
            text: question.clone(),
            ..q.clone()
        },
        &scope,
        is_new,
    ) {
        return;
    }
    let question = text_of_new.unwrap_or(question);
    if (question.is_empty() && !is_new) || cli::cli_blocks(app, cmds) {
        return;
    }
    if app.cfg.offline {
        return info::say_offline(app);
    }
    ask_checked(
        app,
        cmds,
        Question {
            shown,
            text: question,
            ..q
        },
        &scope,
        (is_new, way),
    );
}

/// A question that passed the commands of zendo and the checks: it goes to the transcript with
/// the files that it reads, the way `way`. `fresh`: for a new thread (`/new`).
fn ask_checked(
    app: &mut App,
    cmds: &mut Commands,
    q: Question,
    scope: &str,
    (fresh, way): (bool, Way),
) {
    // The note that this action saves is a note that the question reads, also for a slash
    // command and a question about all notes (COMMAND-7, S72-12).
    let saved = saved_for_question(app, cmds);
    ensure_agent(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::user_asked());
    let key = info::key(app);
    // A slash command goes to the agent as the user typed it.
    let command = q.text.starts_with('/');
    let (text, (file, named)) = if command || q.text.is_empty() {
        (q.text.clone(), (None, None))
    } else {
        prompt_text(app, cmds, &q.text, scope, &key, fresh, (q.doc, q.with_doc))
    };
    let mut attach = take_attach(app, cmds);
    if let Some(p) = &file {
        attach.push(Attachment::File(p.clone()));
    }
    let reads = reads_of(&attach, named, saved);
    let sent = file.as_ref().map(|p| info::rel(app, p));
    let out = Outgoing {
        question: q.shown,
        text,
        attach,
        reads,
        sent,
        command,
        n: 0,
        fresh,
    };
    events::agent_msg(app, cmds, agent::Msg::view_to_end());
    events::say_sent(app, cmds, key.clone());
    events::agent_msg(app, cmds, agent::Msg::thread_ask_by(key, out, way));
}

/// The question waits for the writes of the notes that it reads: the files that go with it,
/// and the note that its text names, also when the note does not go again (COMMAND-7, S72-9).
fn reads_of(attach: &[Attachment], named: Option<PathBuf>, saved: Option<PathBuf>) -> Vec<PathBuf> {
    let files = attach.iter().filter_map(|a| {
        if let Attachment::File(p) = a {
            Some(p.clone())
        } else {
            None
        }
    });
    let mut reads: Vec<PathBuf> = named.into_iter().chain(files).chain(saved).collect();
    reads.sort();
    reads.dedup();
    reads
}

/// Send a question to the agent now.
pub(in crate::core) fn dispatch(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing) {
    if out.fresh {
        return fresh::dispatch_fresh(app, cmds, key, out);
    }
    // The session that the repository kept before this question (CLAUDE-5, CLAUDE-40).
    let known = app.state.session(&app.cfg.threads_key(), &key);
    // The first question of a tab forks the session of its thread first (ASIDE-1, FORK-1).
    if is_tab(&key) && known.is_none() && without_session(app, &key) {
        return side_chat::fork_side(app, cmds, key, out);
    }
    let out = Outgoing {
        text: side_chat::bounded(app, cmds, &key, out.text),
        ..out
    };
    send_now(app, cmds, key, out, known);
}

/// Send `out` to the agent in the thread `key` now, as it is: a message of the board takes no
/// boundary and no notice of a fork.
pub(in crate::core) fn send_now(
    app: &mut App,
    cmds: &mut Commands,
    key: String,
    out: Outgoing,
    known: Option<String>,
) {
    events::agent_msg(app, cmds, agent::Msg::thread_send(key, out, known));
}
