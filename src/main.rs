use anyhow::{Context, Result, bail};
use zendo::app::{App, Config};
use zendo::setup::config::{self, UserConfig};
use zendo::setup::doctor;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc;

const HELP: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/help.txt"));

enum Run {
    Tui(Config),
    Setup(doctor::Paths, Option<String>, Option<String>),
    /// `zendo setup fonts` (FONT-7).
    Fonts,
    Notes(doctor::Paths, Option<String>, String),
    Init(doctor::Paths, Option<String>),
    Doctor(doctor::Paths, Option<String>, doctor::DoctorFlags),
    Upgrade(bool),
}

/// The nearest folder at or above `start` with `.git`. IF there is no such
/// folder, THEN the home folder (a scratchpad), or `start` without a home.
fn repo_root(start: &Path, home: Option<&Path>) -> PathBuf {
    let mut p = start.to_path_buf();
    loop {
        if p.join(".git").exists() {
            return p;
        }
        if !p.pop() {
            return home.map_or_else(|| start.to_path_buf(), Path::to_path_buf);
        }
    }
}

/// The command line.
#[derive(Default)]
struct Args {
    sub: &'static str,
    notes: String,
    notes_set: bool,
    agent: Option<String>,
    live: bool,
    fix: bool,
    with_agent: bool,
    offline: bool,
    notes_repo: Option<String>,
    action: String,
    fonts: bool,
}

fn read_args() -> Result<Args> {
    let mut o = Args { notes: std::env::var("ZENDO_NOTES").unwrap_or_else(|_| "docs/notes".into()), notes_set: std::env::var("ZENDO_NOTES").is_ok(), ..Default::default() };
    let mut args = std::env::args().skip(1).peekable();
    if let Some(first) = args.peek() {
        o.sub = match first.as_str() {
            "setup" => "setup",
            "init" => "init",
            "doctor" => "doctor",
            "upgrade" => "upgrade",
            "keymap" => "keymap",
            "notes" => "notes",
            _ => "",
        };
        if !o.sub.is_empty() {
            args.next();
        }
    }
    let sub = o.sub;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--live" if sub == "doctor" => o.live = true,
            "--fix" if sub == "doctor" => o.fix = true,
            "--agent" if sub == "doctor" => o.with_agent = true,
            "--force" if sub == "upgrade" => o.live = true,
            "--offline" if sub.is_empty() => o.offline = true,
            "-V" | "--version" | "version" => {
                println!("{}", doctor::version_line());
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            "--notes" => {
                o.notes = args.next().context("--notes needs a folder")?;
                o.notes_set = true;
            }
            "fonts" if sub == "setup" && !o.fonts => o.fonts = true,
            "--notes-repo" if sub == "setup" => o.notes_repo = Some(args.next().context("--notes-repo needs a folder or a git URL")?),
            "move" | "consolidate" if sub == "notes" && o.action.is_empty() => o.action = a.clone(),
            "--agent-cmd" => o.agent = Some(args.next().context("--agent-cmd needs a command")?),
            "--agent" => bail!("`--agent CMD` is now `--agent-cmd CMD`\n\n{HELP}"),
            "--mock" => o.agent = Some(mock_agent()?),
            other => bail!("unknown argument: {other}\n\n{HELP}"),
        }
    }
    Ok(o)
}

/// The mock agent next to this binary.
fn mock_agent() -> Result<String> {
    let exe = std::env::current_exe()?;
    let mock = exe.with_file_name(format!("zendo-mock-agent{}", std::env::consts::EXE_SUFFIX));
    if !mock.exists() {
        bail!("mock agent not found next to zendo: {}", mock.display());
    }
    Ok(config::quote(&mock))
}

fn parse() -> Result<Run> {
    let cwd = std::env::current_dir()?;
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let root = repo_root(&cwd, home.as_deref());
    for (old, new) in config::move_old_folders(&root) {
        eprintln!("zendo: moved {} to {}", old.display(), new.display());
    }
    let a = read_args()?;
    let repo_notes = if Path::new(&a.notes).is_absolute() { PathBuf::from(&a.notes) } else { root.join(&a.notes) };
    let user = UserConfig::load();
    let notes_cfg = user.notes.clone().filter(|_| !a.notes_set);
    let notes_dir = match &notes_cfg {
        Some(n) => n.location(&root),
        None => repo_notes.clone(),
    };
    let paths = doctor::Paths { root: root.clone(), notes_dir: notes_dir.clone(), repo_notes };
    Ok(match a.sub {
        "setup" if a.fonts => Run::Fonts,
        "setup" => Run::Setup(paths, a.agent, a.notes_repo),
        "notes" if a.action.is_empty() => bail!("zendo notes needs move or consolidate\n\n{HELP}"),
        "notes" => Run::Notes(paths, a.agent, a.action),
        "init" => Run::Init(paths, a.agent),
        "doctor" if a.with_agent && !a.fix => bail!("--agent needs --fix\n\n{HELP}"),
        "doctor" => Run::Doctor(paths, a.agent, doctor::DoctorFlags { live: a.live, fix: a.fix, agent: a.with_agent }),
        "upgrade" => Run::Upgrade(a.live),
        "keymap" => {
            print!("{}", zendo::keys::DEFAULT_KEYMAP);
            std::process::exit(0);
        }
        _ => {
            let (agent, _) = config::resolve_agent(a.agent, &user);
            Run::Tui(Config { root, notes_dir, agent, agent_env: config::agent_env(&user), offline: a.offline, notes_repo: notes_cfg, user_config: config::config_path() })
        }
    })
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
    let dir = zendo::board::default_dir().ok_or_else(|| anyhow::anyhow!("no home folder for the board"))?;
    let repo = zendo::board::repo_of(&std::env::current_dir()?);
    let watch = zendo::board::watch::Watch { journal: zendo::board::Journal::at(dir), repo, session, for_id, timeout, poll: std::time::Duration::from_millis(500) };
    Ok(Some(watch.run(&mut std::io::stdout().lock())?))
}

/// `zendo mcp --session N`: the MCP server of zendo session N (SESSIONS-21).
fn mcp_session() -> Option<usize> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.as_slice() {
        [m, s, n] if m == "mcp" && s == "--session" => n.parse().ok(),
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
        Run::Fonts => std::process::exit(if doctor::setup_fonts() { 0 } else { 1 }),
        Run::Notes(paths, agent, action) => std::process::exit(if doctor::notes(&paths, agent, &action).await { 0 } else { 1 }),
        Run::Init(paths, agent) => std::process::exit(if doctor::init(&paths, agent) { 0 } else { 1 }),
        Run::Doctor(paths, agent, flags) => std::process::exit(if doctor::doctor(&paths, agent, flags).await { 0 } else { 1 }),
        Run::Upgrade(force) => std::process::exit(if doctor::upgrade(force).await { 0 } else { 1 }),
    };
    // The path of this binary, before an upgrade replaces it.
    let exe = std::env::current_exe().ok();
    let (mut app, mut start) = open_app(cfg).await?;
    // The message board between the sessions, in the folder of the user (ADR 0021).
    if let Some(dir) = zendo::board::default_dir() {
        app.board = zendo::app::BoardLink::open(dir, zendo::board::repo_of(&app.cfg.root));
    }

    let mut term = ratatui::init();
    zendo::tui::terminal_on();
    // The terminal told its keyboard protocol when its modes went on.
    app.keys.legacy = !zendo::tui::kitty();
    let (keys_tx, mut keys) = mpsc::unbounded_channel();
    zendo::tui::spawn_input(keys_tx.clone());

    let result = zendo::tui::run(&mut term, &mut app, &mut keys, &mut start).await;

    zendo::tui::terminal_off();
    ratatui::restore();
    if let Some(s) = start.syncer.take()
        && let Some(label) = s.finish().label() {
            eprintln!("zendo: {label}");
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
async fn open_app(cfg: Config) -> Result<(App, zendo::tui::Start)> {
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
    let old_notes = if cfg.notes_repo.is_some() && cfg.root.join(".git").exists() {
        zendo::setup::sync::notes_in(&cfg.root.join("docs/notes")).len()
    } else {
        0
    };
    // The config is the one read before the screen (CORE-6).
    let user = zendo::setup::config::UserConfig::load_from(&cfg.user_config);
    zendo::text::highlight::init(user.highlight.as_ref());
    let connect = !cfg.offline;
    let (mut app, first) = App::init(cfg, &user, zendo::runtime::clock::now(), connect);
    app.machine = zendo::runtime::machine();
    let fonts = (zendo::setup::fonts::search_dirs(), zendo::setup::fonts::recipe::path(), zendo::setup::fonts::recipe::current_terminal());
    app.font_tip.place(fonts.0, fonts.1, fonts.2);
    let stats = zendo::setup::config::UserConfig::load().stats();
    let telemetry = zendo::telemetry::Telemetry::for_process(stats);
    app.responsiveness = zendo::responsiveness::Responsiveness::for_process(stats);
    if !app.key_help.problems().is_empty() {
        app.flash(format!("[keys] {} problem(s) · zendo doctor", app.key_help.problems().len()));
    }
    if old_notes > 0 {
        app.flash(format!("{old_notes} note(s) in docs/notes are not in your notes repo · zendo notes move"));
    }
    Ok((app, zendo::tui::Start { first, update: Some(update_rx), telemetry: Some(telemetry), syncer }))
}

/// `U` in the app: upgrade, then start the new zendo in place of this one, with the same arguments.
async fn upgrade_and_restart(exe: Option<PathBuf>) {
    if !doctor::upgrade(false).await {
        std::process::exit(1);
    }
    if let Some(exe) = exe {
        let exe = PathBuf::from(exe.to_string_lossy().trim_end_matches(" (deleted)").to_string());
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

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
