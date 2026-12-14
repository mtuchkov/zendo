use super::{Api, Image, Value, args, ask, result};
use crate::agent::api::ask::Question;
use std::path::PathBuf;

/// A mock `claude` in a folder of its own: `auth status` prints `status`; `-p` with the flags of
/// `args` writes its arguments to `claude.args` and prints the stream-json lines of an answer
/// `answer`, or fails when the input has no `ask`.
fn mock_claude(name: &str, status: &str, answer: &str) -> PathBuf {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-claude-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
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
fn program(path: &std::path::Path, text: &str) {
    let wrote = std::process::Command::new("/bin/sh").args(["-c", "printf '%s' \"$2\" > \"$1\"", "sh"]).arg(path).arg(text).status();
    assert!(wrote.as_ref().is_ok_and(std::process::ExitStatus::success), "the program {path:?} is not written: {wrote:?}");
    let mut p = std::fs::metadata(path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o755);
    std::fs::set_permissions(path, p).unwrap();
}

// The tests run in parallel (AGENTS.md, Tests): a program that a test writes runs at once, also
// while other tests of the process start programs.
#[cfg(unix)]
#[test]
fn a_written_program_runs_while_other_tests_start_programs() {
    let dir = crate::test_folder::own(std::env::temp_dir().join(format!("zendo-claude-busy-{}", crate::test_folder::tag())));
    std::fs::create_dir_all(&dir).unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let start = |stop: std::sync::Arc<std::sync::atomic::AtomicBool>| {
        std::thread::spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                let _ = std::process::Command::new("/bin/sh").args(["-c", ":"]).status();
            }
        })
    };
    let others = [start(stop.clone()), start(stop.clone())];
    let busy = (0..200)
        .filter(|i| {
            let path = dir.join(format!("program-{i}"));
            program(&path, "#!/bin/sh\nexit 0\n");
            std::process::Command::new(&path).status().is_err_and(|e| e.kind() == std::io::ErrorKind::ExecutableFileBusy)
        })
        .count();
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    others.into_iter().for_each(|other| other.join().unwrap());
    assert_eq!(busy, 0, "{busy} of 200 programs were busy at their start");
}

fn api(path: &std::path::Path) -> Api {
    Api { path: path.into(), model: "claude-haiku-5-5".into(), effort: None, env: Default::default() }
}

// NAMES-21: `claude -p` gets one user message with the prompt and the image, and no tools, no
// settings, no MCP servers, no slash commands, no saved session; the result line is the answer.
#[cfg(unix)]
#[test]
fn claude_p_answers_with_no_tools_and_no_settings() {
    let path = mock_claude("ask", "{\"loggedIn\": true}", "parser, lexer");
    let img = Image { media: "image/png", data: "AAA=".into() };
    assert_eq!(ask(&api(&path), Question::Keys(1).system(), "name it", Some(&img)).as_deref(), Ok("parser, lexer"));
    let sent: Value = serde_json::from_str(&std::fs::read_to_string(path.with_extension("in")).unwrap()).unwrap();
    assert_eq!(sent["type"], "user");
    assert_eq!(sent["message"]["content"][0]["source"]["data"], "AAA=");
    assert_eq!(sent["message"]["content"][1]["text"], "name it");
    let a = args("claude-haiku-5-5", None, "be short");
    for flag in ["-p", "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--system-prompt"] {
        assert!(a.iter().any(|x| x == flag), "{flag}: {a:?}");
    }
    assert!(a.windows(2).any(|w| w == ["--model", "claude-haiku-5-5"]) && a.windows(2).any(|w| w == ["--tools", ""]));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// REKEY-6: a question with an effort asks `claude -p` for it; without one, no `--effort`.
#[test]
fn an_effort_goes_into_the_arguments() {
    assert!(args("claude-haiku-5-5", Some("low"), "be short").windows(2).any(|w| w == ["--effort", "low"]));
    assert!(!args("claude-haiku-5-5", None, "be short").iter().any(|a| a == "--effort"));
}

// WRITE-20, NAMES-21 (A7R-7): the system prompt of the question goes to `claude -p`.
#[test]
fn the_system_prompt_of_the_question_goes_into_the_arguments() {
    let a = args("claude-haiku-5-5", None, "explain it");
    assert!(a.windows(2).any(|w| w == ["--system-prompt", "explain it"]), "{a:?}");
}

// WRITE-20, NAMES-21 (A7R-10): `api::ask` sends the system prompt of its own question: the
// explanation of lost changes gets its prompt, and a title gets the prompt of names.
#[cfg(unix)]
#[test]
fn each_question_sends_its_own_system_prompt() {
    let path = mock_claude("system", "{\"loggedIn\": true}", "ok");
    let sent = |question: &Question| {
        assert_eq!(crate::agent::api::ask(&api(&path), question, "q", None).as_deref(), Ok("ok"));
        let args = std::fs::read_to_string(path.with_extension("args")).unwrap();
        args.lines().skip_while(|a| *a != "--system-prompt").nth(1).unwrap_or_default().to_string()
    };
    let title = Question::Title { opened: chrono::Local::now(), old: None };
    assert_eq!(sent(&Question::Lost(1)), Question::Lost(1).system());
    assert_eq!(sent(&title), Question::Keys(1).system());
    assert_ne!(Question::Lost(1).system(), Question::Keys(1).system());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// NAMES-21: `claude auth status` decides whether the CLI is a credential.
#[cfg(unix)]
#[test]
fn claude_auth_status_tells_the_login() {
    let yes = mock_claude("in", "{\"loggedIn\": true, \"authMethod\": \"claude.ai\"}", "x");
    let no = mock_claude("out", "{\"loggedIn\": false, \"authMethod\": \"none\"}", "x");
    assert!(api(&yes).usable());
    assert!(!api(&no).usable());
    assert!(!api(std::path::Path::new("/no/such/claude")).usable());
    [yes, no].iter().for_each(|p| drop(std::fs::remove_dir_all(p.parent().unwrap())));
}

// NAMES-19, NAMES-21: an error result is an error with its text.
#[test]
fn an_error_result_is_an_error() {
    let ok = "{\"type\":\"system\"}\n{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"cache\"}\n";
    assert_eq!(result(ok).as_deref(), Ok("cache"));
    let auth = "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":true,\"result\":\"Authentication error\"}";
    assert_eq!(result(auth), Err("claude: Authentication error".into()));
    assert_eq!(result("{\"type\":\"result\",\"subtype\":\"error_max_turns\"}"), Err("claude: error_max_turns".into()));
    assert_eq!(result(""), Err("claude: no result".into()));
}
