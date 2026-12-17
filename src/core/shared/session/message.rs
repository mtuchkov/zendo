//! A message of a Claude Code session for the chat (docs/zendo/cli-messages.md).

/// A message of Claude Code for the chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// A prompt that Claude Code got.
    Prompt(String),
    /// The final answer of a turn, from the "stop" hook.
    Answer(String),
    /// Text of Claude in a turn, from the transcript (CLIMSG-8).
    Text(String),
    /// A tool call of a turn, from the transcript: its ID, one line about it, its kind (CLIMSG-9).
    Tool {
        id: String,
        title: String,
        kind: String,
    },
    /// A Claude session started: its session ID, and whether `/clear` started a new conversation
    /// (NAMES-4, NAMES-7).
    Session { id: String, clear: bool },
}

/// A prompt as the user typed it: without the marks of pasted content, and trimmed (CLIMSG-4).
pub fn plain(prompt: &str) -> String {
    let marks = |l: &&str| l.starts_with("<pasted_content") || l.starts_with("</pasted_content");
    prompt
        .lines()
        .filter(|l| !marks(l))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

#[cfg(test)]
#[path = "message_tests.rs"]
mod tests;
