//! What zendo reads and prepares before its screen: the command of the run, its folder, its agent
//! environment, its notes repo and its settings.
use super::args::{Args, HELP, read_args};
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, io, process};
use zendo::core::app::Config;
use zendo::core::shared::settings::Settings;
use zendo::keys::DEFAULT_KEYMAP;
use zendo::runtime::platform::syntax_load;
use zendo::setup::answers::Answers;
use zendo::setup::config::{self, UserConfig, layers};
use zendo::setup::doctor;
use zendo::setup::sync::{self, Syncer};
use zendo::{atomic, repo};

/// The command of the run, with what it needs.
pub(crate) enum Run {
    Tui(Config),
    Setup(doctor::Paths, Option<String>, Option<String>),
    /// `zendo setup fonts` (FONT-7).
    Fonts(config::AgentEnv),
    Notes(doctor::Paths, Option<String>, String),
    Init(doctor::Paths, Option<String>),
    Doctor(doctor::Paths, Option<String>, doctor::DoctorFlags),
    Upgrade(bool),
}

/// The notes of the run: its notes repo, the error that turned the notes off, and the notes folder.
type Notes = (Option<config::NotesRepo>, Option<String>, PathBuf);

/// The repository of `start`: the nearest git repository at or above it, within `limits`
/// (ZENDO-9). IF there is no such folder, THEN the home folder (a scratchpad), or `start` without
/// a home.
fn repo_root(start: &Path, home: Option<&Path>, limits: &repo::Limits) -> PathBuf {
    repo::root_within(start, limits)
        .unwrap_or_else(|| home.map_or_else(|| start.to_path_buf(), Path::to_path_buf))
}

/// The run of the command line, in the current folder.
pub(crate) fn parse() -> Result<Run> {
    let cwd = env::current_dir()?;
    let home = env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from);
    let root = repo_root(&cwd, home.as_deref(), &repo::Limits::from_env());
    let a = read_args()?;
    // Without a full path in HOME, the config and the data of zendo would be in the current
    // folder, where a repository can write them (TRUST-11).
    if !home.as_deref().is_some_and(Path::is_absolute) {
        bail!("zendo needs the variable HOME with the full path of your home folder");
    }
    config::move_old::move_old_settings();
    let repo_notes = if Path::new(&a.notes).is_absolute() {
        PathBuf::from(&a.notes)
    } else {
        root.join(&a.notes)
    };
    let user = UserConfig::load();
    incomplete(&a)?;
    let env = agent_env(&a, &user, &cwd, home.as_deref())?;
    // The settings of the run: the profile file, the repository file and the overrides files over
    // the config (PROFILE-11, REPO-1).
    config::layers::use_sources(env.sources());
    let run = UserConfig::load();
    // A settings file that a second zendo holds: the run has the text read before, or the defaults;
    // the trust question named the config already (A3R-23, A3R-32).
    config::untold_notices()
        .iter()
        .for_each(|n| eprintln!("zendo: {n}"));
    let notes = notes_of_run(&run, &env, a.notes_set, &root, &repo_notes);
    if let (Some(e), "notes") = (&notes.1, a.sub) {
        bail!("{e}");
    }
    leave_untrusted(&env)?;
    let agents_off = matches!(a.sub, "doctor" | "setup" | "notes")
        .then(|| doctor::agents_off_here(&env, a.sub == "doctor", &Answers::of_machine()))
        .flatten();
    let settings = config::layers::settings_file(&config::config_path(), a.profile.as_deref());
    let paths = doctor::Paths {
        root: root.clone(),
        notes_dir: notes.2.clone(),
        repo_notes,
        env: env.clone(),
        agents_off,
        settings,
        locks: atomic::user_locks(),
        answers: Answers::of_machine(),
    };
    Ok(run_of(a, paths, env, &run, root, notes))
}

/// The commands that need more than their name: `notes` needs an action, and `doctor --agent`
/// needs `--fix`.
fn incomplete(a: &Args) -> Result<()> {
    match a.sub {
        "notes" if a.action.is_empty() => bail!("zendo notes needs move or consolidate\n\n{HELP}"),
        "doctor" if a.with_agent && !a.fix => bail!("--agent needs --fix\n\n{HELP}"),
        _ => Ok(()),
    }
}

/// One agent environment for the whole run, after the question about the trust (TRUST-2); a
/// profile that is not there stops zendo (PROFILE-3). `zendo init` reads no `.envrc` and starts
/// no agent, so it needs no agent environment; it needs the profile of the run, for the choice of
/// a language server (LSP-12, PROFILE-23).
fn agent_env(
    a: &Args,
    user: &UserConfig,
    cwd: &Path,
    home: Option<&Path>,
) -> Result<config::AgentEnv> {
    Ok(match a.sub {
        "upgrade" | "keymap" => config::AgentEnv::default(),
        "init" => config::init_env(
            user,
            a.profile.as_deref(),
            cwd,
            home.unwrap_or(Path::new("/")),
            &config::config_path(),
            config::trust::user_name().as_deref(),
        ),
        sub => {
            let cmd = config::trust::Command {
                checks: matches!(sub, "doctor" | "setup"),
                saves: sub != "doctor" || a.fix,
            };
            run_env(user, cwd, home, a.profile.as_deref(), cmd)?
        }
    })
}

/// TRUST-6: without the trust, no program of the checks starts in the folder: an agent, npm and
/// npx take settings and programs from the folder where they start.
fn leave_untrusted(env: &config::AgentEnv) -> Result<()> {
    if env.untrusted.is_none() {
        return Ok(());
    }
    let dir = config::data_dir();
    fs::create_dir_all(&dir)
        .and_then(|()| env::set_current_dir(&dir))
        .map_err(|e| anyhow::anyhow!("cannot work in {}: {e}", dir.display()))
}

/// The run of the command `a.sub`, with the paths of the checks, the agent environment `env`, the
/// config `run` of the run, its repository `root` and its notes.
fn run_of(
    a: Args,
    paths: doctor::Paths,
    env: config::AgentEnv,
    run: &UserConfig,
    root: PathBuf,
    notes: Notes,
) -> Run {
    match a.sub {
        "setup" if a.fonts => Run::Fonts(env),
        "setup" => Run::Setup(paths, a.agent, a.notes_repo),
        "notes" => Run::Notes(paths, a.agent, a.action),
        "init" => Run::Init(paths, a.agent),
        "doctor" => {
            let flags = doctor::DoctorFlags {
                live: a.live,
                fix: a.fix,
                agent: a.with_agent,
            };
            Run::Doctor(paths, a.agent, flags)
        }
        "upgrade" => Run::Upgrade(a.live),
        "keymap" => {
            print!("{}", DEFAULT_KEYMAP);
            process::exit(0);
        }
        _ => {
            let (notes_repo, notes_off, notes_dir) = notes;
            let (agent, _) = config::resolve_agent(a.agent, run);
            // PROFILE-14: `env` or `agent` with an error starts no agent: the run is offline.
            let offline = a.offline || env.agents_error().is_some();
            Run::Tui(Config {
                root,
                notes_dir,
                agent,
                agent_env: env,
                offline,
                notes_repo,
                notes_off,
                user_config: config::config_path(),
                programs: Default::default(),
            })
        }
    }
}

/// The notes of the run. `notes` with an error turns the notes off, with no other notes repo
/// (PROFILE-14); `--notes DIR` goes over both.
fn notes_of_run(
    run: &UserConfig,
    env: &config::AgentEnv,
    notes_set: bool,
    root: &Path,
    repo_notes: &Path,
) -> Notes {
    let off = env.off.get("notes").cloned().filter(|_| !notes_set);
    let repo = run
        .notes_repo()
        .cloned()
        .filter(|_| !notes_set && off.is_none());
    let dir = match (&repo, &off) {
        (Some(n), _) => config::notes::location(&n.path, &n.machine, root),
        (None, Some(_)) => config::data_dir().join("notes-off"),
        (None, None) => repo_notes.to_path_buf(),
    };
    (repo, off, dir)
}

/// The agent environment of this run of the command `cmd`. zendo asks about the trust only in a
/// terminal (TRUST-2).
fn run_env(
    user: &UserConfig,
    dir: &Path,
    home: Option<&Path>,
    profile: Option<&str>,
    cmd: config::trust::Command,
) -> Result<config::AgentEnv> {
    use std::io::IsTerminal;
    let (stdin, mut err) = (io::stdin(), io::stderr());
    let mut input = stdin.lock();
    let terminal = (stdin.is_terminal() && err.is_terminal()).then_some(config::trust::Terminal {
        input: &mut input,
        out: &mut err,
    });
    // TRUST-9: the trust belongs to the user of the run.
    let name = config::trust::user_name();
    let who = config::trust::Owner {
        config: &config::config_path(),
        locks: &atomic::user_locks(),
        home,
        user: name.as_deref(),
    };
    config::trust::run_env(user, who, dir, profile, cmd, terminal).map_err(anyhow::Error::msg)
}

/// The notes repo `notes` of the run in the repository `root`: this folder, its location file, and
/// the sync in the background; with the number of the notes in `docs/notes` of the repository
/// that are not in it. A notes repo that zendo cannot use stops zendo.
pub(crate) fn notes_repo(
    notes: Option<&config::NotesRepo>,
    root: &Path,
) -> (Option<Syncer>, usize) {
    let syncer = notes.map(
        |n| match config::notes::prepare(&n.path, &n.machine, root) {
            Ok(dir) => {
                let every = Duration::from_secs(n.sync_seconds.max(1));
                Syncer::of_user(n.path.clone(), dir, &n.machine, every)
            }
            Err(e) => {
                eprintln!("zendo: cannot use the notes repo {}: {e}", n.path.display());
                process::exit(1);
            }
        },
    );
    let old_notes = if notes.is_some() && repo::is_repo(root) {
        sync::notes_in(&root.join("docs/notes")).len()
    } else {
        0
    };
    (syncer, old_notes)
}

/// The settings that the first model takes, whether the run measures, and what zendo says of the
/// settings at its start: in red, the strict settings of `env` with an error (PROFILE-19) and the
/// settings files that a second zendo held while the run read them (FAIL-6, A3R-23); then the
/// problems of the agent environment (ENV-7). The config is the one read before the screen
/// (CORE-6): the files of the run over the config `user_config`, with the sources of `env`
/// (PROFILE-11, REPO-1). The highlight of the code starts with it.
pub(crate) fn settings(
    user_config: &Path,
    env: &config::AgentEnv,
) -> (Settings, bool, Vec<String>, Vec<String>) {
    let user = layers::load_run(user_config, &env.sources()).cfg;
    syntax_load::init(
        user.highlight.as_ref(),
        &user_config.with_file_name("syntaxes"),
    );
    let settings = Settings {
        keep_files: layers::keep_files(&start_locks(), user_config, &env.sources()),
        ..config::settings_of(&user, &start_locks())
    };
    let stats = UserConfig::load().stats();
    let red = env.off.values().cloned().chain(config::held_notices());
    (settings, stats, red.collect(), env.problems.clone())
}

/// The folder of the locks under which the program reads the keymap file at its start: the folder
/// of the locks of its writes, so a write of a second zendo is met halfway (WRITE-17, A3R-92).
fn start_locks() -> PathBuf {
    atomic::user_locks()
}

#[cfg(test)]
#[path = "main_run_tests.rs"]
mod tests;
