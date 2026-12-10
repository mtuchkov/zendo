//! The hooks of zendo for Codex in a terminal (docs/zendo/codex-hooks.md): Codex starts with them
//! when its config trusts them; else a popup asks the user, and zendo records the trust, or Codex
//! shows its own review in the `F5` terminal, or Codex starts without them (CODEXCLI-5 to
//! CODEXCLI-8).
use super::*;
use crate::core::codex_trust::{Answer, Ask, Start, Told};

/// Codex of slot `n` waits for the answer whether its config trusts the hooks of zendo. False:
/// zendo does not look at the trust, and Codex starts without them now.
pub(crate) fn waits(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>) -> bool {
    let Some(config) = app.machine.codex.config().cloned() else { return false };
    if !app.machine.codex.asking() {
        cmds.push(Cmd::Codex(Ask::Check { config, start: Start { n, prompt: prompt.map(str::to_string) } }));
    }
    true
}

/// What the runtime found in the Codex config, or did to it.
pub(crate) fn told(app: &mut App, cmds: &mut Commands, told: Told) {
    match told {
        Told::Checked { trusted: true, start } | Told::Recorded { error: None, start } => start_codex(app, cmds, &start, true),
        Told::Checked { trusted: false, start } => app.machine.codex.ask(start),
        Told::Recorded { error: Some(error), start } => {
            review_in_codex(app, cmds, &format!("could not record the trust of the hooks of zendo in the Codex config: {error}. "));
            start_codex(app, cmds, &start, false);
        }
    }
}

/// The answer of the popup (CODEXCLI-6, CODEXCLI-8).
pub(crate) fn answer(app: &mut App, cmds: &mut Commands, answer: Answer) {
    let Some(start) = app.machine.codex.answer() else { return };
    match (answer, app.machine.codex.config().cloned()) {
        (Answer::Trust, Some(config)) => cmds.push(Cmd::Codex(Ask::Record { config, start })),
        (Answer::InCodex, _) => {
            review_in_codex(app, cmds, "");
            start_codex(app, cmds, &start, false);
        }
        _ => start_codex(app, cmds, &start, false),
    }
}

/// A key of the popup: `yes` and `ok` trust, `other` trusts in Codex, `no` and `esc` do not.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let chosen = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(Answer::Trust),
        Some(QuestionAct::Other) => Some(Answer::InCodex),
        Some(QuestionAct::No) => Some(Answer::NotNow),
        _ => (k.code == KeyCode::Esc).then_some(Answer::NotNow),
    };
    if let Some(chosen) = chosen {
        answer(app, cmds, chosen);
    }
}

/// A click on an answer of the popup.
pub(crate) fn click(app: &mut App, cmds: &mut Commands, p: &crate::core::app::target::Pointed) {
    if let Some(chosen) = p.find(|t| if let crate::core::app::target::Target::CodexAnswer(a) = t { Some(*a) } else { None }) {
        answer(app, cmds, chosen);
    }
}

/// Start Codex of `start`, with the hooks of zendo or without them.
fn start_codex(app: &mut App, cmds: &mut Commands, start: &Start, hooks: bool) {
    let Some(mut cmd) = crate::core::app::info::handoff_cli(app) else { return };
    cmd.codex = Some(hooks);
    super::open_now(app, cmds, start.n, start.prompt.as_deref(), cmd);
}

/// Codex with the hooks of zendo in the `F5` terminal: it shows its review of the hooks, where the
/// user trusts them (CODEXCLI-8). One message says `before`, as why, and what to do there.
fn review_in_codex(app: &mut App, cmds: &mut Commands, before: &str) {
    let Some(cmd) = crate::core::app::info::handoff_cli(app) else { return };
    let quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let line = std::iter::once(quote(&cmd.program)).chain(crate::session::codex_hooks::args().iter().map(|a| quote(a))).collect::<Vec<_>>().join(" ");
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Put { command: line, run: true }));
    crate::core::app::info::flash(app, format!("{before}Codex shows its review of the hooks in F5: trust the hooks of zendo there, then quit Codex"));
}
