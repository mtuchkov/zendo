//! The model of a unit test of the runtime: the start of a run through the public `init` of the
//! core, as the program starts it, with the default settings and machine, now (ADR 0049, C4). The
//! world that a test needs comes as messages where one makes it, such as the saved state.
use crate::core::app::new::init;
use crate::core::app::{App, Config, Machine, Msg, Saved, step};
use crate::core::shared::settings::Settings;
use crate::core::shared::state::State;
use crate::runtime::platform::clock;
use zendo_test_support::testing;

/// The model of a unit test: the start of a run with the default config, now.
pub(crate) fn app() -> App {
    app_of(Config::default())
}

/// The model of a unit test with the config `cfg`, now.
pub(crate) fn app_of(cfg: Config) -> App {
    let at = clock::now();
    init(
        cfg,
        &Settings::default(),
        Machine::default(),
        at,
        testing::identity(),
        false,
    )
    .0
}

/// The model of `app` after the saved state `state` came, now, as the runtime sends it when it read
/// the state file; the commands of the load are dropped, as the tests do with the commands of the
/// start.
pub(crate) fn loaded(app: &mut App, state: State) {
    let saved = Saved {
        state: Box::new(state),
        logs: Box::default(),
    };
    let _ = step::update(app, Msg::StateLoaded(saved), clock::now());
}
