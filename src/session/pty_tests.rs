use super::*;

// TERM-76: the terminal of zendo is not a VTE terminal: the shell does not get `VTE_VERSION`, so
// `/etc/profile.d/vte.sh` adds no marks of its own to the shell.
#[test]
fn a_shell_gets_no_vte_version() {
    let mut b = CommandBuilder::new("sh");
    b.env("VTE_VERSION", "7806");
    for_terminal(&mut b, Path::new("/"), None);
    assert_eq!(b.get_env("VTE_VERSION"), None);
    assert_eq!(b.get_env("TERM").and_then(|t| t.to_str()), Some("xterm-256color"));
}

// ENV-1, TERM-77: the shell of a terminal gets the variables of the agents, but not the ones that
// select its startup files: those stay as zendo has them.
#[test]
fn a_shell_gets_the_agent_env_without_the_startup_variables() {
    let env = [("CLAUDE_CONFIG_DIR", "/work"), ("ZDOTDIR", "/z"), ("ENV", "/e"), ("BASH_ENV", "/b")];
    let env = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let mut b = CommandBuilder::new("sh");
    let before = ["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(std::ffi::OsStr::to_os_string));
    agent_env_for_shell(&mut b, &env);
    assert_eq!(b.get_env("CLAUDE_CONFIG_DIR").and_then(|v| v.to_str()), Some("/work"));
    assert_eq!(["ZDOTDIR", "ENV", "BASH_ENV"].map(|k| b.get_env(k).map(std::ffi::OsStr::to_os_string)), before);
}

// S81-33, BUDGET-1: a paste into a terminal whose program does not read waits in the queue of
// the terminal, not on the loop: the write returns within the budget, and the program gets every
// byte in order once it reads.
#[test]
fn a_paste_waits_for_a_program_that_does_not_read() {
    let dir = crate::runtime::test_folder::temp("zendo-pty-paste");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("got.txt");
    let mut b = CommandBuilder::new("sh");
    b.args(["-c", &format!("sleep 2; cat > '{}'", out.display())]);
    b.cwd(&dir);
    let cli = Cli::start(b, (24, 80), Arc::new(tokio::sync::Notify::new()), PathBuf::new(), true).expect("a program in a terminal");
    let lines: String = (0..1600).map(|n| format!("line {n:05} of the paste, with some words after it\n")).collect();
    let start = Instant::now();
    cli.write(lines.as_bytes());
    // The end of the input: cat ends, and its file is whole.
    cli.write(b"\x04");
    assert!(start.elapsed() < crate::runtime::budget::BUDGET, "the write waited {:?}", start.elapsed());
    let until = Instant::now() + Duration::from_secs(20);
    while std::fs::read_to_string(&out).map_or(true, |got| got.len() < lines.len()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(std::fs::read_to_string(&out).ok().as_deref(), Some(lines.as_str()), "every byte, in order");
    drop(cli);
    let _ = std::fs::remove_dir_all(&dir);
}
