//! The hooks of zendo for Codex in a terminal (docs/zendo/codex-hooks.md): Codex starts with them
//! when its config trusts them; else a popup asks the user, and zendo records the trust, or Codex
//! shows its own review in the `F5` terminal, or Codex starts without them (CODEXCLI-5 to
//! CODEXCLI-8). An answer counts until the state that it was about changes (CMD-32). After the
//! upgrade of the top bar, the questions that it skipped come in popups (CMD-31).
use super::*;
use crate::core::codex_trust::{Answer, Ask, Start, Told};
use crate::setup::answers::{CODEX_TRUST, FONT_RECIPE};

/// Codex of slot `n` waits for the answer whether its config trusts the hooks of zendo; each start
/// that comes while the trust is checked or asked for waits too. False: zendo does not look at the
/// trust, and Codex starts without the hooks now.
pub(crate) fn waits(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>) -> bool {
    if app.machine.codex.config().is_none() {
        return false;
    }
    app.machine.codex.wait(Start { n, prompt: prompt.map(str::to_string) });
    check(app, cmds, false);
    true
}

/// Check the trust, unless a check, a record or the popup is there already.
fn check(app: &mut App, cmds: &mut Commands, needs_home: bool) {
    let Some(config) = app.machine.codex.config().cloned().filter(|_| !app.machine.codex.pending()) else { return };
    app.machine.codex.set_busy(true);
    cmds.push(Cmd::Codex(Ask::Check { config, answers: app.machine.codex.answers.clone(), needs_home }));
}

/// The questions of a start: after the upgrade of the top bar, the ones that it skipped (CMD-31),
/// and the ones whose yes did not persist (CMD-33). `trust` looks at the trust of the hooks of
/// zendo, only on a machine with a Codex home; `recipe` at the font recipe of the terminal.
pub(crate) fn ask_at_start(app: &mut App, cmds: &mut Commands, (trust, recipe): (bool, bool), recipes: PathBuf, terminal: String) {
    if trust {
        check(app, cmds, true);
    }
    if recipe {
        cmds.push(Cmd::Codex(Ask::Recipe { answers: app.machine.codex.answers.clone(), recipes, terminal }));
    }
}

/// What the runtime found on the machine, or did to it.
pub(crate) fn told(app: &mut App, cmds: &mut Commands, told: Told) {
    if matches!(told, Told::Checked { .. } | Told::NoCodex | Told::Recorded { .. }) {
        app.machine.codex.set_busy(false);
    }
    match told {
        Told::Checked { trusted: true, .. } | Told::Recorded { error: None } => start_waiting(app, cmds, true),
        Told::Checked { said_no: true, .. } | Told::NoCodex => start_waiting(app, cmds, false),
        Told::Checked { state, .. } => app.machine.codex.ask(state),
        Told::Recorded { error: Some(error) } => {
            review_in_codex(app, cmds, &format!("could not record the trust of the hooks of zendo in the Codex config: {error}. "));
            start_waiting(app, cmds, false);
        }
        Told::Recipe { works: false, said_no: false, state, terminal } => app.machine.codex.ask_recipe(state, terminal),
        Told::Recipe { .. } => {}
    }
}

/// The user answered `question` about `state`: a no is kept (CMD-32); a yes leaves its own mark,
/// a record of trust or a working recipe, or a new mark when it does not persist (CMD-33).
fn answered(app: &App, cmds: &mut Commands, (question, mark): (&'static str, String), state: String, no: bool) {
    if let Some(answers) = app.machine.codex.answers.clone() {
        cmds.push(Cmd::Codex(Ask::Answered { answers, question, state, no, mark }));
    }
}

/// The answer of the popup of the trust (CODEXCLI-6, CODEXCLI-8, CMD-32).
pub(crate) fn answer(app: &mut App, cmds: &mut Commands, answer: Answer) {
    let Some(state) = app.machine.codex.answer() else { return };
    match (answer, app.machine.codex.config().cloned()) {
        // The record drops the mark of the question, or sets it when it fails (CMD-33).
        (Answer::Trust, Some(config)) => {
            app.machine.codex.set_busy(true);
            cmds.push(Cmd::Codex(Ask::Record { config, answers: app.machine.codex.answers.clone() }));
        }
        (Answer::InCodex, _) => {
            answered(app, cmds, (CODEX_TRUST, CODEX_TRUST.into()), state, false);
            review_in_codex(app, cmds, "");
            start_waiting(app, cmds, false);
        }
        _ => {
            answered(app, cmds, (CODEX_TRUST, CODEX_TRUST.into()), state, true);
            start_waiting(app, cmds, false);
        }
    }
}

/// The answer of the popup of the font recipe: yes runs `zendo setup fonts` for the terminal of
/// the popup in the `F5` terminal, whose shell has a terminal of its own (CMD-31); a no is kept
/// for the terminal (CMD-32).
pub(crate) fn answer_recipe(app: &mut App, cmds: &mut Commands, yes: bool) {
    let Some((state, terminal)) = app.machine.codex.answer_recipe() else { return };
    answered(app, cmds, (FONT_RECIPE, crate::setup::answers::recipe_mark(&terminal)), state, !yes);
    if !yes {
        return;
    }
    let line = format!("ZENDO_TERMINAL={} {} setup fonts", quote(&terminal), quote(&app.machine.codex.zendo.display().to_string()));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Put { command: line, run: true }));
}

/// Start each start of Codex that waited, with the hooks of zendo or without them.
fn start_waiting(app: &mut App, cmds: &mut Commands, hooks: bool) {
    for start in app.machine.codex.take_waiting() {
        start_codex(app, cmds, &start, hooks);
    }
}

/// Start Codex of `start`, with the hooks of zendo or without them.
fn start_codex(app: &mut App, cmds: &mut Commands, start: &Start, hooks: bool) {
    let Some(mut cmd) = crate::core::app::info::handoff_cli(app) else { return };
    cmd.codex = Some(hooks);
    super::open_now(app, cmds, start.n, start.prompt.as_deref(), cmd);
}

/// `s` for the shell, in single quotes.
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Codex with the hooks of zendo in the `F5` terminal: it shows its review of the hooks, where the
/// user trusts them (CODEXCLI-8). The program of the hand-off counts only when it is Codex; with
/// another agent, as Claude after an upgrade, it is `codex` (CMD-31). Its hooks run without zendo
/// there, so their files are none. One message says `before`, as why, and what to do there.
fn review_in_codex(app: &mut App, cmds: &mut Commands, before: &str) {
    let program = crate::core::app::info::handoff_cli(app).filter(|cmd| cmd.codex.is_some()).map_or_else(|| "codex".to_string(), |cmd| cmd.program);
    let hooks = crate::session::codex_hooks::args();
    let line = ["ZENDO_STATE=/dev/null".to_string(), "ZENDO_MESSAGES=/dev/null".to_string(), quote(&program)].into_iter().chain(hooks.iter().map(|a| quote(a))).collect::<Vec<_>>().join(" ");
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Put { command: line, run: true }));
    crate::core::app::info::flash(app, format!("{before}Codex shows its review of the hooks in F5: trust the hooks of zendo there, then quit Codex"));
}

#[cfg(test)]
#[path = "codex_hooks_tests.rs"]
mod tests;
