use anyhow::{Result, bail};
use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, io, process};
use tokio::sync::{mpsc, oneshot};
use zendo::board::{Journal, watch};
use zendo::core::app;
use zendo::core::app::{Config, info, new, query};
use zendo::runtime::codenav::lsp_client;
use zendo::runtime::platform::{clock, exit};
use zendo::runtime::terminal;
use zendo::setup::answers::Answers;
use zendo::setup::config;
use zendo::setup::fonts::recipe;
use zendo::setup::{answers, codex_trust, doctor, exe, fonts, state};
use zendo::text::session_ids as ids;
use zendo::text::zendo_dir;
use zendo::{board, mcp, runtime, telemetry};

#[path = "main_args.rs"]
mod args;
#[path = "main_run.rs"]
mod run;
use run::Run;

/// The version of zendo: only the root reads it, and passes it to the runtime (ADR 0049).
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `zendo board watch --session N [--for ID] [--timeout S]`: the watch of the board (BOARD-20).
/// None for other arguments.
fn board_watch() -> Result<Option<i32>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [b, w, rest @ ..] = args.as_slice() else {
        return Ok(None);
    };
    if b != "board" || w != "watch" {
        return Ok(None);
    }
    let Some((session, for_id, timeout)) = watch::parse(rest) else {
        bail!("usage: zendo board watch --session N [--for ID] [--timeout SECONDS]");
    };
    let dir = board::default_dir().ok_or_else(|| anyhow::anyhow!("no folder for the board: zendo needs a full path in the variable HOME, or in ZENDO_BOARD_DIR when it is set"))?;
    let repo = board::repo_of(&env::current_dir()?);
    let watch = watch::Watch {
        journal: Journal::at(dir),
        repo,
        session,
        for_id,
        timeout,
        poll: Duration::from_millis(500),
    };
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
        let (input, output) = (io::stdin().lock(), io::stdout().lock());
        return Ok(mcp::serve(input, output, n, VERSION)?);
    }
    if let Some(code) = board_watch()? {
        process::exit(code);
    }
    // TEA-1: the command is the only place where zendo and the tea demo meet.
    if env::args().nth(1).as_deref() == Some("tea-demo") {
        return zendo_tea_demo::run().await;
    }
    let cfg = match run::parse()? {
        Run::Tui(cfg) => cfg,
        Run::Setup(paths, agent, notes_repo) => {
            process::exit(if doctor::setup(&paths, agent, notes_repo).await {
                0
            } else {
                1
            })
        }
        Run::Fonts(env) => process::exit(if doctor::setup_fonts(&env) { 0 } else { 1 }),
        Run::Notes(paths, agent, action) => {
            process::exit(if doctor::notes(&paths, agent, &action).await {
                0
            } else {
                1
            })
        }
        Run::Init(paths, agent) => process::exit(if doctor::init(&paths, agent) { 0 } else { 1 }),
        Run::Doctor(paths, agent, flags) => {
            process::exit(if doctor::doctor(&paths, agent, flags).await {
                0
            } else {
                1
            })
        }
        Run::Upgrade(force) => {
            process::exit(if doctor::upgrade(force, doctor::build(), true).await {
                0
            } else {
                1
            })
        }
    };
    // The path of this binary, before an upgrade replaces it.
    let exe = exe::exe();
    // FAIL-11: a panic adds its report to a file of zendo in the repository.
    terminal::Restore::reports_in(state::panic_log(&cfg.root), state::add_report, VERSION);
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
        && let Some(label) = s.finish().label()
    {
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
async fn open_app(cfg: Config) -> Result<(runtime::Engine, terminal::Start)> {
    // Ask GitHub for a newer zendo; the answer arrives in the app as a message.
    let (update_tx, update_rx) = oneshot::channel();
    tokio::spawn(async move {
        let _ = update_tx.send(doctor::update_available().await);
    });
    // The log of the agent starts new with each start of zendo.
    if !cfg.offline {
        let _ = fs::remove_file(zendo_dir::dir(&cfg.root).join("agent.log"));
    }
    let (syncer, old_notes) = run::notes_repo(cfg.notes_repo.as_ref(), &cfg.root);
    let (settings, stats, red, problems) = run::settings(&cfg.user_config, &cfg.agent_env);
    let connect = !cfg.offline;
    let fonts = (
        fonts::search_dirs(),
        recipe::path(),
        recipe::current_terminal(),
    );
    // The message board between the sessions, in the folder of the user (ADR 0021).
    let board = board::default_dir().map(|dir| (dir, board::repo_of(&cfg.root)));
    let machine = machine(fonts, board, stats);
    let (mut app, first) = new::init(
        cfg,
        &settings,
        machine,
        clock::now(),
        runtime::terminal::app_identity(),
        connect,
    );
    let telemetry = telemetry::Telemetry::for_process(stats).version(VERSION);
    let said = start_notices(query::key_problems(&app), &problems, old_notes);
    // PROFILE-19: the strict settings with an error, in red, first.
    info::flash_red(&mut app, red);
    info::flash_each(&mut app, said);
    // The loop runs the app through the engine, which owns the model (ADR 0028).
    Ok((
        runtime::Engine::new(app),
        terminal::Start {
            first,
            update: Some(update_rx),
            telemetry: Some(telemetry),
            version: VERSION,
            syncer,
            ..Default::default()
        },
    ))
}

/// What zendo says once at the start, a message for each problem: of the keys, of the agent
/// environment, and the notes outside the notes repo. zendo shows them one after another (ENV-7).
fn start_notices(keys: usize, env: &[String], old_notes: usize) -> Vec<String> {
    let keys = (keys > 0).then(|| format!("[keys] {keys} problem(s) · zendo doctor"));
    let notes = (old_notes > 0).then(|| {
        format!("{old_notes} note(s) in docs/notes are not in your notes repo · zendo notes move")
    });
    keys.into_iter()
        .chain(env.iter().cloned())
        .chain(notes)
        .collect()
}

/// `U` in the app: upgrade, then start the new zendo in place of this one, with the same arguments.
async fn upgrade_and_restart(exe: Option<PathBuf>) {
    // The new version and an exit take the place of this process with no end of its runtime.
    lsp_client::end_all();
    if !doctor::upgrade(false, doctor::build(), false).await {
        process::exit(1);
    }
    if let Some(exe) = exe {
        // The new zendo asks in popups the questions that the upgrade skipped (CMD-31).
        let _ = answers::mark_upgrade(&config::data_dir());
        println!();
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let err = process::Command::new(&exe)
                .args(env::args_os().skip(1))
                .exec();
            eprintln!("zendo: could not start the new version: {err}");
        }
    }
    println!("Start zendo again to use the new version.");
}

/// The machine of the program: the version of its help, its fonts, its board, and whether it
/// measures.
fn machine(
    fonts: (Vec<PathBuf>, PathBuf, String),
    board: Option<(PathBuf, String)>,
    measured: bool,
) -> app::Machine {
    let codex = Some(codex_trust::home(
        &env::vars().collect(),
        &PathBuf::from(env::var_os("HOME").unwrap_or_default()),
    ));
    let data = config::data_dir();
    let (answers, after_upgrade) = (
        Some(data.join("answers.json")),
        answers::take_upgrade_mark(&data),
    );
    let ask_again = Answers::of_machine().retries();
    app::Machine {
        version: doctor::help_version(),
        fonts,
        board,
        measured,
        dev: doctor::dev_build(),
        release: doctor::release_build(),
        codex,
        answers,
        zendo: exe::exe(),
        after_upgrade,
        ask_again,
        ..runtime::terminal::machine()
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
