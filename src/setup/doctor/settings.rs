//! The settings that `zendo setup` and `zendo doctor --fix` read, change and save: the agent and
//! its adapter, the notes repo, and the file that they write (PROFILE-17, CMD-19, REPO-13).

use super::setup::{name_winners, settings_of, use_notes_repo};
use super::{Out, Path, Paths, UserConfig, config};

/// The agent of setup: a profile (claude, codex) from `--agent` or the settings `cfg`, else
/// claude, whose adapter setup installs; none for a command of the user from `--agent`. And the
/// value of `agent` that setup saves: that command, the id of a profile other than claude, or none.
pub(super) fn agent_of(
    cfg: &UserConfig,
    flag: Option<&str>,
) -> (Option<&'static config::Profile>, Option<String>) {
    if let Some(custom) = flag.filter(|f| config::Profile::by_id(f).is_none()) {
        return (None, Some(custom.to_string()));
    }
    let profile = flag
        .and_then(config::Profile::by_id)
        .or_else(|| cfg.agent.as_deref().and_then(config::Profile::by_id))
        .unwrap_or(&config::CLAUDE);
    (
        Some(profile),
        (profile.kind != config::Kind::Claude).then(|| profile.id.to_string()),
    )
}

/// The adapter that setup installs: the one of `--agent`, else of the agent of the run, from every
/// layer, as the checks after it see it (PROFILE-11, CMD-15). And the value of `agent` that setup
/// saves into the settings `own` of the file that it writes: the one of `--agent`, else the value
/// that the file has (REPO-13).
pub(super) fn agent_plan(
    paths: &Paths,
    config: &Path,
    own: &UserConfig,
    flag: Option<&str>,
) -> (Option<&'static config::Profile>, Option<String>) {
    let profile = agent_of(&settings_of(paths, config), flag).0;
    (
        profile,
        if flag.is_some() {
            agent_of(own, flag).1
        } else {
            own.agent.clone()
        },
    )
}

/// The settings that setup decides on and changes: those of the file that it writes, the config
/// or the profile file over the config, without the layers after it, which setup never writes
/// (PROFILE-17, REPO-13).
pub(super) fn start_settings(paths: &Paths, config: &Path) -> UserConfig {
    config::layers::own_in(&paths.locks, config, &paths.settings).cfg
}

/// Save the settings that setup or `zendo doctor --fix` changed from `before` to `after` into the
/// file of `paths`, the config or the profile file, never the repository file or an overrides file;
/// only their lines change (PROFILE-17, CMD-19, REPO-13). Then name each of them that a later layer
/// sets (REPO-12). False when the save fails, which is named.
pub(super) fn save_settings(
    paths: &Paths,
    config: &Path,
    (before, after): (&UserConfig, &UserConfig),
    o: &mut Out,
) -> bool {
    if let Err(e) = config::layers::save_into(&paths.locks, &paths.settings, before, after) {
        o.fail("config", e);
        return false;
    }
    name_winners(paths, config, (before, after), o);
    true
}

/// `--notes-repo`: turn the notes repo on or off; off is `notes = false` in a profile file, which
/// goes over the notes repo of the config (PROFILE-17, PROFILE-22). `Some(true)` when it was turned
/// on now; `None` on an error.
pub(super) fn set_notes_repo(
    cfg: &mut UserConfig,
    spec: Option<&str>,
    profile: bool,
    o: &mut Out,
) -> Option<bool> {
    match spec {
        None => Some(false),
        Some("off") => {
            cfg.notes = profile.then_some(config::Notes::Off);
            o.ok("notes repo", "off: notes stay in each repository");
            Some(false)
        }
        Some(spec) => match use_notes_repo(spec, cfg.notes_repo()) {
            Ok(n) => {
                o.ok(
                    "notes repo",
                    format!("{} · this machine: {}", n.path.display(), n.machine),
                );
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
