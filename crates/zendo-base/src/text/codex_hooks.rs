//! The hooks of zendo for Codex (CODEXCLI-5, docs/zendo/codex-hooks.md): the hooks of the state
//! and of a new conversation that Claude Code gets, given with `-c` for one run, and the key and
//! the hash under which the Codex config trusts each one (CODEXCLI-6).

use std::iter;

/// The timeout of each hook, in seconds: a part of its hash, so it never changes.
pub const TIMEOUT: u32 = 10;

/// A hook of zendo for Codex: its event in the config, its event in the key of its trust, and
/// its command.
#[derive(Clone, Debug)]
pub struct Hook {
    pub event: &'static str,
    pub label: String,
    pub command: String,
}

impl Hook {
    /// The hash that Codex keeps for this hook when the user trusts it: no matcher.
    pub fn hash(&self) -> String {
        hash_of(&self.label, None, &self.command, TIMEOUT)
    }

    /// The key of its trust: hooks of `-c` come from the session flags, one group with one hook.
    pub fn key(&self) -> String {
        format!("/<session-flags>/config.toml:{}:0:0", self.label)
    }

    /// The option of `-c`: one group with this hook.
    fn arg(&self) -> String {
        let command = toml::Value::String(self.command.clone());
        format!(
            "hooks.{}=[{{hooks=[{{type=\"command\",command={command},timeout={TIMEOUT}}}]}}]",
            self.event
        )
    }
}

/// The timeout that Codex gives a hook that names none, in seconds.
pub const DEFAULT_TIMEOUT: u32 = 600;

/// The hash that Codex keeps for a hook of one command: of the event `label`, its `matcher` if it
/// has one, its command and its timeout. Codex hashes it as JSON with the keys in order and no
/// spaces; the map of `serde_json` keeps its keys in order.
pub fn hash_of(label: &str, matcher: Option<&str>, command: &str, timeout: u32) -> String {
    use sha2::Digest;
    let mut identity = serde_json::json!({
        "event_name": label,
        "hooks": [{ "async": false, "command": command, "timeout": timeout, "type": "command" }],
    });
    if let Some(matcher) = matcher {
        identity["matcher"] = matcher.into();
    }
    let digest = sha2::Sha256::digest(identity.to_string().as_bytes());
    format!(
        "sha256:{}",
        digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    )
}

/// The hooks of zendo for Codex.
pub fn hooks() -> Vec<Hook> {
    let state = super::hooks::EVENTS
        .iter()
        .filter(|(event, _)| *event != "Notification")
        .map(|(event, state)| Hook {
            event,
            label: snake(event),
            command: super::hooks::state_command(state),
        });
    let session = Hook {
        event: "SessionStart",
        label: snake("SessionStart"),
        command: super::hooks::MESSAGE_HOOK.to_string(),
    };
    state.chain(iter::once(session)).collect()
}

/// `SessionStart` as `session_start`: the name of an event in a key of the trust.
fn snake(event: &str) -> String {
    event
        .chars()
        .enumerate()
        .flat_map(|(i, c)| {
            (i > 0 && c.is_uppercase())
                .then_some('_')
                .into_iter()
                .chain(c.to_lowercase())
        })
        .collect()
}

/// The options of the command line that give Codex the hooks of zendo for this run.
pub fn args() -> Vec<String> {
    hooks()
        .iter()
        .flat_map(|h| ["-c".to_string(), h.arg()])
        .collect()
}

/// The key and the hash of the trust of each hook, in the table `hooks.state` of the Codex config.
pub fn entries() -> Vec<(String, String)> {
    hooks().iter().map(|h| (h.key(), h.hash())).collect()
}

#[cfg(test)]
#[path = "codex_hooks_tests.rs"]
mod tests;
