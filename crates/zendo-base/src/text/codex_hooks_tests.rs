use super::{DEFAULT_TIMEOUT, TIMEOUT, args, entries, hash_of, hooks};
use crate::text::hooks::MESSAGE_HOOK;

// CODEXCLI-6: zendo computes the hash of a hook as Codex 0.176 does. The pairs are from the tests of
// Codex: codex-rs/core/tests/suite/hooks.rs at rust-v0.176.0, lines 5189-5192 and 5241-5258; a
// hook without a timeout has the timeout 600 there.
#[test]
fn the_hash_of_a_hook_is_the_hash_of_codex() {
    let command = "python3 -I -S ${PLUGIN_ROOT}/hooks/pre_tool_use_hook.py";
    assert_eq!(
        hash_of("pre_tool_use", Some("^Bash$"), command, DEFAULT_TIMEOUT),
        "sha256:c9ee1aca1b5d8c72b99df6571c87d61350b09f7f4594ae30e7250a2027e9d76b"
    );
    assert_eq!(
        hash_of("post_tool_use", Some("^Bash$"), command, DEFAULT_TIMEOUT),
        "sha256:9eef43ad6f26b1f9b94f318a50445f8bb62c363da08152a2966b73d308bf42ba"
    );
}

// CODEXCLI-6: a hook of zendo has no matcher and its own timeout.
#[test]
fn a_hook_of_zendo_hashes_without_a_matcher() {
    let hook = &hooks()[0];
    assert_eq!(
        hook.hash(),
        hash_of(&hook.label, None, &hook.command, TIMEOUT)
    );
}

// CODEXCLI-5: the hooks of the state and of a new conversation, as for Claude Code; Codex has no
// "notification" event.
#[test]
fn codex_gets_the_state_and_session_hooks() {
    let events: Vec<&str> = hooks().iter().map(|h| h.event).collect();
    assert_eq!(
        events,
        [
            "UserPromptSubmit",
            "PreToolUse",
            "PostToolUse",
            "PermissionRequest",
            "Stop",
            "SessionStart"
        ]
    );
    let session = hooks()
        .into_iter()
        .find(|h| h.event == "SessionStart")
        .unwrap();
    assert!(
        session.command.contains("ZENDO_MESSAGES") && !session.command.contains("ZENDO_STATE"),
        "{}",
        session.command
    );
    let stop = hooks().into_iter().find(|h| h.event == "Stop").unwrap();
    assert!(
        stop.command.contains("idle") && !stop.command.contains("ZENDO_MESSAGES"),
        "{}",
        stop.command
    );
}

// CODEXCLI-5: each hook goes with `-c`, as TOML that names its command and its timeout.
#[test]
fn each_hook_goes_with_dash_c() {
    let args = args();
    assert_eq!(args.len(), 2 * hooks().len());
    assert!(args.iter().step_by(2).all(|a| a == "-c"), "{args:?}");
    let session = args
        .iter()
        .find(|a| a.starts_with("hooks.SessionStart="))
        .unwrap();
    let value: toml::Value = toml::from_str(&format!(
        "v = {}",
        session.trim_start_matches("hooks.SessionStart=")
    ))
    .unwrap();
    let handler = &value["v"][0]["hooks"][0];
    assert_eq!(handler["type"].as_str(), Some("command"));
    assert_eq!(handler["timeout"].as_integer(), Some(i64::from(TIMEOUT)));
    assert_eq!(handler["command"].as_str(), Some(MESSAGE_HOOK));
}

// CODEXCLI-6: the keys of the trust of hooks of `-c`, one for each hook.
#[test]
fn the_trust_keys_name_the_session_flags() {
    let keys: Vec<String> = entries().into_iter().map(|(k, _)| k).collect();
    assert!(
        keys.contains(&"/<session-flags>/config.toml:session_start:0:0".to_string()),
        "{keys:?}"
    );
    assert!(
        keys.contains(&"/<session-flags>/config.toml:user_prompt_submit:0:0".to_string()),
        "{keys:?}"
    );
    assert_eq!(keys.len(), hooks().len());
}
