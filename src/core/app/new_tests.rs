//! The start: the first model from the config.
use super::*;

/// The model of a unit test: the start of a run with the default config, now.
pub(crate) fn app() -> App {
    init(Config::default(), &UserConfig::default(), crate::runtime::clock::now(), crate::runtime::app_identity(), false).0
}

// PROFILE-14: an error in `name_models` turns the name model off, one in `hint_models` the key
// hints, and one in `env` both; the light models that the runtime finds do not count then (the
// review of the merge of main, R-3).
#[test]
fn a_broken_strict_setting_turns_its_light_model_off() {
    let api = Api { path: "claude".into(), model: "haiku".into(), effort: None, env: Default::default() };
    for (off, names, hints) in [("name_models", false, true), ("hint_models", true, false), ("env", false, false), ("nothing", true, true)] {
        let mut cfg = Config::default();
        if off != "nothing" {
            cfg.agent_env.off.insert(off.into(), format!("{off}: broken: the setting is off"));
        }
        let (mut app, _) = init(cfg, &UserConfig::default(), crate::runtime::clock::now(), crate::runtime::app_identity(), false);
        let cmds = crate::core::app::step::update(&mut app, Msg::ApiFound { names: Some(api.clone()), hints: Some(api.clone()) }, crate::runtime::clock::now());
        let checks = cmds.iter().any(|c| matches!(c, Cmd::CheckApi(_)));
        assert_eq!((checks, app.rekey.question().1.is_some()), (names, hints), "{off}");
    }
}
