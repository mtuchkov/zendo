use anyhow::{Result, bail};
use zendo::core::app::{App, Config, info, new, query};
use zendo::setup::config::{UserConfig, layers, self};
use zendo::text::zendo_dir;
use zendo::setup::{answers, codex_trust, doctor, exe, fonts, state, sync};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use std::{env, fs, io, process};
use zendo::{atomic, board, mcp, repo, runtime, tea_demo, telemetry};
use zendo::board::{Journal, watch};
use zendo::text::session_ids as ids;
use zendo::core::app;
use zendo::keys::DEFAULT_KEYMAP;
use zendo::runtime::{clock, exit, lsp_client, syntax_load, terminal};
use zendo::setup::answers::Answers;
use zendo::setup::fonts::recipe;
use zendo::setup::sync::Syncer;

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
fn repo_root(start: &Path, home: Option<&Path>, limits: &repo::Limits) -> PathBuf {
    repo::root_within(start, limits).unwrap_or_else(|| home.map_or_else(|| start.to_path_buf(), Path::to_path_buf))
}

fn parse() -> Result<Run> {
    let cwd = env::current_dir()?;
    let home = env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let root = repo_root(&cwd, home.as_deref(), &repo::Limits::from_env());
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
        fs::create_dir_all(&dir).and_then(|()| env::set_current_dir(&dir)).map_err(|e| anyhow::anyhow!("cannot work in {}: {e}", dir.display()))?;
    }
    let agents_off = matches!(a.sub, "doctor" | "setup" | "notes").then(|| doctor::agents_off_here(&env, a.sub == "doctor", &Answers::of_machine())).flatten();
    let settings = config::layers::settings_file(&config::config_path(), a.profile.as_deref());
    let paths = doctor::Paths { root: root.clone(), notes_dir: notes_dir.clone(), repo_notes, env: env.clone(), agents_off, settings, locks: atomic::user_locks(), answers: Answers::of_machine() };
    Ok(match a.sub {
        "setup" if a.fonts => Run::Fonts(env),
        "setup" => Run::Setup(paths, a.agent, a.notes_repo),
        "notes" => Run::Notes(paths, a.agent, a.action),
        "init" => Run::Init(paths, a.agent),
        "doctor" => Run::Doctor(paths, a.agent, doctor::DoctorFlags { live: a.live, fix: a.fix, agent: a.with_agent }),
        "upgrade" => Run::Upgrade(a.live),
        "keymap" => {
            print!("{}", DEFAULT_KEYMAP);
            process::exit(0);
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
        (Some(n), _) => config::notes::location(&n.path, &n.machine, root),
        (None, Some(_)) => config::data_dir().join("notes-off"),
        (None, None) => repo_notes.to_path_buf(),
    };
    (repo, off, dir)
}

/// The agent environment of this run of the command `cmd`. zendo asks about the trust only in a
/// terminal (TRUST-2).
fn run_env(user: &UserConfig, dir: &Path, home: Option<&Path>, profile: Option<&str>, cmd: config::trust::Command) -> Result<config::AgentEnv> {
    use std::io::IsTerminal;
    let (stdin, mut err) = (io::stdin(), io::stderr());
    let mut input = stdin.lock();
    let terminal = (stdin.is_terminal() && err.is_terminal()).then_some(config::trust::Terminal { input: &mut input, out: &mut err });
    // TRUST-9: the trust belongs to the user of the run.
    let name = config::trust::user_name();
    let who = config::trust::Owner { config: &config::config_path(), locks: &atomic::user_locks(), home, user: name.as_deref() };
    config::trust::run_env(user, who, dir, profile, cmd, terminal).map_err(anyhow::Error::msg)
}

/// `zendo board watch --session N [--for ID] [--timeout S]`: the watch of the board (BOARD-20).
/// None for other arguments.
fn board_watch() -> Result<Option<i32>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [b, w, rest @ ..] = args.as_slice() else { return Ok(None) };
    if b != "board" || w != "watch" {
        return Ok(None);
    }
    let Some((session, for_id, timeout)) = watch::parse(rest) else {
        bail!("usage: zendo board watch --session N [--for ID] [--timeout SECONDS]");
    };
    let dir = board::default_dir().ok_or_else(|| anyhow::anyhow!("no folder for the board: zendo needs a full path in the variable HOME, or in ZENDO_BOARD_DIR when it is set"))?;
    let repo = board::repo_of(&env::current_dir()?);
    let watch = watch::Watch { journal: Journal::at(dir), repo, session, for_id, timeout, poll: Duration::from_millis(500) };
    Ok(Some(watch.run(&mut io::stdout().lock())?))
}

/// `zendo mcp --session N`: the MCP server of zendo session N (SESSIONS-21).
fn mcp_session() -> Option<usize> {
    let a: Vec<String> = env::args().skip(1).collect();
    match a.as_slice() {
        [m, s, n] if m == "mcp" && s == "--session" => ids::parse(n),
        _ => None,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // FAIL-9: a panic of any thread ends zendo, in each command of zendo, from its first step.
    terminal::Restore::ends_by_panic();
    // Before anything else: the server only answers on stdin and stdout.
    if let Some(n) = mcp_session() {
        return Ok(mcp::serve(io::stdin().lock(), io::stdout().lock(), n)?);
    }
    if let Some(code) = board_watch()? {
        process::exit(code);
    }
    // TEA-1: the command is the only place where zendo and the tea demo meet.
    if env::args().nth(1).as_deref() == Some("tea-demo") { return tea_demo::run().await; }
    let cfg = match parse()? {
        Run::Tui(cfg) => cfg,
        Run::Setup(paths, agent, notes_repo) => process::exit(if doctor::setup(&paths, agent, notes_repo).await { 0 } else { 1 }),
        Run::Fonts(env) => process::exit(if doctor::setup_fonts(&env) { 0 } else { 1 }),
        Run::Notes(paths, agent, action) => process::exit(if doctor::notes(&paths, agent, &action).await { 0 } else { 1 }),
        Run::Init(paths, agent) => process::exit(if doctor::init(&paths, agent) { 0 } else { 1 }),
        Run::Doctor(paths, agent, flags) => process::exit(if doctor::doctor(&paths, agent, flags).await { 0 } else { 1 }),
        Run::Upgrade(force) => process::exit(if doctor::upgrade(force, exe::build(), true).await { 0 } else { 1 }),
    };
    // The path of this binary, before an upgrade replaces it.
    let exe = exe::exe();
    // FAIL-11: a panic adds its report to a file of zendo in the repository.
    terminal::Restore::reports_in(state::panic_log(&cfg.root), state::add_report);
    let (mut app, mut start) = open_app(cfg).await?;

    let term = ratatui::init();
    // FAIL-8: each way out of the loop, also a panic, gives the terminal back.
    let restore = terminal::Restore::arm();
    terminal::terminal_on();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    terminal::spawn_input(keys_tx.clone());

    let result = terminal::run(term, &mut app, &mut keys, &mut start).await;

    drop(restore);
    // A write that the exit gave up may still run: the last sync of the notes waits for the next
    // start, which reconciles the backup first (WRITE-7, S76-5, S76-7).
    if let Some(why) = &start.given_up {
        eprintln!("{}", exit::last_words(why, start.syncer.is_some()));
    } else if let Some(s) = start.syncer.take()
        && let Some(label) = s.finish().label() {
            eprintln!("zendo: {label}");
        }
    if let Some(words) = query::exit_words(&app) {
        eprintln!("zendo: {words}");
    }
    // FAIL-13: a panic of another thread ends zendo now: the status is not the one of a success.
    terminal::Restore::wait_for_the_end();
    result?;
    if query::upgrades(&app) {
        upgrade_and_restart(exe).await;
    }
    Ok(())
}

/// The first model with the notes repo and the update check, and what the runtime takes over.
/// The screen opens with no wait for the agent: its start is one of the first commands, and the
/// status bar shows when it does not answer (ZENDO-2, CORE-6, CORE-7).
async fn open_app(cfg: Config) -> Result<(App, terminal::Start)> {
    // Ask GitHub for a newer zendo; the answer arrives in the app as a message.
    let (update_tx, update_rx) = oneshot::channel();
    tokio::spawn(async move {
        let _ = update_tx.send(doctor::update_available().await);
    });
    // The log of the agent starts new with each start of zendo.
    if !cfg.offline {
        let _ = fs::remove_file(zendo_dir::dir(&cfg.root).join("agent.log"));
    }
    // The notes repo: this folder, its location file, and the sync in the background.
    let syncer = match &cfg.notes_repo {
        Some(n) => match config::notes::prepare(&n.path, &n.machine, &cfg.root) {
            Ok(dir) => Some(Syncer::of_user(n.path.clone(), dir, &n.machine, Duration::from_secs(n.sync_seconds.max(1)))),
            Err(e) => {
                eprintln!("zendo: cannot use the notes repo {}: {e}", n.path.display());
                process::exit(1);
            }
        },
        None => None,
    };
    let old_notes = if cfg.notes_repo.is_some() && repo::is_repo(&cfg.root) {
        sync::notes_in(&cfg.root.join("docs/notes")).len()
    } else {
        0
    };
    // The config is the one read before the screen (CORE-6): the files of the run over the config
    // (PROFILE-11, REPO-1).
    let user = layers::load_run(&cfg.user_config, &cfg.agent_env.sources()).cfg;
    syntax_load::init(user.highlight.as_ref(), &cfg.user_config.with_file_name("syntaxes"));
    let connect = !cfg.offline;
    let fonts = (fonts::search_dirs(), recipe::path(), recipe::current_terminal());
    // The message board between the sessions, in the folder of the user (ADR 0021).
    let board = board::default_dir().map(|dir| (dir, board::repo_of(&cfg.root)));
    let stats = UserConfig::load().stats();
    let machine = machine(fonts, board, stats);
    let (mut app, first) = new::init(cfg, &config::settings_of(&user, &start_locks()), machine, clock::now(), runtime::app_identity(), connect);
    let telemetry = telemetry::Telemetry::for_process(stats);
    let said = start_notices(query::key_problems(&app), &query::cfg(&app).agent_env.problems, old_notes);
    // PROFILE-19: the strict settings with an error, in red, first.
    let off: Vec<String> = query::cfg(&app).agent_env.off.values().cloned().chain(config::held_notices()).collect();
    info::flash_red(&mut app, off);
    info::flash_each(&mut app, said);
    Ok((app, terminal::Start { first, update: Some(update_rx), telemetry: Some(telemetry), syncer, ..Default::default() }))
}

/// The folder of the locks under which the program reads the keymap file at its start: the folder
/// of the locks of its writes, so a write of a second zendo is met halfway (WRITE-17, A3R-92).
fn start_locks() -> PathBuf {
    atomic::user_locks()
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
    lsp_client::end_all();
    if !doctor::upgrade(false, exe::build(), false).await {
        process::exit(1);
    }
    if let Some(exe) = exe {
        // The new zendo asks in popups the questions that the upgrade skipped (CMD-31).
        let _ = answers::mark_upgrade(&config::data_dir());
        println!();
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let err = process::Command::new(&exe).args(env::args_os().skip(1)).exec();
            eprintln!("zendo: could not start the new version: {err}");
        }
    }
    println!("Start zendo again to use the new version.");
}

/// The machine of the program: its fonts, its board, and whether it measures.
fn machine(fonts: (Vec<PathBuf>, PathBuf, String), board: Option<(PathBuf, String)>, measured: bool) -> app::Machine {
    let codex = Some(codex_trust::home(&env::vars().collect(), &PathBuf::from(env::var_os("HOME").unwrap_or_default())));
    let data = config::data_dir();
    let (answers, after_upgrade) = (Some(data.join("answers.json")), answers::take_upgrade_mark(&data));
    let ask_again = Answers::of_machine().retries();
    app::Machine { fonts, board, measured, dev: exe::dev_build(), release: exe::release_build(), codex, answers, zendo: exe::exe(), after_upgrade, ask_again, ..runtime::machine() }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
