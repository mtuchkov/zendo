//! `zendo doctor`: check each step of the setup.
use super::{BTreeMap, Change, Fix, IsTerminal, Out, Path, Paths, Problem, Source, UserConfig, agent_var, agent_vars, apply, check_adapter, check_claude, check_node, codex_hooks, config, counts, fix_adapter, fix_structure, fonts, handoff_key, handshake, is_tls_error, live_prompt, lsp, notes_repo_check, off, project_changes, structure_problem, user_changes, user_files};

/// The flags of `zendo doctor`.
#[derive(Clone, Copy, Default)]
pub struct DoctorFlags {
    /// Also send one short prompt to Claude (CMD-7).
    pub live: bool,
    /// Repair what needs no agent and no answer (CMD-15).
    pub fix: bool,
    /// `--agent`: the agent repairs what `--fix` cannot (STRUCT-7, FONT-25).
    pub agent: bool,
}

/// `zendo doctor`: check every step. Without `--fix` it writes no file (CMD-14).
pub async fn doctor(paths: &Paths, agent_flag: Option<String>, flags: DoctorFlags) -> bool {
    let mut o = Out::new();
    o.head(if flags.fix { "zendo doctor --fix" } else { "zendo doctor" });
    let (agent, _) = config::resolve_agent(agent_flag.clone(), &UserConfig::load());
    // One place for the run: `--fix` and the checks look for the languages once (LSP-2).
    let place = lsp::Place::of(paths);
    let repaired = !flags.fix || repair(paths, agent_flag.clone(), &agent, flags.agent, &place, &mut o).await;
    // After an upgrade, `--fix` runs anywhere: outside a repository its checks are no failures.
    let ok = checks(paths, agent_flag, flags.live, flags.fix, &place, &mut o).await && repaired;
    // The font recipe of this terminal: a broken one names the repair, and is no failure of doctor.
    let env = agent_vars(&UserConfig::load(), paths);
    // PROFILE-14: no agent writes a font recipe while `env` or `agent` has an error.
    let recipe_agent = flags.fix && flags.agent && paths.agents_off.is_none();
    fonts::with_session(&env, |s| fonts::recipe_doctor(&o, s, recipe_agent, &|name| fonts::find_program(&env, name)));
    let mut ask = codex_hooks::ask_in_terminal;
    // A question needs a terminal to answer in and to ask on (CODEXCLI-10, CODEXCLI-11).
    let fix = match (flags.fix, std::io::stdin().is_terminal() && std::io::stderr().is_terminal()) {
        (false, _) => Fix::No,
        (true, true) => Fix::Ask(&mut ask),
        (true, false) => Fix::NoTerminal,
    };
    codex_hooks::codex_hooks(&env, &paths.locks, &paths.answers, fix, &mut o);
    let pending: Vec<Change> = user_changes(&user_files(&paths.env.vars)).into_iter().chain(project_changes(&paths.root, &agent)).collect();
    for c in &pending {
        o.warn(c.label, format!("not up to date: {}", c.what));
    }
    println!();
    match structure_problem(&paths.root) {
        Some(_) if flags.fix => println!("  To give {} to the agent: zendo doctor --fix --agent\n", crate::docs::structure::FILE),
        Some(_) => println!("  To repair {}: zendo doctor --fix\n", crate::docs::structure::FILE),
        None if !pending.is_empty() => println!("  To bring these files up to date: zendo doctor --fix\n"),
        None => {}
    }
    if ok && !flags.live {
        println!("  All checks passed. `zendo doctor --live` also sends one short prompt to Claude.");
    } else if ok {
        println!("  All checks passed.");
    }
    ok
}

/// `zendo doctor --fix`: each repair that needs no agent and no answer, on the machine and in the
/// repository (CMD-15); with `claude`, the rest of the structure file goes to Claude.
async fn repair(paths: &Paths, agent_flag: Option<String>, agent: &str, claude: bool, place: &lsp::Place, o: &mut Out) -> bool {
    // An agent command of the user is not the pinned adapter: zendo installs nothing for it.
    let adapter = agent_flag.is_some() || fix_adapter(paths, o).await;
    apply(&paths.locks, user_changes(&user_files(&paths.env.vars)), o);
    apply(&paths.locks, project_changes(&paths.root, agent), o);
    lsp::fix_lsp(place, &crate::lsp::System, o);
    let structure = match structure_problem(&paths.root) {
        Some(problem) => fix_structure(paths, agent_flag, problem, claude, o).await || !claude,
        None => true,
    };
    adapter && structure && !o.failed
}

pub(super) async fn checks(paths: &Paths, agent_flag: Option<String>, live: bool, quiet_outside_repo: bool, place: &lsp::Place, o: &mut Out) -> bool {
    let cfg = UserConfig::load();
    let env = agent_vars(&cfg, paths);
    check_repo(paths, &cfg, quiet_outside_repo, o);
    check_agent_env(&paths.env, o);
    off::check_off(paths, o);
    off::check_layer_files(&paths.env, &paths.locks, &config::config_path(), o);
    check_settings(&cfg, o);
    lsp::check_lsp(place, &crate::lsp::System, o);
    check_music(&cfg, o);
    check_structure(paths, o);
    let (cmd, source) = check_config(&paths.locks, &cfg, agent_flag, o);
    check_network(&env, o);
    check_node(&cmd, source, &env, o).await;
    let handoff = handoff_key(&cfg);
    let kind = check_adapter(&cmd, source, &env, &handoff, o);
    // PROFILE-14, PROFILE-21: no agent starts while `env` or `agent` has an error, unless the user
    // said that the checks may start it without the variables of the profile.
    if !off::say_agents(paths, o) {
        return !o.failed;
    }
    check_claude(kind, &env, &handoff, o).await;
    if let Some((h, mut rx)) = handshake(paths, &cmd, source, &env, o).await {
        if live {
            live_prompt(&h, &mut rx, o).await;
        }
        drop(h);
    }
    !o.failed
}

/// The output of the lofi music: a missing one is no failure, zendo works without it (LOFI-3).
fn check_music(cfg: &UserConfig, o: &mut Out) {
    let start = if cfg.music == Some(false) { "off at the start" } else { "on at the start" };
    match crate::music::probe() {
        Ok(out) => o.ok("music", format!("{start}, through {out}")),
        Err(why) => o.warn("music", format!("not available: {why}")),
    }
}

fn check_repo(paths: &Paths, cfg: &UserConfig, quiet_outside_repo: bool, o: &mut Out) {
    // Repo and notes. Setup runs anywhere, e.g. from the installer: skip them outside a repo.
    o.ok("zendo", env!("CARGO_PKG_VERSION"));
    let in_repo = crate::repo::is_repo(&paths.root);
    if in_repo {
        o.ok("repo", paths.root.display().to_string());
    } else if !quiet_outside_repo {
        o.warn("repo", format!("{} (no .git: zendo uses this folder)", paths.root.display()));
    }
    let rel = paths.notes_dir.strip_prefix(&paths.root).unwrap_or(&paths.notes_dir).display().to_string();
    match std::fs::read_dir(&paths.notes_dir) {
        _ if !in_repo && quiet_outside_repo => {}
        // PROFILE-14: with an error in `notes`, no note opens, saves or syncs anywhere.
        _ if paths.env.off.contains_key("notes") => o.warn("notes", "off: no note opens, saves or syncs; see the settings below"),
        Ok(d) => {
            let n = d.filter_map(|e| e.ok()).filter(|e| e.path().extension().is_some_and(|x| x == "md")).count();
            o.ok("notes", format!("{rel} · {n} notes"));
        }
        Err(_) => o.warn("notes", format!("{rel} does not exist yet; zendo creates it on the first note")),
    }
    if let Some(n) = cfg.notes_repo() {
        notes_repo_check(n, o);
    }
}

fn check_settings(cfg: &UserConfig, o: &mut Out) {
    let (on, hl_problems) = crate::runtime::syntax_load::problems(cfg.highlight.as_ref());
    o.ok("highlight", on.join(", "));
    for p in hl_problems {
        o.warn("highlight", p);
    }
    let (_, problems) = cfg.keymap();
    if let (Some(path), true) = (&cfg.keymap, problems.is_empty()) {
        o.ok("keys", format!("keymap {path}"));
    }
    if !cfg.keys.is_empty() && problems.is_empty() {
        o.ok("keys", format!("{} pane(s) with own keys", cfg.keys.len()));
    }
    for p in problems {
        o.warn("keys", p);
    }

}

fn check_structure(paths: &Paths, o: &mut Out) {
    // FIND-48: many tag patterns are a warning, not a problem of the file.
    if let Some(w) = crate::docs::structure::Structure::load(&paths.root).and_then(Result::ok).and_then(|s| s.tag_patterns_warning()) {
        o.warn("tags", w);
    }
    // The project structure file, when the repo has one.
    match structure_problem(&paths.root) {
        None => {
            if let Some(Ok(st)) = crate::docs::structure::Structure::load(&paths.root) {
                o.ok("structure", format!("{} · {}", crate::docs::structure::FILE, counts(&st)));
            }
        }
        Some(Problem::Missing) => o.warn("structure", format!("no {}, but project-structure.md is there", crate::docs::structure::FILE)),
        Some(Problem::Parse(e)) => {
            o.fail("structure", format!("{} does not parse", crate::docs::structure::FILE));
            o.more(e.lines().take(6).collect::<Vec<_>>().join("\n"));
        }
        Some(Problem::Issues(list)) => {
            o.warn("structure", format!("{}: zendo does not understand {} thing{}", crate::docs::structure::FILE, list.len(), if list.len() == 1 { "" } else { "s" }));
            let shown: Vec<String> = list.iter().take(8).map(|i| format!("{}: {}", i.at, i.what)).collect();
            o.more(shown.join("\n"));
            if list.len() > 8 {
                o.more(format!("… and {} more", list.len() - 8));
            }
        }
    }

}

fn check_config(locks: &Path, cfg: &UserConfig, agent_flag: Option<String>, o: &mut Out) -> (String, Source) {
    // Config and agent command.
    let cpath = config::config_path();
    // Each line with an error, with its number; zendo reads every other setting (CMD-17, CMD-18).
    let (_, problems) = UserConfig::read_from(&cpath);
    for p in &problems {
        match p.line {
            Some(n) => o.warn("config", format!("{} line {n}: {}", cpath.display(), p.error)),
            None => o.fail("config", format!("cannot read {}: {}", cpath.display(), p.error)),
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
        o.ok("config", format!("{}{}", cpath.display(), if names.is_empty() { String::new() } else { format!(" · profiles: {}", names.join(", ")) }));
    } else {
        o.warn("config", format!("{} not found (run `zendo setup`)", cpath.display()));
    }
    let (cmd, source) = config::resolve_agent(agent_flag, cfg);
    o.ok("agent", &cmd);
    o.more(format!("from {}", source.label()));

    (cmd, source)
}

pub(super) fn check_network(env: &BTreeMap<String, String>, o: &mut Out) {
    // The variables of the agents that change how Node and npm connect (ENV-1).
    let mut net = Vec::new();
    for k in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "NO_PROXY", "NODE_OPTIONS", "NODE_EXTRA_CA_CERTS"] {
        if let Some(v) = agent_var(env, k).map(|v| v.to_string_lossy().into_owned()) {
            let shown = if k.contains("PROXY") || k.contains("proxy") { "set".to_string() } else { v.clone() };
            net.push(format!("{k}={shown}"));
            if k == "NODE_EXTRA_CA_CERTS" && !Path::new(&v).exists() {
                o.fail("CA file", format!("NODE_EXTRA_CA_CERTS points to a missing file: {v}"));
            }
        }
    }
    if !net.is_empty() {
        o.ok("network", net.join(" · "));
    }

}

/// Show the agent's own error lines and the fix for the known ones.
pub(super) fn explain_log(o: &Out, log: &Path) {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let errs: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("Stderr ")).filter(|l| !l.trim().is_empty()).collect();
    if !errs.is_empty() {
        let tail: Vec<&str> = errs.iter().rev().take(4).rev().copied().collect();
        o.more(tail.join("\n"));
    }
    if is_tls_error(&text) {
        o.hint("npm does not trust the certificate of your network. Run `zendo setup`.");
    } else if text.contains("command not found") || text.contains("No such file") || text.contains("ENOENT") {
        o.hint("The agent command was not found. Run `zendo setup`, or check --agent.");
    }
    o.more(format!("full log: {}", log.display()));
}

/// The profile of this run and the lines of `.envrc` that zendo skipped (PROFILE-7, ENV-7).
fn check_agent_env(env: &config::AgentEnv, o: &mut Out) {
    match &env.profile {
        Some(p) => o.ok("profile", format!("{p}: {}", env.vars.keys().cloned().collect::<Vec<_>>().join(" "))),
        None if env.vars.is_empty() => {}
        None => o.ok("agent env", env.vars.keys().cloned().collect::<Vec<_>>().join(" ")),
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
