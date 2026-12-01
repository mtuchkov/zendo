//! The strict settings with an error in `zendo doctor` and in the commands that start an agent
//! (docs/zendo/profile-errors.md).
use super::*;
use crate::setup::config::trust::Terminal;

/// The fix of a strict setting with an error.
fn fix(k: &str) -> &'static str {
    match k {
        "notes" => "[notes] needs path and machine, as `zendo setup --notes-repo` writes them",
        "env" => "each variable of [env] is a text, a number, true or false",
        "agent" => "agent is the command of the agent, a text, as `zendo setup --agent-cmd` writes it",
        "system_ca" => "system_ca is true or false",
        "name_models" => "[name_models] gives claude, codex or other the name of a model, a text",
        _ => "fix the line by hand",
    }
}

/// Each strict setting of the run with an error: its file and line, the feature that is off, and
/// the fix (PROFILE-20).
pub(super) fn check_off(env: &config::AgentEnv, o: &mut Out) {
    for (k, said) in &env.off {
        o.fail("settings", said);
        o.hint(fix(k));
    }
}

/// The other problems of the profile file of the run, with the file and the line: a setting of
/// zendo itself with an error falls back, and doctor names it (PROFILE-15, PROFILE-20).
pub(super) fn check_profile_file(env: &config::AgentEnv, config: &Path, o: &Out) {
    let Some(name) = env.profile.as_deref() else { return };
    let file = config::layers::profile_file(config, name);
    let run = config::layers::load(config, Some(name));
    let strict = |e: &str| run.off.values().any(|o| o.problem.error == e);
    for (_, p) in run.problems.iter().filter(|(origin, p)| *origin == config::parts::Origin::Profile && !strict(&p.error)) {
        let line = p.line.map(|n| format!(" line {n}")).unwrap_or_default();
        o.warn("profile", format!("{}{line}: {}", file.display(), p.error));
    }
}

/// Why no agent starts in this run, or None (PROFILE-14). With an error in `env`, `zendo doctor`
/// asks in `terminal` whether to start the agents of its checks without the variables of the
/// profile, and they start only after `y` (PROFILE-21); with an error in `agent`, nothing starts.
pub fn agents_off(env: &config::AgentEnv, doctor: bool, terminal: Option<Terminal>) -> Option<String> {
    if let Some(said) = env.off.get("agent") {
        return Some(said.clone());
    }
    let said = env.off.get("env")?;
    let Some(t) = terminal.filter(|_| doctor) else { return Some(said.clone()) };
    let profile = env.profile.as_deref().unwrap_or("");
    let _ = write!(t.out, "zendo: {said}\n  Start the agents of the checks without the variables of the profile {profile}? [y/N] ");
    let _ = t.out.flush();
    let mut answer = String::new();
    let yes = t.input.read_line(&mut answer).is_ok() && matches!(answer.trim().to_lowercase().as_str(), "y" | "yes");
    (!yes).then(|| said.clone())
}

/// `agents_off` with the terminal of zendo, when it has one: stdin and stderr.
pub fn agents_off_here(env: &config::AgentEnv, doctor: bool) -> Option<String> {
    let (stdin, mut err) = (std::io::stdin(), std::io::stderr());
    let mut input = stdin.lock();
    let terminal = (stdin.is_terminal() && err.is_terminal()).then_some(Terminal { input: &mut input, out: &mut err });
    agents_off(env, doctor, terminal)
}

/// What doctor says about the agents of its checks: none start, or they start without the
/// variables of a profile with an error (PROFILE-21). True when they start.
pub(super) fn say_agents(paths: &Paths, o: &mut Out) -> bool {
    match (&paths.agents_off, paths.env.off.contains_key("env")) {
        (Some(why), _) => {
            o.warn("agent", format!("{why}: the checks start no agent"));
            false
        }
        (None, true) => {
            o.warn("agent env", format!("the checks start the agent without the variables of the profile {}", paths.env.profile.as_deref().unwrap_or("")));
            true
        }
        (None, false) => true,
    }
}

#[cfg(test)]
#[path = "off_tests.rs"]
mod tests;
