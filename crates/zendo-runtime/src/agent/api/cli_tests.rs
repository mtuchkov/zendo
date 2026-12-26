//! The arguments of `claude -p` and the read of its result, which only the unit tests reach
//! (`args`, `result`). The tests that start a mock `claude` through `api::ask` and `api::usable`
//! are in the root `tests/chat/claude_cli.rs` (ADR 0049).
use super::{args, result};

// REKEY-6: a question with an effort asks `claude -p` for it; without one, no `--effort`.
#[test]
fn an_effort_goes_into_the_arguments() {
    assert!(
        args("claude-haiku-5-5", Some("low"), "be short")
            .windows(2)
            .any(|w| w == ["--effort", "low"])
    );
    assert!(
        !args("claude-haiku-5-5", None, "be short")
            .iter()
            .any(|a| a == "--effort")
    );
}

// WRITE-20, NAMES-21 (A7R-7): the system prompt of the question goes to `claude -p`.
#[test]
fn the_system_prompt_of_the_question_goes_into_the_arguments() {
    let a = args("claude-haiku-5-5", None, "explain it");
    assert!(
        a.windows(2).any(|w| w == ["--system-prompt", "explain it"]),
        "{a:?}"
    );
}

// NAMES-19, NAMES-21: an error result is an error with its text.
#[test]
fn an_error_result_is_an_error() {
    let ok = "{\"type\":\"system\"}\n{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"cache\"}\n";
    assert_eq!(result(ok).as_deref(), Ok("cache"));
    let auth = "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":true,\"result\":\"Authentication error\"}";
    assert_eq!(result(auth), Err("claude: Authentication error".into()));
    assert_eq!(
        result("{\"type\":\"result\",\"subtype\":\"error_max_turns\"}"),
        Err("claude: error_max_turns".into())
    );
    assert_eq!(result(""), Err("claude: no result".into()));
}
