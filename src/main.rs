use anyhow::{Result, bail};
use zendo::core::app::{App, Config};
use zendo::setup::config::{self, UserConfig};
use zendo::setup::doctor;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc;

#[path = "main_args.rs"]
mod args;
use args::{HELP, read_args};

enum Run {
    Tui(Config),
    Setup(doctor::Paths, Option<String>, Option<String>),
    /// `zendo setup fonts` (FONT-7).
    Fonts(config::AgentEnv),
    Notes(doctor::Paths, Option<String>, String),
    Init(doctor::Paths, Option<String>),
    Doctor(doctor::Paths, Option<String>, doctor::DoctorFlags),
    Upgrade(bool),
}

/// The repository of `start`: the nearest git repository at or above it, within `limits`
/// (ZENDO-9). IF there is no such folder, THEN the home folder (a scratchpad), or `start` without
/// a home.
fn repo_root(start: &Path, home: Option<&Path>, limits: &zendo::repo::Limits) -> PathBuf {
    zendo::repo::root_within(start, limits).unwrap_or_else(|| home.map_or_else(|| start.to_path_buf(), Path::to_path_buf))
}

fn parse() -> Result<Run> {
    let cwd = std::env::current_dir()?;
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let root = repo_root(&cwd, home.as_deref(), &zendo::repo::Limits::from_env());
    let a = read_args()?;
    // Without a full path in HOME, the config and the data of zendo would be in the current
    // folder, where a repository can write them (TRUST-11).
    if !home.as_deref().is_some_and(Path::is_absolute) {
        bail!("zendo needs the variable HOME with the full path of your home folder");
    }
    config::move_old::move_old_settings();
    let repo_notes = if Path::new(&a.notes).is_absolute() { PathBuf::from(&a.notes) } else { root.join(&a.notes) };
    let user = UserConfig::load();
    // One agent environment for the whole run, after the question about the trust (TRUST-2); a
    // profile that is not there stops zendo (PROFILE-3).
    match a.sub {
        "notes" if a.action.is_empty() => bail!("zendo notes needs move or consolidate\n\n{HELP}"),
        "doctor" if a.with_agent && !a.fix => bail!("--agent needs --fix\n\n{HELP}"),
        _ => {}
    }
    // `zendo init` reads no `.envrc` and starts no agent, so it needs no agent environment; it
    // needs the profile of the run, for the choice of a language server (LSP-12, PROFILE-23).
    let env = match a.sub {
        "upgrade" | "keymap" => config::AgentEnv::default(),
        "init" => config::init_env(&user, a.profile.as_deref(), &cwd, home.as_deref().unwrap_or(Path::new("/")), &config::config_path(), config::trust::user_name().as_deref()),
        sub => {
            let cmd = config::trust::Command { checks: matches!(sub, "doctor" | "setup"), saves: sub != "doctor" || a.fix };
            run_env(&user, &cwd, home.as_deref(), a.profile.as_deref(), cmd)?
        }
    };
    // The settings of the run: the profile file, the repository file and the overrides files over
    // the config (PROFILE-11, REPO-1).
    config::layers::use_sources(env.sources());
    let run = UserConfig::load();
    // A settings file that a second zendo holds: the run has the text read before, or the defaults;
    // the trust question named the config already (A3R-23, A3R-32).
    config::untold_notices().iter().for_each(|n| eprintln!("zendo: {n}"));
    let (notes_cfg, notes_off, notes_dir) = notes_of_run(&run, &env, a.notes_set, &root, &repo_notes);
    if let (Some(e), "notes") = (&notes_off, a.sub) {
        bail!("{e}");
    }
    // TRUST-6: without the trust, no program of the checks starts in the folder: an agent, npm and
    // npx take settings and programs from the folder where they start.
    if env.untrusted.is_some() {
        let dir = config::data_dir();
        std::fs::create_dir_all(&dir).and_then(|()| std::env::set_current_dir(&dir)).map_err(|e| anyhow::anyhow!("cannot work in {}: {e}", dir.display()))?;
    }
    let agents_off = matches!(a.sub, "doctor" | "setup" | "notes").then(|| doctor::agents_off_here(&env, a.sub == "doctor", &zendo::setup::answers::Answers::of_machine())).flatten();
    let settings = config::layers::settings_file(&config::config_path(), a.profile.as_deref());
    let paths = doctor::Paths { root: root.clone(), notes_dir: notes_dir.clone(), repo_notes, env: env.clone(), agents_off, settings, locks: zendo::atomic::user_locks(), answers: zendo::setup::answers::Answers::of_machine() };
    Ok(match a.sub {
        "setup" if a.fonts => Run::Fonts(env),
        "setup" => Run::Setup(paths, a.agent, a.notes_repo),
        "notes" => Run::Notes(paths, a.agent, a.action),
        "init" => Run::Init(paths, a.agent),
        "doctor" => Run::Doctor(paths, a.agent, doctor::DoctorFlags { live: a.live, fix: a.fix, agent: a.with_agent }),
        "upgrade" => Run::Upgrade(a.live),
        "keymap" => {
            print!("{}", zendo::keys::DEFAULT_KEYMAP);
            std::process::exit(0);
        }
        _ => {
            let (agent, _) = config::resolve_agent(a.agent, &run);
            // PROFILE-14: `env` or `agent` with an error starts no agent: the run is offline.
            let offline = a.offline || env.agents_error().is_some();
            Run::Tui(Config { root, notes_dir, agent, agent_env: env, offline, notes_repo: notes_cfg, notes_off, user_config: config::config_path(), programs: Default::default() })
        }
    })
}

/// The notes of the run: its notes repo, the error that turned the notes off, and the notes folder.
/// `notes` with an error turns the notes off, with no other notes repo (PROFILE-14); `--notes DIR`
/// goes over both.
fn notes_of_run(run: &UserConfig, env: &config::AgentEnv, notes_set: bool, root: &Path, repo_notes: &Path) -> (Option<config::NotesRepo>, Option<String>, PathBuf) {
    let off = env.off.get("notes").cloned().filter(|_| !notes_set);
    let repo = run.notes_repo().cloned().filter(|_| !notes_set && off.is_none());
    let dir = match (&repo, &off) {
        (Some(n), _) => n.location(root),
        (None, Some(_)) => config::data_dir().join("notes-off"),
        (None, None) => repo_notes.to_path_buf(),
    };
    (repo, off, dir)
}

/// The agent environment of this run of the command `cmd`. zendo asks about the trust only in a
/// terminal (TRUST-2).
fn run_env(user: &UserConfig, dir: &Path, home: Option<&Path>, profile: Option<&str>, cmd: config::trust::Command) -> Result<config::AgentEnv> {
    use std::io::IsTerminal;
    let (stdin, mut err) = (std::io::stdin(), std::io::stderr());
    let mut input = stdin.lock();
    let terminal = (stdin.is_terminal() && err.is_terminal()).then_some(config::trust::Terminal { input: &mut input, out: &mut err });
    // TRUST-9: the trust belongs to the user of the run.
    let name = config::trust::user_name();
    let who = config::trust::Owner { config: &config::config_path(), locks: &zendo::atomic::user_locks(), home, user: name.as_deref() };
    config::trust::run_env(user, who, dir, profile, cmd, terminal).map_err(anyhow::Error::msg)
}

/// `zendo board watch --session N [--for ID] [--timeout S]`: the watch of the board (BOARD-20).
/// None for other arguments.
fn board_watch() -> Result<Option<i32>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [b, w, rest @ ..] = args.as_slice() else { return Ok(None) };
    if b != "board" || w != "watch" {
        return Ok(None);
    }
    let Some((session, for_id, timeout)) = zendo::board::watch::parse(rest) else {
        bail!("usage: zendo board watch --session N [--for ID] [--timeout SECONDS]");
    };
    let dir = zendo::board::default_dir().ok_or_else(|| anyhow::anyhow!("no folder for the board: zendo needs a full path in the variable HOME, or in ZENDO_BOARD_DIR when it is set"))?;
    let repo = zendo::board::repo_of(&std::env::current_dir()?);
    let watch = zendo::board::watch::Watch { journal: zendo::board::Journal::at(dir), repo, session, for_id, timeout, poll: std::time::Duration::from_millis(500) };
    Ok(Some(watch.run(&mut std::io::stdout().lock())?))
}

/// `zendo mcp --session N`: the MCP server of zendo session N (SESSIONS-21).
fn mcp_session() -> Option<usize> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.as_slice() {
        [m, s, n] if m == "mcp" && s == "--session" => zendo::board::ids::parse(n),
        _ => None,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Before anything else: the server only answers on stdin and stdout.
    if let Some(n) = mcp_session() {
        return Ok(zendo::mcp::serve(std::io::stdin().lock(), std::io::stdout().lock(), n)?);
    }
    if let Some(code) = board_watch()? {
        std::process::exit(code);
    }
    // TEA-1: the command is the only place where zendo and the tea demo meet.
    if std::env::args().nth(1).as_deref() == Some("tea-demo") { return zendo::tea_demo::run().await; }
    let cfg = match parse()? {
        Run::Tui(cfg) => cfg,
        Run::Setup(paths, agent, notes_repo) => std::process::exit(if doctor::setup(&paths, agent, notes_repo).await { 0 } else { 1 }),
        Run::Fonts(env) => std::process::exit(if doctor::setup_fonts(&env) { 0 } else { 1 }),
        Run::Notes(paths, agent, action) => std::process::exit(if doctor::notes(&paths, agent, &action).await { 0 } else { 1 }),
        Run::Init(paths, agent) => std::process::exit(if doctor::init(&paths, agent) { 0 } else { 1 }),
        Run::Doctor(paths, agent, flags) => std::process::exit(if doctor::doctor(&paths, agent, flags).await { 0 } else { 1 }),
        Run::Upgrade(force) => std::process::exit(if doctor::upgrade(force, zendo::setup::exe::build(), true).await { 0 } else { 1 }),
    };
    // The path of this binary, before an upgrade replaces it.
    let exe = zendo::setup::exe::exe();
    let (mut app, mut start) = open_app(cfg).await?;

    let term = ratatui::init();
    // FAIL-8: each way out of the loop, also a panic, gives the terminal back.
    let restore = zendo::runtime::terminal::Restore::arm();
    zendo::runtime::terminal::terminal_on();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    zendo::runtime::terminal::spawn_input(keys_tx.clone());

    let result = zendo::runtime::terminal::run(term, &mut app, &mut keys, &mut start).await;

    drop(restore);
    // A write that the exit gave up may still run: the last sync of the notes waits for the next
    // start, which reconciles the backup first (WRITE-7, S76-5, S76-7).
    if let Some(why) = &start.given_up {
        eprintln!("{}", zendo::runtime::exit::last_words(why, start.syncer.is_some()));
    } else if let Some(s) = start.syncer.take()
        && let Some(label) = s.finish().label() {
            eprintln!("zendo: {label}");
        }
    if let Some(words) = zendo::core::app::conflict::exit_words(&app) {
        eprintln!("zendo: {words}");
    }
    result?;
    if app.update.upgrade_now() {
        upgrade_and_restart(exe).await;
    }
    Ok(())
}

/// The first model with the notes repo and the update check, and what the runtime takes over.
/// The screen opens with no wait for the agent: its start is one of the first commands, and the
/// status bar shows when it does not answer (ZENDO-2, CORE-6, CORE-7).
async fn open_app(cfg: Config) -> Result<(App, zendo::runtime::terminal::Start)> {
    // Ask GitHub for a newer zendo; the answer arrives in the app as a message.
    let (update_tx, update_rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let _ = update_tx.send(doctor::update_available().await);
    });
    // The log of the agent starts new with each start of zendo.
    if !cfg.offline {
        let _ = std::fs::remove_file(zendo::setup::state::dir(&cfg.root).join("agent.log"));
    }
    // The notes repo: this folder, its location file, and the sync in the background.
    let syncer = match &cfg.notes_repo {
        Some(n) => match n.prepare(&cfg.root) {
            Ok(dir) => Some(zendo::setup::sync::Syncer::of_user(n.path.clone(), dir, &n.machine, Duration::from_secs(n.sync_seconds.max(1)))),
            Err(e) => {
                eprintln!("zendo: cannot use the notes repo {}: {e}", n.path.display());
                std::process::exit(1);
            }
        },
        None => None,
    };
    let old_notes = if cfg.notes_repo.is_some() && zendo::repo::is_repo(&cfg.root) {
        zendo::setup::sync::notes_in(&cfg.root.join("docs/notes")).len()
    } else {
        0
    };
    // The config is the one read before the screen (CORE-6): the files of the run over the config
    // (PROFILE-11, REPO-1).
    let user = zendo::setup::config::layers::load_run(&cfg.user_config, &cfg.agent_env.sources()).cfg;
    zendo::runtime::syntax_load::init(user.highlight.as_ref(), &cfg.user_config.with_file_name("syntaxes"));
    let connect = !cfg.offline;
    let fonts = (zendo::setup::fonts::search_dirs(), zendo::setup::fonts::recipe::path(), zendo::setup::fonts::recipe::current_terminal());
    // The message board between the sessions, in the folder of the user (ADR 0021).
    let board = zendo::board::default_dir().map(|dir| (dir, zendo::board::repo_of(&cfg.root)));
    let stats = zendo::setup::config::UserConfig::load().stats();
    let machine = machine(fonts, board, stats);
    let (mut app, first) = zendo::core::app::new::init(cfg, &user, machine, zendo::runtime::clock::now(), zendo::runtime::app_identity(), connect);
    let telemetry = zendo::telemetry::Telemetry::for_process(stats);
    let said = start_notices(app.key_help.problems().len(), &app.cfg.agent_env.problems, old_notes);
    // PROFILE-19: the strict settings with an error, in red, first.
    let off: Vec<String> = app.cfg.agent_env.off.values().cloned().chain(zendo::setup::config::held_notices()).collect();
    zendo::core::app::info::flash_red(&mut app, off);
    zendo::core::app::info::flash_each(&mut app, said);
    Ok((app, zendo::runtime::terminal::Start { first, update: Some(update_rx), telemetry: Some(telemetry), syncer, given_up: None, music: zendo::music::Output::System }))
}

/// What zendo says once at the start, a message for each problem: of the keys, of the agent
/// environment, and the notes outside the notes repo. zendo shows them one after another (ENV-7).
fn start_notices(keys: usize, env: &[String], old_notes: usize) -> Vec<String> {
    let keys = (keys > 0).then(|| format!("[keys] {keys} problem(s) · zendo doctor"));
    let notes = (old_notes > 0).then(|| format!("{old_notes} note(s) in docs/notes are not in your notes repo · zendo notes move"));
    keys.into_iter().chain(env.iter().cloned()).chain(notes).collect()
}

/// `U` in the app: upgrade, then start the new zendo in place of this one, with the same arguments.
async fn upgrade_and_restart(exe: Option<PathBuf>) {
    // The new version and an exit take the place of this process with no end of its runtime.
    zendo::runtime::lsp_client::end_all();
    if !doctor::upgrade(false, zendo::setup::exe::build(), false).await {
        std::process::exit(1);
    }
    if let Some(exe) = exe {
        // The new zendo asks in popups the questions that the upgrade skipped (CMD-31).
        let _ = zendo::setup::answers::mark_upgrade(&zendo::setup::config::data_dir());
        println!();
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let err = std::process::Command::new(&exe).args(std::env::args_os().skip(1)).exec();
            eprintln!("zendo: could not start the new version: {err}");
        }
    }
    println!("Start zendo again to use the new version.");
}

/// The machine of the program: its fonts, its board, whether it measures, and the folder of the
/// locks of its writes, where its start reads the keymap (WRITE-17, A3R-92).
fn machine(fonts: (Vec<PathBuf>, PathBuf, String), board: Option<(PathBuf, String)>, measured: bool) -> zendo::core::app::Machine {
    let codex = Some(zendo::setup::codex_trust::home(&std::env::vars().collect(), &PathBuf::from(std::env::var_os("HOME").unwrap_or_default())));
    let data = zendo::setup::config::data_dir();
    let (answers, after_upgrade) = (Some(data.join("answers.json")), zendo::setup::answers::take_upgrade_mark(&data));
    let ask_again = zendo::setup::answers::Answers::of_machine().retries();
    zendo::core::app::Machine { fonts, board, measured, locks: zendo::atomic::user_locks(), dev: zendo::setup::exe::dev_build(), release: zendo::setup::exe::release_build(), codex, answers, zendo: zendo::setup::exe::exe(), after_upgrade, ask_again, ..zendo::runtime::machine() }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
