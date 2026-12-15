//! The question at start about the extensions that no syntax covers: yes opens a new chat of the
//! agent with the instructions of zendo, no adds them to `[highlight] declined` (SYNTAX-2 to
//! SYNTAX-4). `esc` gives no answer: the question comes again at the next start.
use super::{App, Cmd, Commands, Instant, KeyCode, KeyEvent, Pass, PathBuf, Setting};
use crate::core::app::target::Pointed;
use crate::core::app::{Question, chat, info};
use crate::core::syntax_ask::{Msg as SyntaxMsg, Out as SyntaxOut};
use crate::setup::config::UserConfig;

/// The search for the extensions without a syntax, at the start. The question asks the agent for
/// them: the start looks only with the agent (SYNTAX-1).
pub(crate) fn at_start(app: &mut App, cmds: &mut Commands, user: &UserConfig) {
    let declined = user
        .highlight
        .as_ref()
        .and_then(|h| h.declined.clone())
        .unwrap_or_default();
    // The search names the file of a decline by the key of its setting (REPO-3).
    let key = Setting::Declined(Vec::new()).key();
    syntax_msg(
        app,
        cmds,
        SyntaxMsg::Start {
            root: app.cfg.root.clone(),
            config: app.cfg.user_config.clone(),
            declined,
            key,
        },
    );
}

/// A message of the question at the time of the step (MSG-3): its commands go to the runtime, and
/// an answer to the agent or to the config.
pub(crate) fn syntax_msg(app: &mut App, cmds: &mut Commands, msg: SyntaxMsg) {
    for out in app.syntaxes.update(msg, app.now.instant) {
        match out {
            SyntaxOut::Do(ask) => cmds.push(Cmd::Syntax {
                ask,
                layers: app.cfg.agent_env.sources(),
            }),
            SyntaxOut::AskAgent { shown, text } => ask_agent(app, cmds, shown, text),
            SyntaxOut::Decline(exts) => cmds.push(Cmd::SetConfig {
                config: app.cfg.user_config.clone(),
                layers: app.cfg.agent_env.sources(),
                setting: Setting::Declined(exts),
            }),
        }
    }
}

/// The popup that shows: its text, for the view.
pub fn shown_question(app: &App) -> Option<String> {
    app.syntaxes.view().question
}

/// The time when the list that waits for a pause may show (SYNTAX-13).
pub(crate) fn due(app: &App) -> Option<Instant> {
    app.syntaxes.due(app.now.instant, free(app))
}

/// The plugin folder of the syntaxes, beside the config of the user: the core watches it and
/// loads from it (SYNTAX-5).
pub fn plugins(app: &App) -> PathBuf {
    app.cfg.user_config.with_file_name("syntaxes")
}

/// No popup shows: no overlay of a part, no key float, and no music question.
fn free(app: &App) -> bool {
    use crate::core::app::overlays::{Overlay, open_now};
    let by_message = [Overlay::KeyFloat, Overlay::MusicQuestion];
    !open_now(app).iter().any(|(_, open)| *open)
        && !by_message.into_iter().any(|o| app.overlays.has(o))
}

/// After each step: a key, a paste or a click starts the pause again, and the list that waits
/// shows when the pause is over and no other popup shows (SYNTAX-2).
pub(crate) fn after_step(app: &mut App, cmds: &mut Commands, input: bool) {
    if input {
        syntax_msg(app, cmds, SyntaxMsg::Heard);
    }
    let free = free(app);
    syntax_msg(app, cmds, SyntaxMsg::Settle { free });
}

/// A new chat of the agent: the transcript shows `shown`, a short question that names the
/// extensions, and the agent gets `text`, the instructions (SYNTAX-3).
fn ask_agent(app: &mut App, cmds: &mut Commands, shown: String, text: String) {
    chat::open_panel(app, cmds);
    if !app.agent.view().shown() || app.cfg.offline {
        return info::flash(
            app,
            "syntax colors: the chat of the agent does not open now; the question comes again at the next start",
        );
    }
    let (shown, text) = (format!("/new {shown}"), format!("/new {text}"));
    let scope = info::scope(app, Pass::Front);
    chat::ask_question(
        app,
        cmds,
        Question {
            shown,
            text,
            ..Default::default()
        },
        scope,
    );
}

/// A key of the popup: `yes` and `ok` say yes, `no` says no, `esc` closes it with no answer.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let yes = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(Some(true)),
        Some(QuestionAct::No) => Some(Some(false)),
        _ => (k.code == KeyCode::Esc).then_some(None),
    };
    if let Some(yes) = yes {
        syntax_msg(app, cmds, SyntaxMsg::Answer(yes));
    }
}

/// A click on an answer of the popup.
pub(crate) fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    use crate::core::app::target::Target;
    if let Some(yes) = p.find(|t| {
        if let Target::SyntaxAnswer(yes) = t {
            Some(*yes)
        } else {
            None
        }
    }) {
        syntax_msg(app, cmds, SyntaxMsg::Answer(Some(yes)));
    }
}

#[cfg(test)]
#[path = "syntax_question_tests.rs"]
mod tests;
