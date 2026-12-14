//! `zendo setup`: install the agent adapter, check the login, set the notes repo.
use super::{BTreeMap, Duration, Out, Path, PathBuf, Paths, SYSTEM_CA, UserConfig, apply, checks, config, fonts, is_tls_error, lsp, move_notes, npm_errors, run, tls_hints, user_changes, user_files, with_system_ca};

pub async fn setup(paths: &Paths, agent_flag: Option<String>, notes_repo: Option<String>) -> bool {
    let mut o = Out::new();
    o.head("zendo setup");
    // Every setting without an error; the save changes only the lines of what setup changes
    // (CMD-17, CMD-19).
    let mut cfg = start_settings(paths, &config::config_path());
    let before = cfg.copy();
    let Some(turned_on) = set_notes_repo(&mut cfg, notes_repo.as_deref(), paths.settings != config::config_path(), &mut o) else { return false };

    // 1. Node and npm.
    let env = paths.env.vars.clone();
    match run("node", &["--version"], &env, 20).await {
        Some((true, v)) => o.ok("node", v),
        _ => {
            o.fail("node", "not found");
            o.hint("Install Node.js 18 or newer (22 LTS is best), then run `zendo setup` again.");
            return false;
        }
    }
    let system_ca = matches!(run("node", &[SYSTEM_CA, "-e", "0"], &BTreeMap::new(), 20).await, Some((true, _)));

    let (profile, agent) = agent_plan(paths, &config::config_path(), &cfg, agent_flag.as_deref());
    match profile {
        None => {}
        // 2. The adapter zendo needs is there: no network.
        Some(profile) if profile.installed() => o.ok("adapter", format!("{}@{} is installed", profile.package, profile.version)),
        Some(profile) if !install_adapter(profile, &env, system_ca, &mut cfg, &mut o).await => return false,
        Some(_) => {}
    }
    cfg.agent = agent;

    if !save_settings(paths, &config::config_path(), (&before, &cfg), &mut o) {
        return false;
    }

    // The zendo section in the instructions of the user (SESSIONS-22).
    apply(&paths.locks, user_changes(&user_files(&env)), &mut o);

    // 4. Check the whole path, with the settings as setup saved them.
    let saved = with_saved(paths, &config::config_path());
    let paths = &saved;
    let ok = checks(paths, None, false, true, &lsp::Place::of(paths), &mut o).await;
    // 5. The notes repo is new: Claude moves the notes of this repo into it.
    let mut moved = true;
    if ok && turned_on && crate::repo::is_repo(&paths.root) && !crate::setup::sync::notes_in(&paths.repo_notes).is_empty() {
        let n = cfg.notes_repo().cloned().expect("set above");
        moved = move_notes(paths, None, &n, &mut o).await;
    }
    // The recommended fonts, when their list is new to this machine (FONT-18).
    fonts::fonts_note(&o);
    println!();
    if ok {
        println!("  Ready. Run `zendo` in a repository.");
    }
    ok && moved
}

/// `zendo doctor --fix`: install the pinned adapter of the agent of the user when it is not there
/// (CMD-15). The config changes only when the install does.
pub(super) async fn fix_adapter(paths: &Paths, o: &mut Out) -> bool {
    // The save changes only the lines of the adapter (CMD-19).
    let mut cfg = settings_of(paths, &config::config_path());
    let before = cfg.copy();
    // A command of the user in the config is not a profile: zendo installs nothing for it.
    let Some(profile) = cfg.agent.as_deref().map_or(Some(&config::CLAUDE), config::Profile::by_id) else { return true };
    let env = paths.env.vars.clone();
    // Without Node.js the checks report it, with the fix.
    if profile.installed() || !matches!(run("node", &["--version"], &env, 20).await, Some((true, _))) {
        return true;
    }
    let system_ca = matches!(run("node", &[SYSTEM_CA, "-e", "0"], &BTreeMap::new(), 20).await, Some((true, _)));
    install_adapter(profile, &env, system_ca, &mut cfg, o).await && save_settings(paths, &config::config_path(), (&before, &cfg), o)
}

/// The agent of setup: a profile (claude, codex) from `--agent` or the settings `cfg`, else
/// claude, whose adapter setup installs; none for a command of the user from `--agent`. And the
/// value of `agent` that setup saves: that command, the id of a profile other than claude, or none.
pub(super) fn agent_of(cfg: &UserConfig, flag: Option<&str>) -> (Option<&'static config::Profile>, Option<String>) {
    if let Some(custom) = flag.filter(|f| config::Profile::by_id(f).is_none()) {
        return (None, Some(custom.to_string()));
    }
    let profile = flag.and_then(config::Profile::by_id).or_else(|| cfg.agent.as_deref().and_then(config::Profile::by_id)).unwrap_or(&config::CLAUDE);
    (Some(profile), (profile.kind != config::Kind::Claude).then(|| profile.id.to_string()))
}

/// The adapter that setup installs: the one of `--agent`, else of the agent of the run, from every
/// layer, as the checks after it see it (PROFILE-11, CMD-15). And the value of `agent` that setup
/// saves into the settings `own` of the file that it writes: the one of `--agent`, else the value
/// that the file has (REPO-13).
pub(super) fn agent_plan(paths: &Paths, config: &Path, own: &UserConfig, flag: Option<&str>) -> (Option<&'static config::Profile>, Option<String>) {
    let profile = agent_of(&settings_of(paths, config), flag).0;
    (profile, if flag.is_some() { agent_of(own, flag).1 } else { own.agent.clone() })
}

/// The settings that setup decides on and changes: those of the file that it writes, the config
/// or the profile file over the config, without the layers after it, which setup never writes
/// (PROFILE-17, REPO-13).
pub(super) fn start_settings(paths: &Paths, config: &Path) -> UserConfig {
    config::layers::own_in(&paths.locks, config, &paths.settings).cfg
}

/// The settings of the run of setup or doctor, with every layer, read under the locks of `paths`
/// (REPO-1).
pub(super) fn settings_of(paths: &Paths, config: &Path) -> UserConfig {
    config::layers::load_in(&paths.locks, config, &paths.env.sources()).cfg
}

/// Save the settings that setup or `zendo doctor --fix` changed from `before` to `after` into the
/// file of `paths`, the config or the profile file, never the repository file or an overrides file;
/// only their lines change (PROFILE-17, CMD-19, REPO-13). Then name each of them that a later layer
/// sets (REPO-12). False when the save fails, which is named.
pub(super) fn save_settings(paths: &Paths, config: &Path, (before, after): (&UserConfig, &UserConfig), o: &mut Out) -> bool {
    if let Err(e) = config::layers::save_into(&paths.locks, &paths.settings, before, after) {
        o.fail("config", e);
        return false;
    }
    name_winners(paths, config, (before, after), o);
    true
}

/// Each setting that setup changed from `before` to `after` in its file, and that a later layer
/// of the run sets too: setup names the file whose value applies (REPO-12).
pub(super) fn name_winners(paths: &Paths, config: &Path, (before, after): (&UserConfig, &UserConfig), o: &mut Out) {
    let keys = config::layers::changed(before, after);
    for (key, file) in config::layers::winners(&paths.locks, config, &paths.env.sources(), &paths.settings, &keys) {
        o.warn("settings", format!("{key}: {} sets it too, so its value applies, not the one that setup wrote into {}", file.display(), paths.settings.display()));
    }
}

/// `paths` with the errors of the strict settings of the files as they are now: a save of setup can
/// fix one (PROFILE-20).
pub(super) fn with_saved(paths: &Paths, config: &Path) -> Paths {
    let run = config::layers::load_run(config, &paths.env.sources());
    let env = config::AgentEnv { off: config::layers::off_messages(&run, config), ..paths.env.clone() };
    Paths { env, ..paths.clone() }
}

/// `--notes-repo`: turn the notes repo on or off; off is `notes = false` in a profile file, which
/// goes over the notes repo of the config (PROFILE-17, PROFILE-22). `Some(true)` when it was turned
/// on now; `None` on an error.
pub(super) fn set_notes_repo(cfg: &mut UserConfig, spec: Option<&str>, profile: bool, o: &mut Out) -> Option<bool> {
    match spec {
        None => Some(false),
        Some("off") => {
            cfg.notes = profile.then_some(config::Notes::Off);
            o.ok("notes repo", "off: notes stay in each repository");
            Some(false)
        }
        Some(spec) => match use_notes_repo(spec, cfg.notes_repo()) {
            Ok(n) => {
                o.ok("notes repo", format!("{} · this machine: {}", n.path.display(), n.machine));
                cfg.notes = Some(config::Notes::Repo(n));
                Some(true)
            }
            Err(e) => {
                o.fail("notes repo", e);
                o.hint("Give a folder with a git clone, or a git URL: zendo setup --notes-repo git@github.com:you/notes.git");
                None
            }
        },
    }
}

/// Step 2: install the adapter once, pinned, outside the repo. No `npm ping`: some company
/// registries do not answer it, but install works through them.
async fn install_adapter(profile: &config::Profile, env: &BTreeMap<String, String>, system_ca: bool, cfg: &mut UserConfig, o: &mut Out) -> bool {
    let dir = profile.install_dir();
    let _ = std::fs::create_dir_all(&dir);
    let pkg = format!("{}@{}", profile.package, profile.version);
    let dir_s = dir.display().to_string();
    let install = |env: BTreeMap<String, String>| {
        let dir_s = dir_s.clone();
        let pkg = pkg.clone();
        async move { run("npm", &["install", "--prefix", &dir_s, "--no-fund", "--no-audit", "--omit=dev", "--loglevel=error", &pkg], &env, 600).await }
    };
    if o.color {
        print!("  … {:<11}installing {pkg}", "adapter");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }
    let mut r = install(env.clone()).await;
    // A certificate error: try the system CA store once, and keep it when it works.
    if let Some((false, out)) = &r
        && is_tls_error(out)
        && system_ca
    {
        let again = install(with_system_ca(env)).await;
        if matches!(again, Some((true, _))) {
            cfg.system_ca = Some(true);
            if o.color {
                print!("\r\x1b[2K");
            }
            o.ok("registry", format!("works with NODE_OPTIONS={SYSTEM_CA}; saved for zendo"));
        }
        r = again;
    }
    if o.color {
        print!("\r\x1b[2K");
    }
    match r {
        Some((true, _)) if profile.entry_path().exists() => {
            o.ok("adapter", format!("{pkg} in {}", dir.display()));
            true
        }
        Some((_, out)) => {
            if is_tls_error(&out) {
                o.fail("adapter", "npm does not trust the certificate of your network");
                o.more(npm_errors(&out));
                tls_hints(o, system_ca);
            } else {
                o.fail("adapter", format!("npm could not install {pkg}"));
                o.more(npm_errors(&out));
                o.hint("Check the npm registry and proxy: `npm config get registry`, `npm config get proxy`, HTTPS_PROXY.");
                o.hint("On a VPN that blocks npm: run `zendo setup` once off the VPN. After that, zendo needs no npm.");
            }
            false
        }
        None => {
            o.fail("npm", "not found");
            o.hint("npm comes with Node.js. Check your Node install.");
            false
        }
    }
}

/// The notes repo from a folder with a clone, or from a git URL (cloned into the data folder).
pub(super) fn use_notes_repo(spec: &str, old: Option<&config::NotesRepo>) -> Result<config::NotesRepo, String> {
    let url = spec.contains("://") || (spec.contains('@') && spec.contains(':') && !Path::new(spec).exists());
    let path = if url {
        let dest = config::data_dir().join("notes");
        if !crate::repo::is_repo(&dest) {
            let _ = std::fs::create_dir_all(config::data_dir());
            let d = dest.display().to_string();
            crate::setup::sync::git(&config::data_dir(), &["clone", "-q", spec, &d], Duration::from_secs(300)).map_err(|e| format!("cannot clone {spec}: {e}"))?;
        } else if crate::setup::sync::origin_of(&dest).as_deref() != Some(&crate::setup::sync::normalize_origin(spec)) {
            return Err(format!("{} holds another repo; move it away or give its folder", dest.display()));
        }
        dest
    } else {
        let p = spec.strip_prefix("~/").map(|r| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(r)).unwrap_or_else(|| PathBuf::from(spec));
        let p = p.canonicalize().map_err(|_| format!("{spec} does not exist"))?;
        if !crate::setup::sync::is_work_tree(&p) {
            return Err(format!("{} is not a git repository (git init, or clone your notes repo there)", p.display()));
        }
        p
    };
    Ok(config::NotesRepo {
        path,
        machine: old.map(|o| o.machine.clone()).unwrap_or_else(crate::setup::sync::machine_name),
        sync_seconds: old.map_or(crate::setup::sync::DEFAULT_SECONDS, |o| o.sync_seconds),
    })
}

pub(super) fn notes_repo_check(n: &config::NotesRepo, o: &mut Out) {
    if !crate::setup::sync::is_work_tree(&n.path) {
        o.fail("notes repo", format!("{} is not a git repository", n.path.display()));
        o.hint("Run `zendo setup --notes-repo <folder or git URL>`, or `zendo setup --notes-repo off`.");
        return;
    }
    let remote = crate::setup::sync::origin_of(&n.path);
    o.ok("notes repo", format!("{} · {} · sync every {} s", n.path.display(), remote.as_deref().unwrap_or("no remote"), n.sync_seconds));
    if remote.is_none() {
        o.warn("notes sync", "no remote: the notes stay on this machine");
    }
    if n.path.join(".git/rebase-merge").exists() || n.path.join(".git/rebase-apply").exists() {
        o.fail("notes sync", "a rebase is in progress in the notes repo");
        o.hint(format!("Finish it in {}: git status, then git rebase --continue or --abort.", n.path.display()));
    }
    // NOTESREP-18: who syncs now, and an index.lock that a killed git left.
    let lock = crate::setup::sync::lock_path();
    if let Some(who) = crate::setup::sync::holder(&lock) {
        o.ok("notes sync", format!("syncing now: {who}"));
    }
    if crate::setup::sync::stale_index_lock(&n.path, &lock) {
        o.fail("notes sync", ".git/index.lock is older than a minute and no zendo syncs: every commit fails");
        o.hint(format!("Check that no git runs in {}, then remove {}.", n.path.display(), n.path.join(".git/index.lock").display()));
    }
}
