//! The hooks of zendo for Codex in a terminal (docs/zendo/codex-hooks.md): Codex starts with them
//! when its config trusts them; else a popup asks the user, and zendo records the trust, or Codex
//! shows its own review in the `F5` terminal, or Codex starts without them (CODEXCLI-5 to
//! CODEXCLI-8). An answer counts until the state that it was about changes (CMD-32). After the
//! upgrade of the top bar, the questions that it skipped come in popups (CMD-31). The component
//! `codex_trust` decides; the root gives it its messages and does what it tells (COMP-3, COMP-5).
use super::{App, Cmd, Commands, PathBuf};
use crate::core::agent;
use crate::core::agent::terms_io;
use crate::core::app::{events, info};
use crate::core::machine::codex_trust::{Msg as TrustMsg, Out as TrustOut};
use crate::text::codex_hooks;
use std::path::Path;

/// Codex of slot `n` waits for the answer whether its config trusts the hooks of zendo; each start
/// that comes while the trust is checked or asked for waits too. Without a Codex config, zendo
/// does not look at the trust, and Codex starts without the hooks now.
pub(in crate::core) fn waits(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>) {
    let prompt = prompt.map(str::to_string);
    trust_msg(app, cmds, TrustMsg::Wait { n, prompt });
}

/// The questions of a start: after the upgrade of the top bar, the ones that it skipped (CMD-31),
/// and the ones whose yes did not persist (CMD-33). `trust` looks at the trust of the hooks of
/// zendo, only on a machine with a Codex home; `recipe` at the font recipe of the terminal.
pub(in crate::core) fn ask_at_start(
    app: &mut App,
    cmds: &mut Commands,
    (trust, recipe): (bool, bool),
    recipes: PathBuf,
    terminal: String,
) {
    let recipe = recipe.then_some((recipes, terminal));
    trust_msg(app, cmds, TrustMsg::AtStart { trust, recipe });
}

/// A message of the questions of the machine: their commands go to the runtime, the starts of
/// Codex that waited start, and the `F5` terminal runs what they ask.
pub(in crate::core) fn trust_msg(app: &mut App, cmds: &mut Commands, msg: TrustMsg) {
    for out in app.machine.codex.update(msg) {
        match out {
            TrustOut::Ask(ask) => cmds.push(Cmd::Codex(ask)),
            TrustOut::Start { n, prompt, hooks } => {
                start_codex(app, cmds, n, prompt.as_deref(), hooks)
            }
            TrustOut::Review { before } => review_in_codex(app, cmds, &before),
            TrustOut::Fonts { terminal, zendo } => setup_fonts(app, cmds, &terminal, &zendo),
        }
    }
}

/// `zendo setup fonts` for `terminal` in the `F5` terminal, whose shell has a terminal of its own
/// (CMD-31).
fn setup_fonts(app: &mut App, cmds: &mut Commands, terminal: &str, zendo: &Path) {
    let line = format!(
        "ZENDO_TERMINAL={} {} setup fonts",
        quote(terminal),
        quote(&zendo.display().to_string())
    );
    put(app, cmds, line);
}

/// Start Codex of slot `n`, with the hooks of zendo or without them.
fn start_codex(app: &mut App, cmds: &mut Commands, n: usize, prompt: Option<&str>, hooks: bool) {
    let Some(mut cmd) = info::handoff_cli(app) else {
        return;
    };
    cmd.codex = Some(hooks);
    super::open_now(app, cmds, n, prompt, cmd);
}

/// `s` for the shell, in single quotes.
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Run `command` in the `F5` terminal.
fn put(app: &mut App, cmds: &mut Commands, command: String) {
    let put = terms_io::Msg::Put { command, run: true };
    events::agent_msg(app, cmds, agent::Msg::Terms(put));
}

/// Codex with the hooks of zendo in the `F5` terminal: it shows its review of the hooks, where the
/// user trusts them (CODEXCLI-8). The program of the hand-off counts only when it is Codex; with
/// another agent, as Claude after an upgrade, it is `codex` (CMD-31). Its hooks run without zendo
/// there, so their files are none. One message says `before`, as why, and what to do there.
fn review_in_codex(app: &mut App, cmds: &mut Commands, before: &str) {
    let program = info::handoff_cli(app)
        .filter(|cmd| cmd.codex.is_some())
        .map_or_else(|| "codex".to_string(), |cmd| cmd.program);
    let hooks = codex_hooks::args();
    let line = [
        "ZENDO_STATE=/dev/null".to_string(),
        "ZENDO_MESSAGES=/dev/null".to_string(),
        quote(&program),
    ]
    .into_iter()
    .chain(hooks.iter().map(|a| quote(a)))
    .collect::<Vec<_>>()
    .join(" ");
    put(app, cmds, line);
    info::flash(
        app,
        format!(
            "{before}Codex shows its review of the hooks in F5: trust the hooks of zendo there, then quit Codex"
        ),
    );
}

#[cfg(test)]
#[path = "codex_hooks_tests.rs"]
mod tests;
