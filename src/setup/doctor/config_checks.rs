//! `zendo doctor`: the checks of the config, of the agent environment of the run and of the
//! variables that change how Node and npm connect.

use super::{BTreeMap, Out, Path, Source, UserConfig, agent_var, config};

pub(super) fn check_config(
    locks: &Path,
    cfg: &UserConfig,
    agent_flag: Option<String>,
    o: &mut Out,
) -> (String, Source) {
    // Config and agent command.
    let cpath = config::config_path();
    // Each line with an error, with its number; zendo reads every other setting (CMD-17, CMD-18).
    let (_, problems) = UserConfig::read_from(&cpath);
    for p in &problems {
        match p.line {
            Some(n) => o.warn(
                "config",
                format!("{} line {n}: {}", cpath.display(), p.error),
            ),
            None => o.fail(
                "config",
                format!("cannot read {}: {}", cpath.display(), p.error),
            ),
        }
    }
    // A write of the settings that did not end: zendo writes neither file until the user chooses
    // (WRITE-23, WRITE-26, FAIL-7).
    let left = config::left_backups(locks, &cpath);
    left.iter().for_each(|l| o.fail("config", l));
    if !problems.is_empty() {
        o.hint("zendo reads every other setting. Fix these lines by hand.");
    } else if cpath.exists() && left.is_empty() {
        let names: Vec<&str> = cfg.profiles.keys().map(String::as_str).collect();
        o.ok(
            "config",
            format!(
                "{}{}",
                cpath.display(),
                if names.is_empty() {
                    String::new()
                } else {
                    format!(" · profiles: {}", names.join(", "))
                }
            ),
        );
    } else {
        o.warn(
            "config",
            format!("{} not found (run `zendo setup`)", cpath.display()),
        );
    }
    settings_on_exit(cfg, o);
    let (cmd, source) = config::resolve_agent(agent_flag, cfg);
    o.ok("agent", &cmd);
    o.more(format!("from {}", source.label()));

    (cmd, source)
}

/// The question at the quit about the settings of the run, while the config turns it off (KEEP-14).
pub(super) fn settings_on_exit(cfg: &UserConfig, o: &Out) {
    if cfg.ask_to_keep_settings == Some(false) {
        o.ok(
            "settings",
            "on exit not asked: ask_to_keep_settings = false in the config; changes by keys end with the run",
        );
    }
}

pub(super) fn check_network(env: &BTreeMap<String, String>, o: &mut Out) {
    // The variables of the agents that change how Node and npm connect (ENV-1).
    let mut net = Vec::new();
    for k in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "NO_PROXY",
        "NODE_OPTIONS",
        "NODE_EXTRA_CA_CERTS",
    ] {
        if let Some(v) = agent_var(env, k).map(|v| v.to_string_lossy().into_owned()) {
            let shown = if k.contains("PROXY") || k.contains("proxy") {
                "set".to_string()
            } else {
                v.clone()
            };
            net.push(format!("{k}={shown}"));
            if k == "NODE_EXTRA_CA_CERTS" && !Path::new(&v).exists() {
                o.fail(
                    "CA file",
                    format!("NODE_EXTRA_CA_CERTS points to a missing file: {v}"),
                );
            }
        }
    }
    if !net.is_empty() {
        o.ok("network", net.join(" · "));
    }
}

/// The profile of this run and the lines of `.envrc` that zendo skipped (PROFILE-7, ENV-7).
pub(super) fn check_agent_env(env: &config::AgentEnv, o: &mut Out) {
    match &env.profile {
        Some(p) => o.ok(
            "profile",
            format!(
                "{p}: {}",
                env.vars.keys().cloned().collect::<Vec<_>>().join(" ")
            ),
        ),
        None if env.vars.is_empty() => {}
        None => o.ok(
            "agent env",
            env.vars.keys().cloned().collect::<Vec<_>>().join(" "),
        ),
    }
    agent_env_warnings(env, o);
}

/// What zendo says about the agent environment: the records of the trust that it found
/// (TRUST-10), the folder that is not trusted (TRUST-6), the skipped lines of `.envrc` (ENV-7),
/// the profile that is not there (PROFILE-3).
pub(super) fn agent_env_warnings(env: &config::AgentEnv, o: &mut Out) {
    for line in &env.trusted {
        o.ok("trust", line);
    }
    if let Some(said) = &env.untrusted {
        o.warn("trust", said);
    }
    for p in &env.problems {
        o.warn("agent env", p);
    }
}
