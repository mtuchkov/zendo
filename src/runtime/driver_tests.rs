//! The start of the driver of the tests.
use super::Driver;

// WRITE-17, A3R-82: the driver of the tests reads the config and the keymap file at its start under
// the folder of the locks of its context, in the folder of the test. While a second zendo holds a
// file there halfway through a write, the start sees that it holds it: the keymap names the write,
// and the start names the held config; it reads no half of a text.
#[test]
fn the_start_of_the_driver_reads_under_the_locks_of_its_context() {
    let root = crate::test_folder::temp("zendo-driver-locks");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let (config_file, keymap) = (root.join("zendo-config.toml"), root.join("keys.toml"));
    let named = format!("keymap = {:?}\n", keymap.display().to_string());
    std::fs::write(&config_file, &named).unwrap();
    std::fs::write(&keymap, "[read]\nask = [\"alt-x\"]\n").unwrap();
    let config = || crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: config_file.clone(), programs: Default::default() };
    let locks = super::Context::new(root.clone()).locks;
    // A second zendo holds `file` halfway through a write while a driver starts.
    let held_while_start = |file: &std::path::Path, partial: &str| {
        let held = crate::atomic::lock(&locks, file).unwrap();
        let whole = std::fs::read(file).unwrap();
        std::fs::write(crate::atomic::backup_for(file), &whole).unwrap();
        std::fs::write(file, partial).unwrap();
        let problems = Driver::new(config()).unwrap().key_help.problems().to_vec();
        std::fs::write(file, &whole).unwrap();
        std::fs::remove_file(crate::atomic::backup_for(file)).unwrap();
        drop(held);
        problems
    };
    let problems = held_while_start(&keymap, "[read]\nas");
    assert!(problems.iter().any(|p| p.contains("a second zendo writes it now")), "the keymap is held: {problems:?}");
    let _ = held_while_start(&config_file, "keym");
    let path = config_file.display().to_string();
    assert!(crate::setup::config::held_notices().iter().any(|n| n.contains(&path)), "the config is held");
    let _ = std::fs::remove_dir_all(&root);
}

// S81-60: a frozen clock of the driver stands still while the machine runs; only `pass` moves it.
#[test]
fn a_frozen_clock_moves_only_when_the_test_lets_time_pass() {
    let root = crate::test_folder::temp("zendo-driver-frozen");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.freeze();
    let at = d.now().instant;
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(d.now().instant, at, "the clock stands still");
    d.pass(std::time::Duration::from_millis(200));
    assert_eq!(d.now().instant, at + std::time::Duration::from_millis(200));
    let _ = std::fs::remove_dir_all(&root);
}

// TABS-22: the program reads the global gitignore of the user for the colors of the tabs; the
// driver of the tests does not, so a rule of the developer's machine changes no test.
#[test]
fn the_driver_reads_no_global_gitignore() {
    let root = crate::test_folder::temp("zendo-driver-global-ignore");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    assert!(super::Context::new(root.clone()).global_ignore, "the program");
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    assert!(!Driver::new(config).unwrap().context.global_ignore, "the driver of the tests");
    let _ = std::fs::remove_dir_all(&root);
}

// TICKET-8: in the program the executor takes a cancel before `perform` and sets the abort handle
// of the task of its request. The driver of the tests does each command at once, so no task waits
// when a cancel comes: the driver takes the cancel too, and the cancel changes nothing that the
// screen or the status bar shows. `perform` refuses a cancel with a panic, which the driver does
// not catch (issue #186).
#[test]
fn a_cancel_in_the_driver_does_nothing_and_does_not_reach_perform() {
    let root = crate::test_folder::temp("zendo-driver-cancel");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), offline: true, user_config: root.join("zendo-config.toml"), ..Default::default() };
    let mut d = Driver::new(config).unwrap();
    d.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    let at = d.now();
    let shown = |d: &Driver| {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
        term.draw(|f| drop(crate::core::app::fit::draw(d, f, at, &d.decor().lock().unwrap()))).unwrap();
        let screen: String = term.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
        (screen, d.status.view(), d.status.ends_at())
    };
    let before = shown(&d);
    let ticket = crate::core::app::Latest::<()>::default().start().0;
    d.perform(vec![crate::core::app::Cmd::Cancel(crate::core::app::Task::Preview, ticket)], at);
    assert_eq!(shown(&d), before, "the cancel changes nothing that shows");
    let _ = std::fs::remove_dir_all(&root);
}
