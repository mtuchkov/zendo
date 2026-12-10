//! The trust of the hooks of zendo in the Codex config, in `zendo doctor` (CODEXCLI-9 to
//! CODEXCLI-11): doctor reports it; `--fix` asks in a terminal and records it, and skips it when no
//! one can answer, as in an upgrade or a piped installer.
use super::*;

/// What `--fix` may do: nothing (no `--fix`), ask the user with `Ask`, or nothing as no one can
/// answer.
pub enum Fix<'a> {
    No,
    Ask(&'a mut dyn FnMut() -> bool),
    NoTerminal,
}

/// Report the trust of the hooks of zendo in the Codex config of the agents `env`, and repair it
/// with `fix`. Without a Codex home there is no line.
pub(super) fn codex_hooks(env: &BTreeMap<String, String>, locks: &Path, fix: Fix, o: &mut Out) {
    let process = PathBuf::from(agent_var(env, "HOME").unwrap_or_default());
    let codex = agent_var(env, "CODEX_HOME").map_or_else(|| process.join(".codex"), PathBuf::from);
    if !codex.is_dir() {
        return;
    }
    let config = codex.join("config.toml");
    if crate::setup::codex_trust::is_trusted(&config) {
        return o.ok("Codex hooks", "Codex trusts the hooks of zendo");
    }
    let agreed = match fix {
        Fix::No => return o.warn("Codex hooks", "Codex does not trust the hooks of zendo: `zendo doctor --fix` in a terminal records the trust"),
        Fix::NoTerminal => return o.warn("Codex hooks", "Codex does not trust the hooks of zendo; no one can answer here, so run `zendo doctor --fix` in a terminal"),
        Fix::Ask(ask) => ask(),
    };
    if !agreed {
        return o.warn("Codex hooks", "Codex does not trust the hooks of zendo: not recorded");
    }
    match crate::setup::codex_trust::record(locks, &config) {
        Ok(()) => o.ok("Codex hooks", format!("recorded the trust of the hooks of zendo in {}", config.display())),
        Err(e) => o.fail("Codex hooks", format!("could not record the trust of the hooks of zendo in {}: {e}", config.display())),
    }
}

/// Ask the user in the terminal whether Codex may trust the hooks of zendo (CODEXCLI-10).
pub fn ask_in_terminal() -> bool {
    use std::io::Write;
    print!("  Trust the hooks of zendo in Codex? They report the state of Codex and its new conversations. [y/N] ");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).is_ok() && matches!(line.trim(), "y" | "Y" | "yes")
}

#[cfg(test)]
#[path = "codex_hooks_tests.rs"]
mod tests;
