//! The question at start about the extensions that no syntax covers: yes opens a new chat of the
//! agent with the instructions of zendo, no adds them to `[highlight] declined` (SYNTAX-2 to
//! SYNTAX-4). `esc` gives no answer: the question comes again at the next start.
use super::*;
use crate::core::syntax_ask::{SyntaxMsg, SyntaxOut};

/// The instructions of zendo to find the syntaxes (SYNTAX-6 to SYNTAX-8).
pub const SYNTAX_PROMPT: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/syntax-prompt.md"));

/// The extensions that the popup names at most: a longer list ends with the number of the others,
/// so that the popup fits the screen.
const NAMED: usize = 6;

/// The extensions as the instructions name them: "`.proto`, `.tf`".
fn named(exts: &[String]) -> String {
    exts.iter().map(|e| format!("`.{e}`")).collect::<Vec<_>>().join(", ")
}

/// The extensions as the popup and the chat name them: at most `NAMED`, and the number of the
/// others.
fn short(exts: &[String]) -> String {
    let more = exts.len().saturating_sub(NAMED);
    let first = named(&exts[..exts.len().min(NAMED)]);
    if more == 0 { first } else { format!("{first} and {more} more") }
}

/// The search for the extensions without a syntax, at the start. The question asks the agent for
/// them: the start looks only with the agent (SYNTAX-1).
pub(crate) fn at_start(app: &mut App, cmds: &mut Commands, user: &crate::setup::config::UserConfig) {
    let declined = user.highlight.as_ref().and_then(|h| h.declined.clone()).unwrap_or_default();
    app.syntaxes.update(SyntaxMsg::Asked);
    // The start counts as the last input: the popup comes one second after it at the earliest
    // (SYNTAX-13).
    app.syntaxes.update(SyntaxMsg::Heard(app.now.instant));
    cmds.push(Cmd::FindUncovered { root: app.cfg.root.clone(), declined });
}

/// A message of the question; an answer goes to the agent or to the config.
pub(crate) fn syntax_msg(app: &mut App, cmds: &mut Commands, msg: SyntaxMsg) {
    match app.syntaxes.update(msg) {
        Some(SyntaxOut::AskAgent(exts)) => ask_agent(app, cmds, &exts),
        Some(SyntaxOut::Decline(exts)) => cmds.push(Cmd::SetConfig { config: app.cfg.user_config.clone(), profile: app.cfg.agent_env.profile.clone(), setting: Setting::Declined(exts) }),
        None => {}
    }
}

/// The popup that shows: its text, for the view.
pub fn shown_question(app: &App) -> Option<String> {
    app.syntaxes.asking().map(question)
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

/// No popup shows.
fn free(app: &App) -> bool {
    !crate::core::app::overlays::open_now(app).iter().any(|(_, open)| *open)
}

/// After each step: a key, a paste or a click starts the pause again, and the list that waits
/// shows when the pause is over and no other popup shows (SYNTAX-2).
pub(crate) fn after_step(app: &mut App, cmds: &mut Commands, input: bool) {
    let now = app.now.instant;
    if input {
        syntax_msg(app, cmds, SyntaxMsg::Heard(now));
    }
    let free = free(app);
    syntax_msg(app, cmds, SyntaxMsg::Settle { now, free });
}

/// The text of the popup.
pub fn question(exts: &[String]) -> String {
    format!("No syntax colors for {}. Ask the agent to find them?", short(exts))
}

/// The instructions with the extensions, the plugin folder and the config of the user (SYNTAX-3).
/// With a profile, the declined extensions go to the profile file when it has `[highlight]`: it
/// sets that section over the config (PROFILE-23).
pub fn instructions(exts: &[String], config: &Path, profile: Option<&str>) -> String {
    let plugins = config.parent().map_or_else(|| PathBuf::from("syntaxes"), |dir| dir.join("syntaxes"));
    let files = match profile {
        Some(name) => format!("{}, or of the profile file {} when that file has the section `[highlight]`", config.display(), crate::setup::config::layers::profile_file(config, name).display()),
        None => config.display().to_string(),
    };
    SYNTAX_PROMPT.replace("{{EXTENSIONS}}", &named(exts)).replace("{{PLUGINS}}", &plugins.display().to_string()).replace("{{CONFIG}}", &files)
}

/// A new chat of the agent: the transcript shows a short question that names the extensions, and
/// the agent gets the instructions (SYNTAX-3).
fn ask_agent(app: &mut App, cmds: &mut Commands, exts: &[String]) {
    crate::core::app::chat::open_panel(app, cmds);
    if !app.agent.view().shown() || app.cfg.offline {
        return crate::core::app::info::flash(app, "syntax colors: the chat of the agent does not open now; the question comes again at the next start");
    }
    let text = format!("/new {}", instructions(exts, &app.cfg.user_config, app.cfg.agent_env.profile.as_deref()));
    let shown = format!("/new Find syntax colors for {}", short(exts));
    let scope = crate::core::app::info::scope(app, Pass::Front);
    crate::core::app::chat::ask_question(app, cmds, crate::core::chat_input::composer::Question { shown, text, ..Default::default() }, scope);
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
pub(crate) fn click(app: &mut App, cmds: &mut Commands, p: &crate::core::app::target::Pointed) {
    use crate::core::app::target::Target;
    if let Some(yes) = p.find(|t| if let Target::SyntaxAnswer(yes) = t { Some(*yes) } else { None }) {
        syntax_msg(app, cmds, SyntaxMsg::Answer(Some(yes)));
    }
}

#[cfg(test)]
#[path = "syntax_question_tests.rs"]
mod tests;
