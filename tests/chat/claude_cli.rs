//! The questions of zendo to `claude -p` and its login check, against a mock `claude` that the
//! test writes and starts (NAMES-21; ADR 0049, Tests: a test that starts a program is in the root
//! `tests/`).
use serde_json::Value;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::{env, fs, process};
use zendo::agent::api as agent_api;
use zendo::agent::api::LightAsk;
use zendo::core::shared::agent::api::Api;
use zendo_test_support::test_folder;

/// A mock `claude` in a folder of its own: `auth status` prints `status`; `-p` with the flags of
/// `args` writes its arguments to `claude.args` and prints the stream-json lines of an answer
/// `answer`, or fails when the input has no `ask`.
fn mock_claude(name: &str, status: &str, answer: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-claude-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("claude");
    let script = format!(
        "#!/bin/sh\n[ \"$1 $2\" = \"auth status\" ] && {{ echo '{status}'; exit 0; }}\n\
         case \"$*\" in *'--tools  --strict-mcp-config --setting-sources  '*) ;; *) exit 7 ;; esac\n\
         printf '%s\\n' \"$@\" > \"$0.args\"\n\
         read line\necho \"$line\" > \"$0.in\"\n\
         echo '{{\"type\":\"system\",\"subtype\":\"init\"}}'\n\
         echo '{{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"{answer}\"}}'\n"
    );
    program(&path, &script);
    path
}

/// Writes the program `text` at `path`, ready to run (TIS-13). A process of its own writes it: a
/// program that another test starts holds each open file of this process from its fork to its
/// exec, also a file open for writing, and the kernel runs no file that a process holds open for
/// writing ("text file busy").
fn program(path: &Path, text: &str) {
    let wrote = process::Command::new("/bin/sh")
        .args(["-c", "printf '%s' \"$2\" > \"$1\"", "sh"])
        .arg(path)
        .arg(text)
        .status();
    assert!(
        wrote.as_ref().is_ok_and(ExitStatus::success),
        "the program {path:?} is not written: {wrote:?}"
    );
    let mut p = fs::metadata(path).unwrap().permissions();
    PermissionsExt::set_mode(&mut p, 0o755);
    fs::set_permissions(path, p).unwrap();
}

fn api(path: &Path) -> Api {
    Api {
        path: path.into(),
        model: "claude-haiku-5-5".into(),
        effort: None,
        env: Default::default(),
    }
}

// The tests run in parallel (AGENTS.md, Tests): a program that a test writes runs at once, also
// while other tests of the process start programs.
#[test]
fn a_written_program_runs_while_other_tests_start_programs() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-claude-busy-{}", test_folder::tag())));
    fs::create_dir_all(&dir).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let start = |stop: Arc<AtomicBool>| {
        thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                let _ = process::Command::new("/bin/sh").args(["-c", ":"]).status();
            }
        })
    };
    let others = [start(stop.clone()), start(stop.clone())];
    let busy = (0..200)
        .filter(|i| {
            let path = dir.join(format!("program-{i}"));
            program(&path, "#!/bin/sh\nexit 0\n");
            process::Command::new(&path)
                .status()
                .is_err_and(|e| e.kind() == ErrorKind::ExecutableFileBusy)
        })
        .count();
    stop.store(true, Ordering::SeqCst);
    others.into_iter().for_each(|other| other.join().unwrap());
    assert_eq!(busy, 0, "{busy} of 200 programs were busy at their start");
}

// WRITE-20, NAMES-21 (A7R-10): `api::ask` sends the system prompt of its own question: the
// explanation of lost changes gets its prompt, and a title gets the prompt of names.
#[test]
fn each_question_sends_its_own_system_prompt() {
    let path = mock_claude("system", "{\"loggedIn\": true}", "ok");
    let sent = |question: &LightAsk| {
        assert_eq!(
            agent_api::ask(&api(&path), question, "q", None).as_deref(),
            Ok("ok")
        );
        let args = fs::read_to_string(path.with_extension("args")).unwrap();
        args.lines()
            .skip_while(|a| *a != "--system-prompt")
            .nth(1)
            .unwrap_or_default()
            .to_string()
    };
    let title = LightAsk::Title {
        opened: chrono::Local::now(),
        old: None,
    };
    assert_eq!(sent(&LightAsk::Lost(1)), LightAsk::Lost(1).system());
    assert_eq!(sent(&title), LightAsk::Keys(1).system());
    assert_ne!(LightAsk::Lost(1).system(), LightAsk::Keys(1).system());
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

// NAMES-21: `claude auth status` decides whether the CLI is a credential.
#[test]
fn claude_auth_status_tells_the_login() {
    let yes = mock_claude(
        "in",
        "{\"loggedIn\": true, \"authMethod\": \"claude.ai\"}",
        "x",
    );
    let no = mock_claude(
        "out",
        "{\"loggedIn\": false, \"authMethod\": \"none\"}",
        "x",
    );
    assert!(agent_api::usable(&api(&yes)));
    assert!(!agent_api::usable(&api(&no)));
    assert!(!agent_api::usable(&api(Path::new("/no/such/claude"))));
    [yes, no]
        .iter()
        .for_each(|p| drop(fs::remove_dir_all(p.parent().unwrap())));
}

// NAMES-21: `claude -p` gets one user message with the prompt and the image, and no tools, no
// settings, no MCP servers, no slash commands, no saved session; the result line is the answer.
#[cfg(unix)]
#[test]
fn claude_p_answers_with_no_tools_and_no_settings() {
    let path = mock_claude("ask", "{\"loggedIn\": true}", "parser, lexer");
    // Two zero bytes: `AAA=` in base64.
    let img = path.with_file_name("shot.png");
    fs::write(&img, [0u8, 0]).unwrap();
    assert_eq!(
        agent_api::ask(&api(&path), &LightAsk::Keys(1), "name it", Some(&img)).as_deref(),
        Ok("parser, lexer")
    );
    let sent: Value =
        serde_json::from_str(&fs::read_to_string(path.with_extension("in")).unwrap()).unwrap();
    assert_eq!(sent["type"], "user");
    assert_eq!(sent["message"]["content"][0]["source"]["data"], "AAA=");
    assert_eq!(sent["message"]["content"][1]["text"], "name it");
    // The arguments that `claude -p` got, one on each line.
    let got = fs::read_to_string(path.with_extension("args")).unwrap();
    let a: Vec<&str> = got.lines().collect();
    for flag in [
        "-p",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--no-session-persistence",
        "--system-prompt",
    ] {
        assert!(a.contains(&flag), "{flag}: {a:?}");
    }
    assert!(
        a.windows(2).any(|w| w == ["--model", "claude-haiku-5-5"])
            && a.windows(2).any(|w| w == ["--tools", ""])
    );
    let _ = fs::remove_dir_all(path.parent().unwrap());
}
