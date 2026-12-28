//! The settings of the run in the app (docs/zendo/run-settings.md): the root gives them the width
//! keys, the quit key and the keys of the question at the quit as their messages, sends what an
//! answer keeps to the runtime, and quits when they say so (COMP-3, COMP-5, KEEP-1 to KEEP-11).
use super::{App, Cmd, Commands, KeyCode, KeyEvent, Pass};
use crate::core::app::{info, input};
use crate::core::machine::run_settings::{Answer, Msg, Out, Shown};
use crate::text::code;

/// A message of the settings of the run: the status bar says what they tell, a keep goes to the
/// runtime with the config and the layers of the run, and the quit goes on when they say so.
pub(in crate::core) fn run_msg(app: &mut App, cmds: &mut Commands, msg: Msg) {
    for out in app.run_settings.update(msg) {
        match out {
            Out::Tell(words) => info::flash(app, words),
            Out::Keep(keep) => cmds.push(Cmd::KeepSettings {
                config: app.cfg.user_config.clone(),
                layers: app.cfg.agent_env.sources(),
                keep,
            }),
            Out::Quit => input::quit(app, cmds),
        }
    }
}

/// The quit of the user: first the question whether to keep the settings that the run changed,
/// with the answer project only in a main checkout (KEEP-2, KEEP-3).
pub(in crate::core) fn quit_key(app: &mut App, cmds: &mut Commands) {
    let project = app.cfg.agent_env.repo.is_some();
    run_msg(app, cmds, Msg::Quit { project });
}

/// `alt-=` and `alt--`: the code column on a code file, else the text column, `by` chars wider
/// for this run only (PANES-22, KEEP-1).
pub(in crate::core) fn change_width(app: &mut App, cmds: &mut Commands, by: i16) {
    let code = info::active_doc(app, Pass::Front).is_some_and(|path| code::is_code(path));
    run_msg(app, cmds, Msg::Wider { code, by });
}

/// A key while the question is open: the actions of the pane `question` move, mark and answer,
/// and `esc` goes back to zendo (KEEP-5, KEEP-11, KEYMAP-5); the other keys do nothing.
pub(in crate::core) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let msg = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Up) => Some(Msg::Up),
        Some(QuestionAct::Down) => Some(Msg::Down),
        Some(QuestionAct::Toggle) => Some(Msg::Toggle),
        Some(QuestionAct::Permanent) => Some(Msg::Answer(Answer::Project)),
        Some(QuestionAct::Profile) => Some(Msg::Answer(Answer::Profile)),
        Some(QuestionAct::No) => Some(Msg::Answer(Answer::Nowhere)),
        _ => (k.code == KeyCode::Esc).then_some(Msg::Back),
    };
    if let Some(msg) = msg {
        run_msg(app, cmds, msg);
    }
}

/// The question that shows, for the screen and the tests (VIEW-1).
pub fn shown(app: &App) -> Option<Shown> {
    app.run_settings.view()
}

/// The name of the file that the answer profile writes as PROFILE-23 says: the profile file of the
/// run, else the config (KEEP-4).
pub fn profile_file(app: &App) -> String {
    match app.cfg.agent_env.profile.as_deref() {
        Some(name) => format!("{name}.toml"),
        None => app.cfg.user_config.file_name().map_or_else(
            || "config.toml".into(),
            |name| name.to_string_lossy().into_owned(),
        ),
    }
}

/// The words of the writes of a keep that failed, for the words after the exit (KEEP-9).
pub fn not_kept(app: &App) -> &[String] {
    app.run_settings.failed()
}
