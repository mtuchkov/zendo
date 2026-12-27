//! The strict settings with an error in `zendo doctor` and in the commands that start an agent
//! (docs/zendo/profile-errors.md).
use super::{IsTerminal, Out, Path, Paths, config};
use crate::setup::answers;
use crate::setup::answers::{Answers, PROFILE_ENV};
use crate::setup::config::trust::Terminal;
use std::io;

/// The fix of a strict setting with an error.
fn fix(k: &str) -> &'static str {
    match k {
        "notes" => "[notes] needs path and machine, as `zendo setup --notes-repo` writes them",
        "env" => "each line of [env] is NAME = \"value\": a text, a number, true or false",
        "agent" => {
            "agent is the command of the agent, a text, as `zendo setup --agent-cmd` writes it"
        }
        "system_ca" => "system_ca is true or false",
        "name_models" => "[name_models] gives claude, codex or other the name of a model, a text",
        "hint_models" => "[hint_models] gives claude, codex or other the name of a model, a text",
        "auto_recap" => "auto_recap is true or false",
        "profile_dirs" => "each line of [profile_dirs] is \"<folder>\" = \"<profile>\"",
        "profiles" => "each line of [profiles.<name>] is NAME = \"value\"",
        "lsp" => {
            "each [lsp.<lang>] has command, extensions and detect, lists of texts; on and off are lists of folders; options is a table of JSON values"
        }
        _ => "fix the line by hand",
    }
}

/// Each strict setting of the run with an error: its file and line, the feature that is off, and
/// the fix (PROFILE-20). After the answer `y`, the error that stopped the agents says that the
/// checks start them without a profile (PROFILE-21).
pub(super) fn check_off(paths: &Paths, o: &mut Out) {
    let started = paths
        .agents_off
        .is_none()
        .then(|| paths.env.agents_error().map(|(k, _)| k))
        .flatten();
    for (k, said) in &paths.env.off {
        let said = if started == Some(k.as_str()) {
            said.replace(
                config::layers::NO_AGENT,
                "the checks start the agent without the variables of the profile",
            )
        } else {
            said.clone()
        };
        o.fail("settings", said);
        o.hint(fix(k));
    }
}

/// The other problems of the files of the run over the config, each with its file and line: the
/// profile file, the repository file and the overrides files. A setting of zendo itself with an
/// error falls back, and doctor names it (PROFILE-15, PROFILE-20, REPO-8, REPO-9). The files are
/// read under their locks in `locks` (WRITE-17).
pub(super) fn check_layer_files(env: &config::AgentEnv, locks: &Path, config: &Path, o: &Out) {
    let run = config::layers::load_in(locks, config, &env.sources());
    let strict = |origin, p: &config::Problem| {
        run.off
            .values()
            .any(|o| o.origin == origin && o.problem.line == p.line)
    };
    for (origin, p) in run
        .problems
        .iter()
        .filter(|(origin, p)| *origin != config::parts::Origin::Config && !strict(*origin, p))
    {
        let line = p.line.map(|n| format!(" line {n}")).unwrap_or_default();
        let label = match origin {
            config::parts::Origin::Profile => "profile",
            config::parts::Origin::Repo => "repo settings",
            _ => "overrides",
        };
        o.warn(
            label,
            format!(
                "{}{line}: {}",
                run.file_of(*origin, config).display(),
                p.error
            ),
        );
    }
}

/// Why no agent starts in this run, or None (PROFILE-14). With an error in `env`, `zendo doctor`
/// asks in `terminal` whether to start the agents of its checks without the variables of the
/// profile, and they start only after `y` (PROFILE-21); with an error in `agent`, nothing starts.
/// An answer in `answers` for the same profile and error counts in place of the question (CMD-32).
pub fn agents_off(
    env: &config::AgentEnv,
    doctor: bool,
    terminal: Option<Terminal>,
    answers: &Answers,
) -> Option<String> {
    let (k, said) = env.agents_error()?;
    if k == "agent" {
        return Some(said.clone());
    }
    let Some(t) = terminal.filter(|_| doctor) else {
        return Some(said.clone());
    };
    let profile = env.profile.as_deref().unwrap_or("");
    let state = answers::fingerprint(&[profile, said]);
    if let Some(yes) = answers.get(PROFILE_ENV, &state) {
        return (!yes).then(|| said.clone());
    }
    let _ = write!(
        t.out,
        "zendo: {said}\n  Start the agents of the checks without the variables of the profile {profile}? [y/N] "
    );
    let _ = t.out.flush();
    let mut answer = String::new();
    let yes = t.input.read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_lowercase().as_str(), "y" | "yes");
    let _ = answers.remember(PROFILE_ENV, &state, yes);
    (!yes).then(|| said.clone())
}

/// `agents_off` with the terminal of zendo, when it has one: stdin and stderr.
pub fn agents_off_here(env: &config::AgentEnv, doctor: bool, answers: &Answers) -> Option<String> {
    let (stdin, mut err) = (io::stdin(), io::stderr());
    let mut input = stdin.lock();
    let terminal = (stdin.is_terminal() && err.is_terminal()).then_some(Terminal {
        input: &mut input,
        out: &mut err,
    });
    agents_off(env, doctor, terminal, answers)
}

/// What doctor says about the agents of its checks: none start, or they start without the
/// variables of a profile with an error (PROFILE-21). True when they start.
pub(super) fn say_agents(paths: &Paths, o: &mut Out) -> bool {
    match (&paths.agents_off, paths.env.agents_error().is_some()) {
        (Some(why), _) => {
            o.warn("agent", format!("{why}: the checks start no agent"));
            false
        }
        (None, true) => {
            o.warn(
                "agent env",
                format!(
                    "the checks start the agent without the variables of the profile {}",
                    paths.env.profile.as_deref().unwrap_or("")
                ),
            );
            true
        }
        (None, false) => true,
    }
}

#[cfg(test)]
#[path = "off_tests.rs"]
mod tests;
