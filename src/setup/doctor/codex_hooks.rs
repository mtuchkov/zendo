//! The trust of the hooks of zendo in the Codex config, in `zendo doctor` (CODEXCLI-9 to
//! CODEXCLI-11): doctor reports it; `--fix` asks in a terminal and records it, and skips it when no
//! one can answer, as in an upgrade or a piped installer.
use super::{BTreeMap, Out, Path, PathBuf, agent_var};
use crate::setup::answers::{Answers, CODEX_TRUST};
use crate::setup::codex_trust;
use std::io::{BufRead, Write};
use std::{fs, io};

/// What `--fix` may do: nothing (no `--fix`), ask the user with `Ask`, or nothing as no one can
/// answer.
pub enum Fix<'a> {
    No,
    Ask(&'a mut dyn FnMut() -> bool),
    NoTerminal,
}

/// Report the trust of the hooks of zendo in the Codex config of the agents `env`, and repair it
/// with `fix`. An answer in `answers` for the same state counts in place of a question (CMD-32).
/// Without a Codex home there is no line.
pub(super) fn codex_hooks(
    env: &BTreeMap<String, String>,
    locks: &Path,
    answers: &Answers,
    fix: Fix,
    o: &mut Out,
) {
    let process = PathBuf::from(agent_var(env, "HOME").unwrap_or_default());
    let codex = agent_var(env, "CODEX_HOME").map_or_else(|| process.join(".codex"), PathBuf::from);
    if !codex.is_dir() {
        return;
    }
    let config = codex.join("config.toml");
    if codex_trust::is_trusted(&config) {
        // The record of trust is the memory of a yes; a no from before no longer counts (CMD-32).
        let _ = answers.forget(CODEX_TRUST);
        let _ = answers.drop_retry(CODEX_TRUST);
        return o.ok("Codex hooks", "Codex trusts the hooks of zendo");
    }
    let state = codex_trust::state(&fs::read_to_string(&config).unwrap_or_default());
    let agreed = match fix {
        Fix::No => return o.warn("Codex hooks", "Codex does not trust the hooks of zendo: `zendo doctor --fix` in a terminal records the trust"),
        _ if answers.said_no(CODEX_TRUST, &state) => return o.warn("Codex hooks", "Codex does not trust the hooks of zendo: you said no; zendo asks again when its hooks or the trust in the Codex config change"),
        Fix::NoTerminal => return o.warn("Codex hooks", "Codex does not trust the hooks of zendo; no one can answer here, so run `zendo doctor --fix` in a terminal"),
        Fix::Ask(ask) => ask(),
    };
    if !agreed {
        // A no is kept, and it answers the mark of the question (CMD-32, CMD-33).
        let _ = answers.remember(CODEX_TRUST, &state, false);
        let _ = answers.drop_retry(CODEX_TRUST);
        return o.warn(
            "Codex hooks",
            "Codex does not trust the hooks of zendo: not recorded",
        );
    }
    match codex_trust::record(locks, &config) {
        Ok(()) => {
            let _ = answers.drop_retry(CODEX_TRUST);
            o.ok(
                "Codex hooks",
                format!(
                    "recorded the trust of the hooks of zendo in {}",
                    config.display()
                ),
            );
        }
        Err(e) => {
            // The yes did not persist: zendo asks again at its next start (CMD-33).
            let _ = answers.mark_retry(CODEX_TRUST);
            o.fail(
                "Codex hooks",
                format!(
                    "could not record the trust of the hooks of zendo in {}: {e}",
                    config.display()
                ),
            );
        }
    }
}

/// Ask the user in the terminal whether Codex may trust the hooks of zendo (CODEXCLI-10): the
/// question goes to stderr, as the other questions of zendo do.
pub fn ask_in_terminal() -> bool {
    ask(&mut io::stdin().lock(), &mut io::stderr())
}

/// Ask on `out`, and read the answer from `input`.
fn ask(input: &mut dyn BufRead, out: &mut dyn Write) -> bool {
    let _ = write!(
        out,
        "  Trust the hooks of zendo in Codex? They report the state of Codex and its new conversations. [y/N] "
    );
    let _ = out.flush();
    let mut line = String::new();
    input.read_line(&mut line).is_ok() && matches!(line.trim(), "y" | "Y" | "yes")
}

#[cfg(test)]
#[path = "codex_hooks_tests.rs"]
mod tests;
