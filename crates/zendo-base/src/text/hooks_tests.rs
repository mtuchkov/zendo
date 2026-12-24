use super::settings;

/// The command of the message hook of `event` in the settings.
fn message_hook(event: &str) -> Option<String> {
    let s: serde_json::Value = serde_json::from_str(&settings()).unwrap();
    s["hooks"][event][0]["hooks"]
        .as_array()?
        .iter()
        .filter_map(|h| h["command"].as_str())
        .find(|c| c.contains("ZENDO_MESSAGES"))
        .map(str::to_string)
}

// CLIMSG-2: the "prompt sent" and "stop" hooks report their input; the other hooks do not.
#[test]
fn prompt_and_stop_hooks_report_messages() {
    assert!(message_hook("UserPromptSubmit").is_some());
    assert!(message_hook("Stop").is_some());
    assert!(message_hook("PreToolUse").is_none());
}

// NAMES-4: the start of a session reports its input, and no state.
#[test]
fn the_session_start_hook_reports_and_sets_no_state() {
    assert!(message_hook("SessionStart").is_some());
    let s: serde_json::Value = serde_json::from_str(&settings()).unwrap();
    let commands: Vec<&str> = s["hooks"]["SessionStart"][0]["hooks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|h| h["command"].as_str())
        .collect();
    assert!(
        commands.iter().all(|c| !c.contains("ZENDO_STATE")),
        "{commands:?}"
    );
}
