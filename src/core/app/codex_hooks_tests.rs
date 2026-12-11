use super::*;
use crate::core::codex_trust::CodexTrust;

/// An app whose Codex config is not trusted, with a thread in agent sessions 0 to 2.
fn app() -> App {
    let codex = crate::session::Command { program: "codex".into(), args: vec!["resume".into()], claude: false, codex: Some(false) };
    let cfg = Config { programs: crate::core::app::Programs { handoff: Some(codex), ..Default::default() }, ..Config::default() };
    let user = crate::setup::config::UserConfig::default();
    let mut app = crate::core::app::new::init(cfg, &user, crate::core::app::Machine::default(), crate::testing::now(), crate::testing::identity(), false).0;
    app.machine.codex = CodexTrust::of(Some(PathBuf::from("/codex/config.toml")), None, PathBuf::from("zendo"));
    for n in 0..3 {
        app.state.set_session(&app.cfg.threads_key(), &session_key(n), format!("s{n}"));
    }
    app
}

/// The checks of the trust in `cmds`.
fn checks(cmds: &Commands) -> usize {
    cmds.root.iter().filter(|c| matches!(c, Cmd::Codex(Ask::Check { .. }))).count()
}

// CODEXCLI-6, CMD-31: one check at a time; each start of Codex that comes while the trust is
// checked or asked for waits, and starts after the answer.
#[test]
fn every_start_waits_for_the_answer() {
    let mut app = app();
    let mut cmds = Commands::default();
    assert!(waits(&mut app, &mut cmds, 0, None));
    assert!(waits(&mut app, &mut cmds, 1, None));
    assert_eq!(checks(&cmds), 1, "a check runs: no second one");
    told(&mut app, &mut cmds, Told::Checked { trusted: false, state: "s".into(), said_no: false });
    assert!(app.machine.codex.asking());
    assert!(waits(&mut app, &mut cmds, 2, None));
    assert_eq!(checks(&cmds), 1, "the popup asks: no check");
    assert!((0..3).all(|n| !app.agent.cli().running(n)), "all wait");
    answer(&mut app, &mut cmds, Answer::No);
    assert!((0..3).all(|n| app.agent.cli().running(n)), "each start goes after the answer");
}

// CMD-33: the answer *trust* goes to the runtime as the record alone: the record drops the mark of
// the question or sets it, and no other write of the answers can come after it and undo it.
#[test]
fn trust_sends_the_record_alone() {
    let mut app = app();
    app.machine.codex = CodexTrust::of(Some(PathBuf::from("/codex/config.toml")), Some(PathBuf::from("/data/answers.json")), PathBuf::from("zendo"));
    let mut cmds = Commands::default();
    assert!(waits(&mut app, &mut cmds, 0, None));
    told(&mut app, &mut cmds, Told::Checked { trusted: false, state: "s".into(), said_no: false });
    let mut cmds = Commands::default();
    answer(&mut app, &mut cmds, Answer::Trust);
    let codex: Vec<&Cmd> = cmds.root.iter().filter(|c| matches!(c, Cmd::Codex(_))).collect();
    assert!(matches!(codex[..], [Cmd::Codex(Ask::Record { .. })]), "{codex:?}");
}
